// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Block_ptr_32;
use crate::src::base::vector::Vector_Case;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2bb6, AssemblerOpInterface_93cf, AssemblerOpInterface_c410, Assembler_GraphVisitor_0103,
    Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_9ab6, EmitProjectionReducer_242c, EmitProjectionReducer_f137,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_2c35, GraphVisitor_98b2, GraphVisitor_dc2a};
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OperationIterator_const_Operation_const_Graph, RandomAccessStackDominatorNode_Block,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OpIndex, OptionalV_EagerFrameState, V_Any, V_AnyOrNone, V_EagerFrameState, V_None_, V_Word32,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_4d0e;
use crate::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e, turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f,
};
use crate::src::compiler::turboshaft::operations::{BranchOp, OpEffects, Operation, SelectOp_Implementation, SwitchOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_1d40, UniformReducerAdapter_796c, UniformReducerAdapter_e4c7,
};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_60ea, ValueNumberingReducer_dc90, ValueNumberingReducer_eec5,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_072c, VariableReducer_60fb, VariableReducer_fdbf};
use crate::src::copies::base::iterator::{IterateWithoutLast_9368, Reversed_SmallVector_Block_ptr_32, iterator_range_b68d};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_Block_ptr_ptr_Block_ptr_ptr, reverse_iterator_Block_ptr_ptr,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_KnownCondition_05f84, __Cr_optional_KnownCondition_66e1f, __Cr_optional_KnownCondition_99bd8,
};
use crate::src::zone::zone_containers::ZoneVector_Block_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_50a8 {
    pub base: EmitProjectionReducer_f137,
    // TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    // {known_conditions_}, and to reuse the existing merging/replay logic of the
    // SnapshotTable.
    pub dominator_path_: ZoneVector_Block_ptr,
    pub known_conditions_: turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a,
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_f137::ctor(this as *mut EmitProjectionReducer_f137);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_f137::dtor(this as *mut EmitProjectionReducer_f137); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_365f {
    pub base: EmitProjectionReducer_242c,
    // TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    // {known_conditions_}, and to reuse the existing merging/replay logic of the
    // SnapshotTable.
    pub dominator_path_: ZoneVector_Block_ptr,
    pub known_conditions_: turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f,
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_242c::ctor(this as *mut EmitProjectionReducer_242c);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_242c::dtor(this as *mut EmitProjectionReducer_242c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_809d {
    pub base: LateLoadEliminationReducer_4d0e,
    // TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    // {known_conditions_}, and to reuse the existing merging/replay logic of the
    // SnapshotTable.
    pub dominator_path_: ZoneVector_Block_ptr,
    pub known_conditions_: turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e,
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducer_4d0e::ctor(this as *mut LateLoadEliminationReducer_4d0e);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_0103::input_graph(Self::Asm(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducer_4d0e::dtor(this as *mut LateLoadEliminationReducer_4d0e);
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0a00 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0a00
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9ab6 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9ab6
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_dc90::Bind(this as *mut ValueNumberingReducer_dc90, new_block);
        if ShouldSkipOptimizationStep() {
            // It's important to have a ShouldSkipOptimizationStep here, because
            // {known_conditions_} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions_}). If we stop doing ReduceBranch because of
            // ShouldSkipOptimizationStep, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions_} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions_} based on where {new_block} is in the dominator
        // tree.
        Self::ResetToBlock(this, new_block);
        Self::ReplayMissingPredecessors(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
            );
            let branch = Operation::TryCast_BranchOp_const(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_50a8_KnownCondition = if (*branch).if_true == new_block {
                    BranchEliminationReducer_50a8_KnownCondition::NonZero()
                } else {
                    BranchEliminationReducer_50a8_KnownCondition::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::TryCast_SwitchOp(op);
                if !switch_op.is_null() {
                    if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                        &raw mut (*this).known_conditions_,
                        SwitchOp::input(switch_op),
                    ) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    let range_1: *const Vector_Case = &raw const (*switch_op).cases;
                    for cas in rt::each((*range_1).begin(), (*range_1).end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_50a8_KnownCondition::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                }
            }
        }
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_eec5::Bind(this as *mut ValueNumberingReducer_eec5, new_block);
        if ShouldSkipOptimizationStep() {
            // It's important to have a ShouldSkipOptimizationStep here, because
            // {known_conditions_} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions_}). If we stop doing ReduceBranch because of
            // ShouldSkipOptimizationStep, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions_} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions_} based on where {new_block} is in the dominator
        // tree.
        Self::ResetToBlock(this, new_block);
        Self::ReplayMissingPredecessors(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
            );
            let branch = Operation::TryCast_BranchOp_const(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_365f_KnownCondition = if (*branch).if_true == new_block {
                    BranchEliminationReducer_365f_KnownCondition::NonZero()
                } else {
                    BranchEliminationReducer_365f_KnownCondition::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::TryCast_SwitchOp(op);
                if !switch_op.is_null() {
                    if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                        &raw mut (*this).known_conditions_,
                        SwitchOp::input(switch_op),
                    ) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    let range_1: *const Vector_Case = &raw const (*switch_op).cases;
                    for cas in rt::each((*range_1).begin(), (*range_1).end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_365f_KnownCondition::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                }
            }
        }
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_60ea::Bind(this as *mut ValueNumberingReducer_60ea, new_block);
        if ShouldSkipOptimizationStep() {
            // It's important to have a ShouldSkipOptimizationStep here, because
            // {known_conditions_} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions_}). If we stop doing ReduceBranch because of
            // ShouldSkipOptimizationStep, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions_} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions_} based on where {new_block} is in the dominator
        // tree.
        Self::ResetToBlock(this, new_block);
        Self::ReplayMissingPredecessors(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
            );
            let branch = Operation::TryCast_BranchOp_const(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_809d_KnownCondition = if (*branch).if_true == new_block {
                    BranchEliminationReducer_809d_KnownCondition::NonZero()
                } else {
                    BranchEliminationReducer_809d_KnownCondition::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::TryCast_SwitchOp(op);
                if !switch_op.is_null() {
                    if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                        &raw mut (*this).known_conditions_,
                        SwitchOp::input(switch_op),
                    ) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    let range_1: *const Vector_Case = &raw const (*switch_op).cases;
                    for cas in rt::each((*range_1).begin(), (*range_1).end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_809d_KnownCondition::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                }
            }
        }
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceSwitch(
        this: *mut Self,
        input: V_Word32,
        cases: Vector_Case,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_7d003() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional_i32::__Cr_op_deref_ddeea(&raw mut cond_value) {
                        AssemblerOpInterface_c410::Goto(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_dc2a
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
                            (*cas).destination,
                        );
                        return V_None_::Invalid();
                    }
                }
                AssemblerOpInterface_c410::Goto(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_dc2a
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
                    default_case,
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceSwitch_V_Word32_a8ab(
            this as *mut UniformReducerAdapter_796c,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceSwitch(
        this: *mut Self,
        input: V_Word32,
        cases: Vector_Case,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_7d003() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional_i32::__Cr_op_deref_ddeea(&raw mut cond_value) {
                        AssemblerOpInterface_93cf::Goto(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_2c35
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*cas).destination,
                        );
                        return V_None_::Invalid();
                    }
                }
                AssemblerOpInterface_93cf::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                    default_case,
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceSwitch_V_Word32_83ce(
            this as *mut UniformReducerAdapter_1d40,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceSwitch(
        this: *mut Self,
        input: V_Word32,
        cases: Vector_Case,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_7d003() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional_i32::__Cr_op_deref_ddeea(&raw mut cond_value) {
                        AssemblerOpInterface_2bb6::Goto(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_98b2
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
                            (*cas).destination,
                        );
                        return V_None_::Invalid();
                    }
                }
                AssemblerOpInterface_2bb6::Goto(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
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
                    default_case,
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceSwitch_V_Word32_1f29(
            this as *mut UniformReducerAdapter_e4c7,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        cond: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin =
                GraphVisitor_dc2a::OriginForBlockStart(&raw const (*Self::Asm(this)).base_GraphVisitor_dc2a, if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_dc2a::OriginForBlockStart(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true: *const Operation = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
                    );
                    let first_op_false: *const Operation = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
                    );
                    let true_goto = Operation::TryCast_GotoOp_const(first_op_true);
                    let false_goto = Operation::TryCast_GotoOp_const(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(merge_block, Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this))) {
                            AssemblerOpInterface_c410::Goto(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_dc2a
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
                                GraphVisitor_dc2a::MapToNewGraph(
                                    &raw const (*Self::Asm(this)).base_GraphVisitor_dc2a,
                                    merge_block,
                                ),
                            );
                            return V_None_::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                AssemblerOpInterface_c410::Goto(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_dc2a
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
                    if (*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceBranch_V_Word32_1e8a(
            this as *mut UniformReducerAdapter_796c,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        cond: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin =
                GraphVisitor_2c35::OriginForBlockStart(&raw const (*Self::Asm(this)).base_GraphVisitor_2c35, if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_2c35::OriginForBlockStart(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_2c35,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true: *const Operation = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
                    );
                    let first_op_false: *const Operation = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
                    );
                    let true_goto = Operation::TryCast_GotoOp_const(first_op_true);
                    let false_goto = Operation::TryCast_GotoOp_const(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(merge_block, Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this))) {
                            AssemblerOpInterface_93cf::Goto(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_2c35
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                GraphVisitor_2c35::MapToNewGraph(
                                    &raw const (*Self::Asm(this)).base_GraphVisitor_2c35,
                                    merge_block,
                                ),
                            );
                            return V_None_::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                AssemblerOpInterface_93cf::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                    if (*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceBranch_V_Word32_aede(
            this as *mut UniformReducerAdapter_1d40,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        cond: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin =
                GraphVisitor_98b2::OriginForBlockStart(&raw const (*Self::Asm(this)).base_GraphVisitor_98b2, if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_98b2::OriginForBlockStart(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_98b2,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true: *const Operation = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
                    );
                    let first_op_false: *const Operation = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
                    );
                    let true_goto = Operation::TryCast_GotoOp_const(first_op_true);
                    let false_goto = Operation::TryCast_GotoOp_const(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(merge_block, Assembler_GraphVisitor_0103::input_graph(Self::Asm(this))) {
                            AssemblerOpInterface_2bb6::Goto(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_98b2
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
                                GraphVisitor_98b2::MapToNewGraph(
                                    &raw const (*Self::Asm(this)).base_GraphVisitor_98b2,
                                    merge_block,
                                ),
                            );
                            return V_None_::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                AssemblerOpInterface_2bb6::Goto(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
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
                    if (*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceBranch_V_Word32_f0f0(
            this as *mut UniformReducerAdapter_e4c7,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        vtrue: V_Any,
        vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                if (*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_796c::ReduceSelect_V_Word32_V_Any_2148(
            this as *mut UniformReducerAdapter_796c,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        vtrue: V_Any,
        vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                if (*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_1d40::ReduceSelect_V_Word32_V_Any_9470(
            this as *mut UniformReducerAdapter_1d40,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        vtrue: V_Any,
        vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                if (*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_e4c7::ReduceSelect_V_Word32_V_Any_48bc(
            this as *mut UniformReducerAdapter_e4c7,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_dc2a::OriginForBlockStart(
                &raw const (*Self::Asm(this)).base_GraphVisitor_dc2a,
                destination,
            );
            if destination_origin.is_null() || !Block::IsMerge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
            );
            if Block::OpCountUpperBound(destination_origin)
                > BranchEliminationReducer_50a8_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_072c::CanCreateNVariables(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_0a00::data(Self::Asm(this))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
                    destination_origin,
                );
                let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
                let end_1 = iterator_range_b68d::end(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op: *const Operation =
                        Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                    if Operation::Is_DeoptimizeIfOp(op) {
                        break 'no_change;
                    }
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
                }
            }
            let branch = Operation::TryCast_BranchOp_const(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor_dc2a::MapToNewGraph_1_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    GraphVisitor_dc2a::CloneBlockAndGoto(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                        destination_origin,
                    );
                    return V_None_::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::Is_PhiOp(Graph::Get_const(
                            Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor_dc2a::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else if Self::CanBeConstantFolded(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            GraphVisitor_dc2a::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::Is_ReturnOp(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::PredecessorCount(Assembler_GraphVisitor_0a00::current_block(Self::Asm(this))) == 1
                    && Block::begin(Assembler_GraphVisitor_0a00::current_block(Self::Asm(this)))
                        .op_eq(Graph::next_operation_index(Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this))))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_0a00::current_block(Self::Asm(this)))
                        as *const Block;
                    if Operation::Is_SwitchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        prev_block,
                        Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_dc2a::CloneAndInlineBlock(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                    destination_origin,
                );
                return V_None_::new();
            } else {
                let goto_op = Operation::TryCast_GotoOp_const(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::ContainsOnlyPhisAndGoto(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor_dc2a::CloneAndInlineBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a,
                            destination_origin,
                        );
                        return V_None_::new();
                    }
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_796c,
            destination,
            is_backedge,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_2c35::OriginForBlockStart(
                &raw const (*Self::Asm(this)).base_GraphVisitor_2c35,
                destination,
            );
            if destination_origin.is_null() || !Block::IsMerge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
            );
            if Block::OpCountUpperBound(destination_origin)
                > BranchEliminationReducer_365f_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_fdbf::CanCreateNVariables(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_9ab6::data(Self::Asm(this))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
                    destination_origin,
                );
                let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
                let end_1 = iterator_range_b68d::end(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op: *const Operation =
                        Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                    if Operation::Is_DeoptimizeIfOp(op) {
                        break 'no_change;
                    }
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
                }
            }
            let branch = Operation::TryCast_BranchOp_const(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor_2c35::MapToNewGraph_1_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    GraphVisitor_2c35::CloneBlockAndGoto(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                        destination_origin,
                    );
                    return V_None_::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::Is_PhiOp(Graph::Get_const(
                            Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor_2c35::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else if Self::CanBeConstantFolded(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            GraphVisitor_2c35::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::Is_ReturnOp(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::PredecessorCount(Assembler_GraphVisitor_9ab6::current_block(Self::Asm(this))) == 1
                    && Block::begin(Assembler_GraphVisitor_9ab6::current_block(Self::Asm(this)))
                        .op_eq(Graph::next_operation_index(Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this))))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_9ab6::current_block(Self::Asm(this)))
                        as *const Block;
                    if Operation::Is_SwitchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        prev_block,
                        Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_2c35::CloneAndInlineBlock(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                    destination_origin,
                );
                return V_None_::new();
            } else {
                let goto_op = Operation::TryCast_GotoOp_const(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::ContainsOnlyPhisAndGoto(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor_2c35::CloneAndInlineBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35,
                            destination_origin,
                        );
                        return V_None_::new();
                    }
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_1d40,
            destination,
            is_backedge,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_98b2::OriginForBlockStart(
                &raw const (*Self::Asm(this)).base_GraphVisitor_98b2,
                destination,
            );
            if destination_origin.is_null() || !Block::IsMerge(destination_origin) {
                break 'no_change;
            }
            // Maximum size up to which we allow cloning a block. Cloning too large
            // blocks will lead to increasing the size of the graph too much, which will
            // lead to slower compile time, and larger generated code.
            // TODO(dmercadier): we might want to exclude Phis from this, since they are
            // typically removed when we clone a block. However, computing the number of
            // operations in a block excluding Phis is more costly (because we'd have to
            // iterate all of the operations one by one).
            // TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
            // reasonable). It could be useful to run a few benchmarks to see if we can
            // find a more optimal number.
            let last_op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
            );
            if Block::OpCountUpperBound(destination_origin)
                > BranchEliminationReducer_809d_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_60fb::CanCreateNVariables(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_0103::data(Self::Asm(this))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
                    destination_origin,
                );
                let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
                let end_1 = iterator_range_b68d::end(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op: *const Operation =
                        Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                    if Operation::Is_DeoptimizeIfOp(op) {
                        break 'no_change;
                    }
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
                }
            }
            let branch = Operation::TryCast_BranchOp_const(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor_98b2::MapToNewGraph_1_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    GraphVisitor_98b2::CloneBlockAndGoto(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                        destination_origin,
                    );
                    return V_None_::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::Is_PhiOp(Graph::Get_const(
                            Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor_98b2::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else if Self::CanBeConstantFolded(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            GraphVisitor_98b2::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                                destination_origin,
                            );
                            return V_None_::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::Is_ReturnOp(last_op) {
                // In case of the following pattern, the `Goto` is most likely going to be
                // folded into a jump table, so duplicating Block 5 will only increase the
                // amount of different targets within the jump table.
                //
                // Block 1:
                // [...]
                // SwitchOp()[2, 3, 4]
                //
                // Block 2:    Block 3:    Block 4:
                // Goto  5     Goto  5     Goto  6
                //
                // Block 5:                Block 6:
                // [...]                   [...]
                // ReturnOp
                if Block::PredecessorCount(Assembler_GraphVisitor_0103::current_block(Self::Asm(this))) == 1
                    && Block::begin(Assembler_GraphVisitor_0103::current_block(Self::Asm(this)))
                        .op_eq(Graph::next_operation_index(Assembler_GraphVisitor_0103::output_graph(Self::Asm(this))))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_0103::current_block(Self::Asm(this)))
                        as *const Block;
                    if Operation::Is_SwitchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        prev_block,
                        Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_98b2::CloneAndInlineBlock(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    destination_origin,
                );
                return V_None_::new();
            } else {
                let goto_op = Operation::TryCast_GotoOp_const(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::ContainsOnlyPhisAndGoto(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor_98b2::CloneAndInlineBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                            destination_origin,
                        );
                        return V_None_::new();
                    }
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_e4c7,
            destination,
            is_backedge,
        ))
    }
}

// Maximum size up to which we allow cloning a block. Cloning too large
// blocks will lead to increasing the size of the graph too much, which will
// lead to slower compile time, and larger generated code.
// TODO(dmercadier): we might want to exclude Phis from this, since they are
// typically removed when we clone a block. However, computing the number of
// operations in a block excluding Phis is more costly (because we'd have to
// iterate all of the operations one by one).
// TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
// reasonable). It could be useful to run a few benchmarks to see if we can
// find a more optimal number.
pub const BranchEliminationReducer_50a8_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

pub const BranchEliminationReducer_809d_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

pub const BranchEliminationReducer_365f_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceDeoptimizeIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: V_EagerFrameState,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_50a8_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_50a8_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut condition_value)).IsNonZero() && !negated)
                || ((*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut condition_value)).IsZero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceDeoptimize_78a5(
                    this as *mut UniformReducerAdapter_796c,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V_None_::Invalid();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceDeoptimizeIf_V_Word32_200c(
            this as *mut UniformReducerAdapter_796c,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceDeoptimizeIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: V_EagerFrameState,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_365f_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_365f_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut condition_value)).IsNonZero() && !negated)
                || ((*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut condition_value)).IsZero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceDeoptimize_c732(
                    this as *mut UniformReducerAdapter_1d40,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V_None_::Invalid();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceDeoptimizeIf_V_Word32_ab58(
            this as *mut UniformReducerAdapter_1d40,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceDeoptimizeIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: V_EagerFrameState,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_809d_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_809d_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut condition_value)).IsNonZero() && !negated)
                || ((*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut condition_value)).IsZero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceDeoptimize_ed66(
                    this as *mut UniformReducerAdapter_e4c7,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V_None_::Invalid();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceDeoptimizeIf_V_Word32_e739(
            this as *mut UniformReducerAdapter_e4c7,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_50a8_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_50a8_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface_c410::matcher(
                &raw const (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base,
            ))
            .Is_ConstantOp(V_AnyOrNone::new_Word32(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterface_c410::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base,
                if (*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut condition_value)).IsZero() { 0 } else { 1 },
            );
            if negated {
                AssemblerOpInterface_c410::TrapIfNot(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_dc2a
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
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterface_c410::TrapIf(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_dc2a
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
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_796c::ReduceTrapIf_V_Word32_dff3(
            this as *mut UniformReducerAdapter_796c,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_365f_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_365f_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface_93cf::matcher(
                &raw const (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
            ))
            .Is_ConstantOp(V_AnyOrNone::new_Word32(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterface_93cf::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                if (*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut condition_value)).IsZero() { 0 } else { 1 },
            );
            if negated {
                AssemblerOpInterface_93cf::TrapIfNot(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterface_93cf::TrapIf(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_1d40::ReduceTrapIf_V_Word32_90dd(
            this as *mut UniformReducerAdapter_1d40,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_809d_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_809d_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface_2bb6::matcher(
                &raw const (*Self::Asm(this))
                    .base_GraphVisitor_98b2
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
            ))
            .Is_ConstantOp(V_AnyOrNone::new_Word32(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterface_2bb6::Word32Constant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_98b2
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
                if (*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut condition_value)).IsZero() { 0 } else { 1 },
            );
            if negated {
                AssemblerOpInterface_2bb6::TrapIfNot(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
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
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterface_2bb6::TrapIf(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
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
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceTrapIf_V_Word32_f390(
            this as *mut UniformReducerAdapter_e4c7,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl BranchEliminationReducer_50a8 {
    // Resets {known_conditions_} and {dominator_path_} up to the 1st dominator of
    // {block} that they contain.
    #[inline]
    pub unsafe fn ResetToBlock(this: *mut Self, block: *mut Block) {
        let mut target =
            RandomAccessStackDominatorNode_Block::GetDominator(block as *const RandomAccessStackDominatorNode_Block);
        while !ZoneVector_Block_ptr::empty(&raw const (*this).dominator_path_)
            && !target.is_null()
            && *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) != target
        {
            if RandomAccessStackDominatorNode_Block::Depth(
                *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_)
                    as *const RandomAccessStackDominatorNode_Block,
            ) > RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                Self::ClearCurrentEntries(this);
            } else if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector_Block_ptr::back(
                &raw mut (*this).dominator_path_,
            )
                as *const RandomAccessStackDominatorNode_Block)
                < RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::ClearCurrentEntries(this);
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            }
        }
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ResetToBlock(this: *mut Self, block: *mut Block) {
        let mut target =
            RandomAccessStackDominatorNode_Block::GetDominator(block as *const RandomAccessStackDominatorNode_Block);
        while !ZoneVector_Block_ptr::empty(&raw const (*this).dominator_path_)
            && !target.is_null()
            && *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) != target
        {
            if RandomAccessStackDominatorNode_Block::Depth(
                *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_)
                    as *const RandomAccessStackDominatorNode_Block,
            ) > RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                Self::ClearCurrentEntries(this);
            } else if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector_Block_ptr::back(
                &raw mut (*this).dominator_path_,
            )
                as *const RandomAccessStackDominatorNode_Block)
                < RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::ClearCurrentEntries(this);
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            }
        }
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ResetToBlock(this: *mut Self, block: *mut Block) {
        let mut target =
            RandomAccessStackDominatorNode_Block::GetDominator(block as *const RandomAccessStackDominatorNode_Block);
        while !ZoneVector_Block_ptr::empty(&raw const (*this).dominator_path_)
            && !target.is_null()
            && *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) != target
        {
            if RandomAccessStackDominatorNode_Block::Depth(
                *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_)
                    as *const RandomAccessStackDominatorNode_Block,
            ) > RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                Self::ClearCurrentEntries(this);
            } else if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector_Block_ptr::back(
                &raw mut (*this).dominator_path_,
            )
                as *const RandomAccessStackDominatorNode_Block)
                < RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::ClearCurrentEntries(this);
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            }
        }
    }
}

impl BranchEliminationReducer_50a8 {
    // Removes the latest entry in {known_conditions_} and {dominator_path_}.
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::DropLastLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::DropLastLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::DropLastLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
    }
}

impl BranchEliminationReducer_50a8 {
    // ReplayMissingPredecessors adds to {known_conditions_} and {dominator_path_}
    // the conditions/blocks that related to the dominators of {block} that are
    // not already present. This can happen when control-flow changes during the
    // CopyingPhase, which results in a block being visited not right after
    // its dominator. For instance, when optimizing a double-diamond like:
    //
    //                  B0
    //                 /  \
    //                /    \
    //               B1    B2
    //                \    /
    //                 \  /
    //                  B3
    //                 /  \
    //                /    \
    //               B4    B5
    //                \    /
    //                 \  /
    //                  B6
    //                 /  \
    //                /    \
    //               B7    B8
    //                \    /
    //                 \  /
    //                  B9
    //
    // In this example, where B0, B3 and B6 branch on the same condition, the
    // blocks are actually visited in the following order: B0 - B1 - B3/1 - B2 -
    // B3/2 - B4 - B5 - ... (note how B3 is duplicated and visited twice because
    // from B1/B2 its branch condition is already known; I've noted the duplicated
    // blocks as B3/1 and B3/2). In the new graph, the dominator of B4 is B3/1 and
    // the dominator of B5 is B3/2. Except that upon visiting B4, the last visited
    // block is not B3/1 but rather B3/2, so, we have to reset {known_conditions_}
    // to B0, and thus miss that we actually know branch condition of B0/B3/B6 and
    // we thus won't optimize the 3rd diamond.
    //
    // To overcome this issue, ReplayMissingPredecessors will add the information
    // of the missing predecessors of the current block to {known_conditions_}. In
    // the example above, this means that when visiting B4,
    // ReplayMissingPredecessors will add the information of B3/1 to
    // {known_conditions_}.
    #[inline]
    pub unsafe fn ReplayMissingPredecessors(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::large!(missing_blocks, SmallVector_Block_ptr_32);
        SmallVector_Block_ptr_32::ctor(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) {
            SmallVector_Block_ptr_32::push_back(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = Reversed_SmallVector_Block_ptr_32(missing_blocks);
        let mut begin_1: reverse_iterator_Block_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator_Block_ptr_ptr = range_1.end();
        while op_ne_Block_ptr_ptr_Block_ptr_ptr(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
                    );
                    let branch = Operation::TryCast_BranchOp_const(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let mut condition_value = BranchEliminationReducer_50a8_KnownCondition::new();
                        if Block::index((*branch).if_true).valid() {
                            condition_value = if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_50a8_KnownCondition::NonZero()
                            } else {
                                BranchEliminationReducer_50a8_KnownCondition::Zero()
                            };
                        } else {
                            condition_value = if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_50a8_KnownCondition::Zero()
                            } else {
                                BranchEliminationReducer_50a8_KnownCondition::NonZero()
                            };
                        }
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::TryCast_SwitchOp(op);
                        if !switch_op.is_null() {
                            if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                            ) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            let range_2: *const Vector_Case = &raw const (*switch_op).cases;
                            for cas in rt::each((*range_2).begin(), (*range_2).end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_50a8_KnownCondition::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator_Block_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ReplayMissingPredecessors(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::large!(missing_blocks, SmallVector_Block_ptr_32);
        SmallVector_Block_ptr_32::ctor(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) {
            SmallVector_Block_ptr_32::push_back(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = Reversed_SmallVector_Block_ptr_32(missing_blocks);
        let mut begin_1: reverse_iterator_Block_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator_Block_ptr_ptr = range_1.end();
        while op_ne_Block_ptr_ptr_Block_ptr_ptr(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
                    );
                    let branch = Operation::TryCast_BranchOp_const(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let mut condition_value = BranchEliminationReducer_365f_KnownCondition::new();
                        if Block::index((*branch).if_true).valid() {
                            condition_value = if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_365f_KnownCondition::NonZero()
                            } else {
                                BranchEliminationReducer_365f_KnownCondition::Zero()
                            };
                        } else {
                            condition_value = if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_365f_KnownCondition::Zero()
                            } else {
                                BranchEliminationReducer_365f_KnownCondition::NonZero()
                            };
                        }
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::TryCast_SwitchOp(op);
                        if !switch_op.is_null() {
                            if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                            ) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            let range_2: *const Vector_Case = &raw const (*switch_op).cases;
                            for cas in rt::each((*range_2).begin(), (*range_2).end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_365f_KnownCondition::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator_Block_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ReplayMissingPredecessors(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::large!(missing_blocks, SmallVector_Block_ptr_32);
        SmallVector_Block_ptr_32::ctor(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) {
            SmallVector_Block_ptr_32::push_back(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = Reversed_SmallVector_Block_ptr_32(missing_blocks);
        let mut begin_1: reverse_iterator_Block_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator_Block_ptr_ptr = range_1.end();
        while op_ne_Block_ptr_ptr_Block_ptr_ptr(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
                    );
                    let branch = Operation::TryCast_BranchOp_const(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let mut condition_value = BranchEliminationReducer_809d_KnownCondition::new();
                        if Block::index((*branch).if_true).valid() {
                            condition_value = if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_809d_KnownCondition::NonZero()
                            } else {
                                BranchEliminationReducer_809d_KnownCondition::Zero()
                            };
                        } else {
                            condition_value = if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_809d_KnownCondition::Zero()
                            } else {
                                BranchEliminationReducer_809d_KnownCondition::NonZero()
                            };
                        }
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::TryCast_SwitchOp(op);
                        if !switch_op.is_null() {
                            if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                            ) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            let range_2: *const Vector_Case = &raw const (*switch_op).cases;
                            for cas in rt::each((*range_2).begin(), (*range_2).end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_809d_KnownCondition::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator_Block_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }
}

impl BranchEliminationReducer_50a8 {
    // Checks that {idx} only depends on only on Constants or on Phi whose input
    // from the current block is a Constant, and on a least one Phi (whose input
    // from the current block is a Constant). If it is the case and {idx} is used
    // in a Branch, then the Branch's block could be cloned in the current block,
    // and {idx} could then be constant-folded away such that the Branch becomes a
    // Goto.
    #[inline]
    pub unsafe fn CanBeConstantFolded(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_50a8_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op: *const Operation = Graph::Get_const(Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)), idx);
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::Is_ConstantOp(op);
        }
        if Operation::Is_PhiOp(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_0a00::current_block(Self::Asm(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::CanBeConstantFolded(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                true,
                depth,
            );
        } else if Operation::Is_ConstantOp(op) {
            return true;
        } else if (*op).input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, LoadRootRegister).
            return false;
        } else if !OpEffects::can_be_constant_folded(&Operation::Effects(op)) {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..(*op).input_count as i32 {
            if !Self::CanBeConstantFolded(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth.wrapping_add(1),
            ) {
                return false;
            }
        }
        has_phi
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn CanBeConstantFolded(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_365f_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op: *const Operation = Graph::Get_const(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)), idx);
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::Is_ConstantOp(op);
        }
        if Operation::Is_PhiOp(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_9ab6::current_block(Self::Asm(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::CanBeConstantFolded(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                true,
                depth,
            );
        } else if Operation::Is_ConstantOp(op) {
            return true;
        } else if (*op).input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, LoadRootRegister).
            return false;
        } else if !OpEffects::can_be_constant_folded(&Operation::Effects(op)) {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..(*op).input_count as i32 {
            if !Self::CanBeConstantFolded(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth.wrapping_add(1),
            ) {
                return false;
            }
        }
        has_phi
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn CanBeConstantFolded(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_809d_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op: *const Operation = Graph::Get_const(Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)), idx);
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::Is_ConstantOp(op);
        }
        if Operation::Is_PhiOp(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_0103::current_block(Self::Asm(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::CanBeConstantFolded(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                true,
                depth,
            );
        } else if Operation::Is_ConstantOp(op) {
            return true;
        } else if (*op).input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, LoadRootRegister).
            return false;
        } else if !OpEffects::can_be_constant_folded(&Operation::Effects(op)) {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..(*op).input_count as i32 {
            if !Self::CanBeConstantFolded(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth.wrapping_add(1),
            ) {
                return false;
            }
        }
        has_phi
    }
}

// We limit the depth of the search to {kMaxDepth} in order to avoid
// potentially visiting a lot of nodes.
pub const BranchEliminationReducer_809d_CanBeConstantFolded_kMaxDepth: i32 = 4;

pub const BranchEliminationReducer_50a8_CanBeConstantFolded_kMaxDepth: i32 = 4;

pub const BranchEliminationReducer_365f_CanBeConstantFolded_kMaxDepth: i32 = 4;

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn ContainsOnlyPhisAndGoto(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)),
            block,
        ));
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            if !Operation::Is_PhiOp(op) {
                return false;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn ContainsOnlyPhisAndGoto(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)),
            block,
        ));
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            if !Operation::Is_PhiOp(op) {
                return false;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn ContainsOnlyPhisAndGoto(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
            block,
        ));
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            if !Operation::Is_PhiOp(op) {
                return false;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl BranchEliminationReducer_50a8 {
    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> optional_i32 {
        let mut cond_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(
            &raw mut (*this).known_conditions_,
            V_Word32::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut cond_value)).IsExact()
        {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*__Cr_optional_KnownCondition_99bd8::op_arrow(&raw mut cond_value)).value(),
            );
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

impl BranchEliminationReducer_365f {
    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> optional_i32 {
        let mut cond_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(
            &raw mut (*this).known_conditions_,
            V_Word32::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut cond_value)).IsExact()
        {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*__Cr_optional_KnownCondition_05f84::op_arrow(&raw mut cond_value)).value(),
            );
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

impl BranchEliminationReducer_809d {
    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> optional_i32 {
        let mut cond_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(
            &raw mut (*this).known_conditions_,
            V_Word32::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut cond_value)).IsExact()
        {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*__Cr_optional_KnownCondition_66e1f::op_arrow(&raw mut cond_value)).value(),
            );
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

pub type BranchEliminationReducer_50a8_KnownConditionType = u8;
pub mod branch_elimination_reducer_50a8_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

pub type BranchEliminationReducer_365f_KnownConditionType = u8;
pub mod branch_elimination_reducer_365f_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

pub type BranchEliminationReducer_809d_KnownConditionType = u8;
pub mod branch_elimination_reducer_809d_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_50a8_KnownCondition {
    pub type_: BranchEliminationReducer_50a8_KnownConditionType,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_365f_KnownCondition {
    pub type_: BranchEliminationReducer_365f_KnownConditionType,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_809d_KnownCondition {
    pub type_: BranchEliminationReducer_809d_KnownConditionType,
    pub value_: i32,
}

impl BranchEliminationReducer_50a8_KnownCondition {
    // TODO(dmercadier): remove this constructor once we've moved to using a
    // SnapshotTable instead of a LayeredHashMap.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: branch_elimination_reducer_50a8_known_condition_type::kInvalid, value_: 0 }
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: branch_elimination_reducer_365f_known_condition_type::kInvalid, value_: 0 }
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: branch_elimination_reducer_809d_known_condition_type::kInvalid, value_: 0 }
    }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_50a8_known_condition_type::kAnyNonZero)
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_365f_known_condition_type::kAnyNonZero)
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_809d_known_condition_type::kAnyNonZero)
    }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_50a8_known_condition_type::kExact, value)
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_365f_known_condition_type::kExact, value)
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_809d_known_condition_type::kExact, value)
    }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_50a8_known_condition_type::kExact }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_365f_known_condition_type::kExact }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_809d_known_condition_type::kExact }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_50a8_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_50a8_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_50a8_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_365f_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_365f_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_365f_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_809d_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_809d_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_809d_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType_i32(
        type_: BranchEliminationReducer_50a8_KnownConditionType,
        value: i32,
    ) -> Self {
        Self { type_, value_: value }
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType_i32(
        type_: BranchEliminationReducer_365f_KnownConditionType,
        value: i32,
    ) -> Self {
        Self { type_, value_: value }
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType_i32(
        type_: BranchEliminationReducer_809d_KnownConditionType,
        value: i32,
    ) -> Self {
        Self { type_, value_: value }
    }
}

impl BranchEliminationReducer_50a8_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_50a8_KnownConditionType) -> Self {
        Self { type_, value_: 0 }
    }
}

impl BranchEliminationReducer_365f_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_365f_KnownConditionType) -> Self {
        Self { type_, value_: 0 }
    }
}

impl BranchEliminationReducer_809d_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_809d_KnownConditionType) -> Self {
        Self { type_, value_: 0 }
    }
}
