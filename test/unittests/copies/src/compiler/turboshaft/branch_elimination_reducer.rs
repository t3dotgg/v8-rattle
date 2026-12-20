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
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OperationIterator_const_Operation_const_Graph, RandomAccessStackDominatorNode_Block,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OpIndex, OptionalV_EagerFrameState, V_Any, V_AnyOrNone, V_EagerFrameState, V_None_, V_Word32,
};
use crate::src::compiler::turboshaft::operations::{BranchOp, OpEffects, Operation, SelectOp_Implementation, SwitchOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::copies::base::iterator::{IterateWithoutLast_9368, Reversed_SmallVector_Block_ptr_32, iterator_range_b68d};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_Block_ptr_ptr_Block_ptr_ptr, reverse_iterator_Block_ptr_ptr,
};
use crate::src::zone::zone_containers::ZoneVector_Block_ptr;
use crate::test_::unittests::copies::lib::__optional::optional::{
    __Cr_optional_KnownCondition_0cceb, __Cr_optional_KnownCondition_332b2,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_d6e9, AssemblerOpInterface_ec4f, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    EmitProjectionReducer_a72d,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::{GraphVisitor_cea6, GraphVisitor_e067};
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616, turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_c419;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_45ad, UniformReducerAdapter_cbd2,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_2c3b, VariableReducer_c366,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_2711 {
    pub base: EmitProjectionReducer_a72d,
    // TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    // {known_conditions_}, and to reuse the existing merging/replay logic of the
    // SnapshotTable.
    pub dominator_path_: ZoneVector_Block_ptr,
    pub known_conditions_: turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe,
}

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_a72d::ctor(this as *mut EmitProjectionReducer_a72d);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_a72d::dtor(this as *mut EmitProjectionReducer_a72d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_6d30 {
    pub base: MachineOptimizationReducer_c419,
    // TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    // {known_conditions_}, and to reuse the existing merging/replay logic of the
    // SnapshotTable.
    pub dominator_path_: ZoneVector_Block_ptr,
    pub known_conditions_: turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616,
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_c419::ctor(this as *mut MachineOptimizationReducer_c419);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this))).wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_c419::dtor(this as *mut MachineOptimizationReducer_c419);
    }
}

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d67f {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d67f
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_edd0 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_edd0
    }
}

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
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
                Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
            );
            let branch = Operation::TryCast_BranchOp_const(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_2711_KnownCondition = if (*branch).if_true == new_block {
                    BranchEliminationReducer_2711_KnownCondition::NonZero()
                } else {
                    BranchEliminationReducer_2711_KnownCondition::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::TryCast_SwitchOp(op);
                if !switch_op.is_null() {
                    if turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Contains(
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
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_2711_KnownCondition::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                }
            }
        }
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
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
                Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
            );
            let branch = Operation::TryCast_BranchOp_const(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_6d30_KnownCondition = if (*branch).if_true == new_block {
                    BranchEliminationReducer_6d30_KnownCondition::NonZero()
                } else {
                    BranchEliminationReducer_6d30_KnownCondition::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::TryCast_SwitchOp(op);
                if !switch_op.is_null() {
                    if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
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
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_6d30_KnownCondition::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                }
            }
        }
    }
}

impl BranchEliminationReducer_2711 {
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
                        AssemblerOpInterface_ec4f::Goto(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                            (*cas).destination,
                        );
                        return V_None_::Invalid();
                    }
                }
                AssemblerOpInterface_ec4f::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                    default_case,
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceSwitch_V_Word32_e7dd(
            this as *mut UniformReducerAdapter_45ad,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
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
                        AssemblerOpInterface_d6e9::Goto(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            (*cas).destination,
                        );
                        return V_None_::Invalid();
                    }
                }
                AssemblerOpInterface_d6e9::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    default_case,
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer_c419::ReduceSwitch(
            this as *mut MachineOptimizationReducer_c419,
            input,
            cases,
            default_case,
            default_hint,
        )
    }
}

impl BranchEliminationReducer_2711 {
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
                GraphVisitor_cea6::OriginForBlockStart(&raw const (*Self::Asm(this)).base_GraphVisitor_cea6, if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_cea6::OriginForBlockStart(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_cea6,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true: *const Operation = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
                    );
                    let first_op_false: *const Operation = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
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
                        if !Block::HasPhis(merge_block, Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this))) {
                            AssemblerOpInterface_ec4f::Goto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                                GraphVisitor_cea6::MapToNewGraph(
                                    &raw const (*Self::Asm(this)).base_GraphVisitor_cea6,
                                    merge_block,
                                ),
                            );
                            return V_None_::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                AssemblerOpInterface_ec4f::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                    if (*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceBranch_V_Word32_8f85(
            this as *mut UniformReducerAdapter_45ad,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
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
                GraphVisitor_e067::OriginForBlockStart(&raw const (*Self::Asm(this)).base_GraphVisitor_e067, if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_e067::OriginForBlockStart(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_e067,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true: *const Operation = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
                    );
                    let first_op_false: *const Operation = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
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
                        if !Block::HasPhis(merge_block, Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this))) {
                            AssemblerOpInterface_d6e9::Goto(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                GraphVisitor_e067::MapToNewGraph(
                                    &raw const (*Self::Asm(this)).base_GraphVisitor_e067,
                                    merge_block,
                                ),
                            );
                            return V_None_::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                AssemblerOpInterface_d6e9::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    if (*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V_None_::Invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer_c419::ReduceBranch(
            this as *mut MachineOptimizationReducer_c419,
            cond.base,
            if_true,
            if_false,
            hint,
        )
    }
}

impl BranchEliminationReducer_2711 {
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
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                if (*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_45ad::ReduceSelect_V_Word32_V_Any_a461(
            this as *mut UniformReducerAdapter_45ad,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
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
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.to_bool() {
                if (*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        MachineOptimizationReducer_c419::ReduceSelect(
            this as *mut MachineOptimizationReducer_c419,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        )
    }
}

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_cea6::OriginForBlockStart(
                &raw const (*Self::Asm(this)).base_GraphVisitor_cea6,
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
                Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
            );
            if Block::OpCountUpperBound(destination_origin)
                > BranchEliminationReducer_2711_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_c366::CanCreateNVariables(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_d67f::data(Self::Asm(this))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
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
                let condition = GraphVisitor_cea6::MapToNewGraph_1_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    GraphVisitor_cea6::CloneBlockAndGoto(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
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
                            Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor_cea6::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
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
                            GraphVisitor_cea6::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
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
                if Block::PredecessorCount(Assembler_GraphVisitor_d67f::current_block(Self::Asm(this))) == 1
                    && Block::begin(Assembler_GraphVisitor_d67f::current_block(Self::Asm(this)))
                        .op_eq(Graph::next_operation_index(Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this))))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_d67f::current_block(Self::Asm(this)))
                        as *const Block;
                    if Operation::Is_SwitchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        prev_block,
                        Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_cea6::CloneAndInlineBlock(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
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
                        GraphVisitor_cea6::CloneAndInlineBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6,
                            destination_origin,
                        );
                        return V_None_::new();
                    }
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_45ad,
            destination,
            is_backedge,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_e067::OriginForBlockStart(
                &raw const (*Self::Asm(this)).base_GraphVisitor_e067,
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
                Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
            );
            if Block::OpCountUpperBound(destination_origin)
                > BranchEliminationReducer_6d30_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_2c3b::CanCreateNVariables(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_edd0::data(Self::Asm(this))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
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
                let condition = GraphVisitor_e067::MapToNewGraph_1_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    GraphVisitor_e067::CloneBlockAndGoto(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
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
                            Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor_e067::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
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
                            GraphVisitor_e067::CloneBlockAndGoto(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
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
                if Block::PredecessorCount(Assembler_GraphVisitor_edd0::current_block(Self::Asm(this))) == 1
                    && Block::begin(Assembler_GraphVisitor_edd0::current_block(Self::Asm(this)))
                        .op_eq(Graph::next_operation_index(Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this))))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_edd0::current_block(Self::Asm(this)))
                        as *const Block;
                    if Operation::Is_SwitchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        prev_block,
                        Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_e067::CloneAndInlineBlock(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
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
                        GraphVisitor_e067::CloneAndInlineBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067,
                            destination_origin,
                        );
                        return V_None_::new();
                    }
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_cbd2,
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
pub const BranchEliminationReducer_2711_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

pub const BranchEliminationReducer_6d30_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

impl BranchEliminationReducer_2711 {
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_2711_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_2711_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut condition_value)).IsNonZero() && !negated)
                || ((*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut condition_value)).IsZero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceDeoptimize_7b6f(
                    this as *mut UniformReducerAdapter_45ad,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V_None_::Invalid();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceDeoptimizeIf_V_Word32_3e99(
            this as *mut UniformReducerAdapter_45ad,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_6d30_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_6d30_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut condition_value)).IsNonZero() && !negated)
                || ((*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut condition_value)).IsZero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimize_fee4(
                    this as *mut UniformReducerAdapter_cbd2,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V_None_::Invalid();
            }
        }
        MachineOptimizationReducer_c419::ReduceDeoptimizeIf(
            this as *mut MachineOptimizationReducer_c419,
            condition,
            frame_state,
            negated,
            parameters,
        )
    }
}

impl BranchEliminationReducer_2711 {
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_2711_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_2711_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface_ec4f::matcher(
                &raw const (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
            ))
            .Is_ConstantOp(V_AnyOrNone::new_Word32(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterface_ec4f::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                if (*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut condition_value)).IsZero() { 0 } else { 1 },
            );
            if negated {
                AssemblerOpInterface_ec4f::TrapIfNot(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterface_ec4f::TrapIf(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_45ad::ReduceTrapIf_V_Word32_905e(
            this as *mut UniformReducerAdapter_45ad,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl BranchEliminationReducer_6d30 {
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.has_value() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_6d30_KnownCondition::NonZero()
                    } else {
                        BranchEliminationReducer_6d30_KnownCondition::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface_d6e9::matcher(
                &raw const (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
            ))
            .Is_ConstantOp(V_AnyOrNone::new_Word32(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterface_d6e9::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                if (*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut condition_value)).IsZero() { 0 } else { 1 },
            );
            if negated {
                AssemblerOpInterface_d6e9::TrapIfNot(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterface_d6e9::TrapIf(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V_None_::Invalid();
        }
        MachineOptimizationReducer_c419::ReduceTrapIf(
            this as *mut MachineOptimizationReducer_c419,
            condition,
            frame_state,
            negated,
            trap_id,
        )
    }
}

impl BranchEliminationReducer_2711 {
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

impl BranchEliminationReducer_6d30 {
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

impl BranchEliminationReducer_2711 {
    // Removes the latest entry in {known_conditions_} and {dominator_path_}.
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::DropLastLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::DropLastLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }
}

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
    }
}

impl BranchEliminationReducer_2711 {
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
                        Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
                    );
                    let branch = Operation::TryCast_BranchOp_const(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let mut condition_value = BranchEliminationReducer_2711_KnownCondition::new();
                        if Block::index((*branch).if_true).valid() {
                            condition_value = if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_2711_KnownCondition::NonZero()
                            } else {
                                BranchEliminationReducer_2711_KnownCondition::Zero()
                            };
                        } else {
                            condition_value = if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_2711_KnownCondition::Zero()
                            } else {
                                BranchEliminationReducer_2711_KnownCondition::NonZero()
                            };
                        }
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::TryCast_SwitchOp(op);
                        if !switch_op.is_null() {
                            if turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Contains(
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
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_2711_KnownCondition::Exact((*cas).value),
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

impl BranchEliminationReducer_6d30 {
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
                        Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
                    );
                    let branch = Operation::TryCast_BranchOp_const(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let mut condition_value = BranchEliminationReducer_6d30_KnownCondition::new();
                        if Block::index((*branch).if_true).valid() {
                            condition_value = if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_6d30_KnownCondition::NonZero()
                            } else {
                                BranchEliminationReducer_6d30_KnownCondition::Zero()
                            };
                        } else {
                            condition_value = if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_6d30_KnownCondition::Zero()
                            } else {
                                BranchEliminationReducer_6d30_KnownCondition::NonZero()
                            };
                        }
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::TryCast_SwitchOp(op);
                        if !switch_op.is_null() {
                            if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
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
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_6d30_KnownCondition::Exact((*cas).value),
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

impl BranchEliminationReducer_2711 {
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
        if depth > BranchEliminationReducer_2711_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op: *const Operation = Graph::Get_const(Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)), idx);
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::Is_ConstantOp(op);
        }
        if Operation::Is_PhiOp(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_d67f::current_block(Self::Asm(this))),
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

impl BranchEliminationReducer_6d30 {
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
        if depth > BranchEliminationReducer_6d30_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op: *const Operation = Graph::Get_const(Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)), idx);
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::Is_ConstantOp(op);
        }
        if Operation::Is_PhiOp(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_edd0::current_block(Self::Asm(this))),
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
pub const BranchEliminationReducer_2711_CanBeConstantFolded_kMaxDepth: i32 = 4;

pub const BranchEliminationReducer_6d30_CanBeConstantFolded_kMaxDepth: i32 = 4;

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn ContainsOnlyPhisAndGoto(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)),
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

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn ContainsOnlyPhisAndGoto(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)),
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

impl BranchEliminationReducer_2711 {
    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> optional_i32 {
        let mut cond_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_727fe::Get(
            &raw mut (*this).known_conditions_,
            V_Word32::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut cond_value)).IsExact()
        {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*__Cr_optional_KnownCondition_0cceb::op_arrow(&raw mut cond_value)).value(),
            );
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

impl BranchEliminationReducer_6d30 {
    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> optional_i32 {
        let mut cond_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(
            &raw mut (*this).known_conditions_,
            V_Word32::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.has_value()
            && (*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut cond_value)).IsExact()
        {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(
                (*__Cr_optional_KnownCondition_332b2::op_arrow(&raw mut cond_value)).value(),
            );
        }
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

pub type BranchEliminationReducer_2711_KnownConditionType = u8;
pub mod branch_elimination_reducer_2711_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

pub type BranchEliminationReducer_6d30_KnownConditionType = u8;
pub mod branch_elimination_reducer_6d30_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_2711_KnownCondition {
    pub type_: BranchEliminationReducer_2711_KnownConditionType,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_6d30_KnownCondition {
    pub type_: BranchEliminationReducer_6d30_KnownConditionType,
    pub value_: i32,
}

impl BranchEliminationReducer_2711_KnownCondition {
    // TODO(dmercadier): remove this constructor once we've moved to using a
    // SnapshotTable instead of a LayeredHashMap.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: branch_elimination_reducer_2711_known_condition_type::kInvalid, value_: 0 }
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: branch_elimination_reducer_6d30_known_condition_type::kInvalid, value_: 0 }
    }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_2711_known_condition_type::kAnyNonZero)
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_6d30_known_condition_type::kAnyNonZero)
    }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_2711_known_condition_type::kExact, value)
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_6d30_known_condition_type::kExact, value)
    }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_2711_known_condition_type::kExact }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_6d30_known_condition_type::kExact }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_2711_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_2711_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_2711_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_6d30_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_6d30_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_6d30_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType_i32(
        type_: BranchEliminationReducer_2711_KnownConditionType,
        value: i32,
    ) -> Self {
        Self { type_, value_: value }
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType_i32(
        type_: BranchEliminationReducer_6d30_KnownConditionType,
        value: i32,
    ) -> Self {
        Self { type_, value_: value }
    }
}

impl BranchEliminationReducer_2711_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_2711_KnownConditionType) -> Self {
        Self { type_, value_: 0 }
    }
}

impl BranchEliminationReducer_6d30_KnownCondition {
    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_6d30_KnownConditionType) -> Self {
        Self { type_, value_: 0 }
    }
}
