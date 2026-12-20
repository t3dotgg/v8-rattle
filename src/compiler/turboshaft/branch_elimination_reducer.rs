// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_KnownCondition_05f84, __Cr_optional_KnownCondition_66e1f,
    __Cr_optional_KnownCondition_99bd8,
};
use crate::src::base::iterator::{base_Reversed_T_104_473a1, iterator_range};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ac348};
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00,
    Assembler_GraphVisitor_9ab6, EmitProjectionReducer, GraphEmitter, GraphEmitter_3092, GraphEmitter_7f85,
    GraphEmitter_fd6c, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_98b2};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator, RandomAccessStackDominatorNode_Block};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, EagerFrameState, None_, OpIndex, OptionalV, V, V_AnyOrNone, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer_9dc1, turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::layered_hash_map::{
    LayeredHashMap, turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a, turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_4207;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, DeoptimizeIfOp, GotoOp, OpEffects, Operation, OperationT, PhiOp, ReturnOp, SelectOp_Implementation,
    SwitchOp, SwitchOp_Case, opcode_,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducer_60ea, ValueNumberingReducer_dc90, ValueNumberingReducer_eec5,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducer_60fb};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::copies::base::iterator::IterateWithoutLast_9368;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer<Next> {
    pub base: Next,
    /// TODO(dmercadier): use the SnapshotTable to replace {dominator_path_} and
    /// {known_conditions_}, and to reuse the existing merging/replay logic of the
    /// SnapshotTable.
    pub dominator_path_: ZoneVector<*mut Block>,
    pub known_conditions_: LayeredHashMap<BranchEliminationReducer_KnownCondition<Next>>,
}

impl BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_dc90>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_66cdf(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_dc90>::turboshaft_ctor_fe493(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_dc90>,
        );
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_0a00,
            >(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_0a00::input_graph(
                Self::Asm::<Assembler_GraphVisitor_0a00>(this),
            ))
            .wrapping_mul(2),
        );
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_0385a(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_dc90::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_dc90, new_block);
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
        Self::turboshaft_ReplayMissingPredecessors_Block_ptr_88744(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions_}.
            let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            ) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_KnownCondition<
                    EmitProjectionReducer<ValueNumberingReducer_dc90>,
                > = if (*branch).if_true == new_block {
                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::NonZero()
                } else {
                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    SwitchOp,
                    { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                >(op);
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
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_dc90>,
                                >::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                    // We are in the default case, which means that we are not learning
                    // anything about `switch_op->input()`.
                }
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_89990(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: base_Vector_02473<SwitchOp_Case>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut cond_value) {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Goto_Block_ptr_7b922(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this))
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
                        return V::<None_>::Invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Goto_Block_ptr_7b922(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this))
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
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceSwitch_V_Word32_a8ab(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_6a152(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin =
                GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a,
                    if_true,
                );
            if !if_true_origin.is_null() {
                let if_false_origin =
                    GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::OriginForBlockStart(
                        &raw const (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a,
                        if_false,
                    );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                    );
                    let first_op_false = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                    );
                    let true_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_true);
                    let false_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(
                            merge_block,
                            Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Goto_Block_ptr_7b922(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, merge_block));
                            return V::<None_>::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Goto_Block_ptr_7b922(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this))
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
                    if (*__Cr_optional_KnownCondition_99bd8::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceBranch_V_Word32_1e8a(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_22204(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                if (*__Cr_optional_KnownCondition_99bd8::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceSelect_V_Word32_V_Any_2148(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_e3a30(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin =
                GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a,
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
            let last_op = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            );
            if Block::OpCountUpperBound(destination_origin) > BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CanCreateNVariables_usize_3ec5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base, Block::OpCountUpperBound(destination_origin) as usize) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_0a00::data(Self::Asm::<Assembler_GraphVisitor_0a00>(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                    destination_origin,
                );
                let mut begin_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
                let end_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                    if Operation::turboshaft_Is_const_1005_d8ecd::<
                        { OperationT::<DeoptimizeIfOp>::turboshaft_opcode_2ee64 },
                    >(op)
                    {
                        break 'no_change;
                    }
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
                }
            }
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_MapToNewGraph_1_Word32_V_Word32_i32_263_b9ae5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, BranchOp::condition(branch), -1);
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CloneBlockAndGoto_Block_ptr_c60df(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, destination_origin);
                    return V::<None_>::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                            Graph::Get_const(
                                Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(
                                    this,
                                )),
                                BranchOp::condition(branch).base,
                            ),
                        ) {
                            GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CloneBlockAndGoto_Block_ptr_c60df(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, destination_origin);
                            return V::<None_>::new();
                        } else if Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_28737(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CloneBlockAndGoto_Block_ptr_c60df(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, destination_origin);
                            return V::<None_>::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>(
                last_op,
            ) {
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
                if Block::PredecessorCount(Assembler_GraphVisitor_0a00::current_block(Self::Asm::<
                    Assembler_GraphVisitor_0a00,
                >(this)))
                    == 1
                    && Block::begin(Assembler_GraphVisitor_0a00::current_block(
                        Self::Asm::<Assembler_GraphVisitor_0a00>(this),
                    ))
                    .op_eq(Graph::next_operation_index(
                        Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                    ))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_0a00::current_block(Self::Asm::<
                        Assembler_GraphVisitor_0a00,
                    >(
                        this
                    ))) as *const Block;
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>(
                        Block::turboshaft_LastOperation_Graph_ref_const_70277(
                            prev_block,
                            Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                        ),
                    ) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CloneAndInlineBlock_Block_ptr_cfcb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, destination_origin);
                return V::<None_>::new();
            } else {
                let goto_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    GotoOp,
                    { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                >(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_3998b(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_CloneAndInlineBlock_Block_ptr_cfcb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a, destination_origin);
                        return V::<None_>::new();
                    }
                }
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_10fc9(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, destination, is_backedge))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_3d23f(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_99bd8::__Cr_op_arrow_020a9(&raw mut condition_value)).IsNonZero()
                && !negated)
                || ((*__Cr_optional_KnownCondition_99bd8::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::<None_>::new_OpIndex(
                    UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceDeoptimize_78a5(
                        this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
                        frame_state,
                        parameters,
                    ),
                );
            } else {
                // The condition is false, so we never deoptimize.
                return V::<None_>::Invalid();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceDeoptimizeIf_V_Word32_200c(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_e5491(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_0a00>(this))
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
            ))
            .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<WordWithBits<32>>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Word32Constant_i32_2fe6e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this))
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
                    if (*__Cr_optional_KnownCondition_99bd8::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_10357(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_922c3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            }
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReduceTrapIf_V_Word32_dff3(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    /// ReplayMissingPredecessors adds to {known_conditions_} and {dominator_path_}
    /// the conditions/blocks that related to the dominators of {block} that are
    /// not already present. This can happen when control-flow changes during the
    /// CopyingPhase, which results in a block being visited not right after
    /// its dominator. For instance, when optimizing a double-diamond like:
    ///
    ///                  B0
    ///                 /  \
    ///                /    \
    ///               B1    B2
    ///                \    /
    ///                 \  /
    ///                  B3
    ///                 /  \
    ///                /    \
    ///               B4    B5
    ///                \    /
    ///                 \  /
    ///                  B6
    ///                 /  \
    ///                /    \
    ///               B7    B8
    ///                \    /
    ///                 \  /
    ///                  B9
    ///
    /// In this example, where B0, B3 and B6 branch on the same condition, the
    /// blocks are actually visited in the following order: B0 - B1 - B3/1 - B2 -
    /// B3/2 - B4 - B5 - ... (note how B3 is duplicated and visited twice because
    /// from B1/B2 its branch condition is already known; I've noted the duplicated
    /// blocks as B3/1 and B3/2). In the new graph, the dominator of B4 is B3/1 and
    /// the dominator of B5 is B3/2. Except that upon visiting B4, the last visited
    /// block is not B3/1 but rather B3/2, so, we have to reset {known_conditions_}
    /// to B0, and thus miss that we actually know branch condition of B0/B3/B6 and
    /// we thus won't optimize the 3rd diamond.
    ///
    /// To overcome this issue, ReplayMissingPredecessors will add the information
    /// of the missing predecessors of the current block to {known_conditions_}. In
    /// the example above, this means that when visiting B4,
    /// ReplayMissingPredecessors will add the information of B3/1 to
    /// {known_conditions_}.
    #[inline]
    pub unsafe fn turboshaft_ReplayMissingPredecessors_Block_ptr_88744(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::local!(missing_blocks, base_SmallVector_fb147<*mut Block, 32>);
        <base_SmallVector_fb147<*mut Block, 32>>::ctor::<{ base_kInlineSize_ac348 }>(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector::<*mut Block>::back(&raw mut (*this).dominator_path_) {
            <base_SmallVector_fb147<*mut Block, 32>>::base_push_back_T_935c9(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = base_Reversed_T_104_473a1::<*mut Block, 32>(missing_blocks);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut Block>(begin_1, end_1) {
            'next: {
                let block = *begin_1.__Cr_op_deref_const_71233();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                    ) as *const Operation;
                    let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                        BranchOp,
                        { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
                    >(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: BranchEliminationReducer_KnownCondition<
                            EmitProjectionReducer<ValueNumberingReducer_dc90>,
                        > = if Block::index((*branch).if_true).valid() {
                            if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_dc90>,
                                >::NonZero()
                            } else {
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_dc90>,
                                >::Zero()
                            }
                        } else if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                            BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::Zero()
                        } else {
                            BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::NonZero()
                        };
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                            SwitchOp,
                            { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                        >(op);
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
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_KnownCondition::<
                                            EmitProjectionReducer<ValueNumberingReducer_dc90>,
                                        >::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator::<*mut *mut Block>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
    }

    /// Checks that {idx} only depends on only on Constants or on Phi whose input
    /// from the current block is a Constant, and on a least one Phi (whose input
    /// from the current block is a Constant). If it is the case and {idx} is used
    /// in a Branch, then the Branch's block could be cloned in the current block,
    /// and {idx} could then be constant-folded away such that the Branch becomes a
    /// Goto.
    #[inline]
    pub unsafe fn turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_28737(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op = Graph::Get_const(
            Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            idx,
        );
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op);
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_0a00::current_block(Self::Asm::<
                    Assembler_GraphVisitor_0a00,
                >(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_28737(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op) {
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
            if !Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_28737(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth + 1,
            ) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_3998b(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            block,
        ));
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
                return false;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        true
    }
}

impl<T: Copy, U: Copy>
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_03c77(this: *mut Self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        );
    }
}

impl BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_eec5>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_c15d8(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_eec5>::turboshaft_ctor_61784(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_eec5>,
        );
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_9ab6,
            >(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_9ab6::input_graph(
                Self::Asm::<Assembler_GraphVisitor_9ab6>(this),
            ))
            .wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_55d2d(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_eec5::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_eec5, new_block);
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
        Self::turboshaft_ReplayMissingPredecessors_Block_ptr_e3e7f(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions_}.
            let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            ) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_KnownCondition<
                    EmitProjectionReducer<ValueNumberingReducer_eec5>,
                > = if (*branch).if_true == new_block {
                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::NonZero()
                } else {
                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    SwitchOp,
                    { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                >(op);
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
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_eec5>,
                                >::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                    // We are in the default case, which means that we are not learning
                    // anything about `switch_op->input()`.
                }
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_ccb70(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: base_Vector_02473<SwitchOp_Case>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut cond_value) {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Goto_Block_ptr_ae0d4(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
                        return V::<None_>::Invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Goto_Block_ptr_ae0d4(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
                    default_case,
                );
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceSwitch_V_Word32_83ce(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_dff88(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor::<MachineOptimizationReducer_4207>::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor::<MachineOptimizationReducer_4207>::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                    );
                    let first_op_false = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                    );
                    let true_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_true);
                    let false_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(
                            merge_block,
                            Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Goto_Block_ptr_ae0d4(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
                                GraphVisitor::<MachineOptimizationReducer_4207>::MapToNewGraph(
                                    &raw const (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                                    merge_block,
                                ),
                            );
                            return V::<None_>::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Goto_Block_ptr_ae0d4(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
                    if (*__Cr_optional_KnownCondition_05f84::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceBranch_V_Word32_aede(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_a5b0e(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                if (*__Cr_optional_KnownCondition_05f84::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceSelect_V_Word32_V_Any_9470(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_874bf(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor::<MachineOptimizationReducer_4207>::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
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
            let last_op = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            );
            if Block::OpCountUpperBound(destination_origin) > BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer::<MachineOptimizationReducer_4207>::turboshaft_CanCreateNVariables_usize_f8463(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_9ab6::data(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                    destination_origin,
                );
                let mut begin_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
                let end_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                    if Operation::turboshaft_Is_const_1005_d8ecd::<
                        { OperationT::<DeoptimizeIfOp>::turboshaft_opcode_2ee64 },
                    >(op)
                    {
                        break 'no_change;
                    }
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
                }
            }
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_MapToNewGraph_1_Word32_V_Word32_i32_263_6c6ff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35, BranchOp::condition(branch), -1);
                if condition.base.valid() {
                    if !turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                        &raw mut (*this).known_conditions_,
                        condition,
                    ) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_CloneBlockAndGoto_Block_ptr_1fd8f(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                        destination_origin,
                    );
                    return V::<None_>::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                            Graph::Get_const(
                                Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(
                                    this,
                                )),
                                BranchOp::condition(branch).base,
                            ),
                        ) {
                            GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_CloneBlockAndGoto_Block_ptr_1fd8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35, destination_origin);
                            return V::<None_>::new();
                        } else if Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_4e2d3(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_CloneBlockAndGoto_Block_ptr_1fd8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35, destination_origin);
                            return V::<None_>::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>(
                last_op,
            ) {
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
                if Block::PredecessorCount(Assembler_GraphVisitor_9ab6::current_block(Self::Asm::<
                    Assembler_GraphVisitor_9ab6,
                >(this)))
                    == 1
                    && Block::begin(Assembler_GraphVisitor_9ab6::current_block(
                        Self::Asm::<Assembler_GraphVisitor_9ab6>(this),
                    ))
                    .op_eq(Graph::next_operation_index(
                        Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                    ))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_9ab6::current_block(Self::Asm::<
                        Assembler_GraphVisitor_9ab6,
                    >(
                        this
                    ))) as *const Block;
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>(
                        Block::turboshaft_LastOperation_Graph_ref_const_70277(
                            prev_block,
                            Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                        ),
                    ) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_CloneAndInlineBlock_Block_ptr_403ff(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                    destination_origin,
                );
                return V::<None_>::new();
            } else {
                let goto_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    GotoOp,
                    { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                >(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_fe8ad(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<MachineOptimizationReducer_4207>::turboshaft_CloneAndInlineBlock_Block_ptr_403ff(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35,
                            destination_origin,
                        );
                        return V::<None_>::new();
                    }
                }
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_2695e(this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>, destination, is_backedge))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_b7f09(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_05f84::__Cr_op_arrow_020a9(&raw mut condition_value)).IsNonZero()
                && !negated)
                || ((*__Cr_optional_KnownCondition_05f84::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::<None_>::new_OpIndex(
                    UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceDeoptimize_c732(
                        this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
                        frame_state,
                        parameters,
                    ),
                );
            } else {
                // The condition is false, so we never deoptimize.
                return V::<None_>::Invalid();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceDeoptimizeIf_V_Word32_ab58(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_cd1d7(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
            ))
            .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<WordWithBits<32>>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Word32Constant_i32_5d251(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this))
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
                    if (*__Cr_optional_KnownCondition_05f84::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_94c70(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_96732(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            }
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReduceTrapIf_V_Word32_90dd(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReplayMissingPredecessors_Block_ptr_e3e7f(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::local!(missing_blocks, base_SmallVector_fb147<*mut Block, 32>);
        <base_SmallVector_fb147<*mut Block, 32>>::ctor::<{ base_kInlineSize_ac348 }>(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector::<*mut Block>::back(&raw mut (*this).dominator_path_) {
            <base_SmallVector_fb147<*mut Block, 32>>::base_push_back_T_935c9(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = base_Reversed_T_104_473a1::<*mut Block, 32>(missing_blocks);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut Block>(begin_1, end_1) {
            'next: {
                let block = *begin_1.__Cr_op_deref_const_71233();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                    ) as *const Operation;
                    let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                        BranchOp,
                        { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
                    >(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: BranchEliminationReducer_KnownCondition<
                            EmitProjectionReducer<ValueNumberingReducer_eec5>,
                        > = if Block::index((*branch).if_true).valid() {
                            if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_eec5>,
                                >::NonZero()
                            } else {
                                BranchEliminationReducer_KnownCondition::<
                                    EmitProjectionReducer<ValueNumberingReducer_eec5>,
                                >::Zero()
                            }
                        } else if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                            BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::Zero()
                        } else {
                            BranchEliminationReducer_KnownCondition::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::NonZero()
                        };
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                            SwitchOp,
                            { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                        >(op);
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
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_KnownCondition::<
                                            EmitProjectionReducer<ValueNumberingReducer_eec5>,
                                        >::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator::<*mut *mut Block>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_4e2d3(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op = Graph::Get_const(
            Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            idx,
        );
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op);
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_9ab6::current_block(Self::Asm::<
                    Assembler_GraphVisitor_9ab6,
                >(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_4e2d3(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op) {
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
            if !Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_4e2d3(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth + 1,
            ) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_fe8ad(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            block,
        ));
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
                return false;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        true
    }
}

impl BranchEliminationReducer<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_02309(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_5058f::<WasmCodeCoverageReducer_4963>::turboshaft_ctor_3f40e(
            this as *mut turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
        );
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_0103,
            >(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_0103::input_graph(
                Self::Asm::<Assembler_GraphVisitor_0103>(this),
            ))
            .wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_86c7f(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_5058f::<WasmCodeCoverageReducer_4963>::turboshaft_dtor_4a2f8(
            this as *mut turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_a77a0(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_60ea::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_60ea, new_block);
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
        Self::turboshaft_ReplayMissingPredecessors_Block_ptr_1495a(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions_}.
            let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            ) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_KnownCondition<
                    turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                > = if (*branch).if_true == new_block {
                    BranchEliminationReducer_KnownCondition::<
                        turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                    >::NonZero()
                } else {
                    BranchEliminationReducer_KnownCondition::<
                        turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                    >::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                    condition_value,
                );
            } else {
                let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    SwitchOp,
                    { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                >(op);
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
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_KnownCondition::<
                                    turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                                >::Exact((*cas).value),
                            );
                            return;
                        }
                    }
                    // We are in the default case, which means that we are not learning
                    // anything about `switch_op->input()`.
                }
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_28184(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: base_Vector_02473<SwitchOp_Case>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value = Self::GetExact(this, input.base);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut cond_value) {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
                        return V::<None_>::Invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceSwitch_V_Word32_1f29(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_e367c(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor_98b2::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_98b2::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                    );
                    let first_op_false = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                    );
                    let true_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_true);
                    let false_goto = Operation::turboshaft_TryCast_const_1024_c504d::<
                        GotoOp,
                        { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                    >(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::HasPhis(
                            merge_block,
                            Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
                                    &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                                    merge_block,
                                ),
                            );
                            return V::<None_>::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
                    if (*__Cr_optional_KnownCondition_66e1f::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceBranch_V_Word32_f0f0(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_e2d3a(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                if (*__Cr_optional_KnownCondition_66e1f::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceSelect_V_Word32_V_Any_48bc(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_b7769(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_98b2::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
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
            let last_op = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                destination_origin,
                Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            );
            if Block::OpCountUpperBound(destination_origin) > BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_60fb::turboshaft_CanCreateNVariables_usize_d0302(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                    destination_origin,
                );
                let mut begin_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
                let end_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                    if Operation::turboshaft_Is_const_1005_d8ecd::<
                        { OperationT::<DeoptimizeIfOp>::turboshaft_opcode_2ee64 },
                    >(op)
                    {
                        break 'no_change;
                    }
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
                }
            }
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor_98b2::turboshaft_MapToNewGraph_1_Word32_V_Word32_i32_263_2b133(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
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
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor_98b2::turboshaft_CloneBlockAndGoto_Block_ptr_69a7d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                        destination_origin,
                    );
                    return V::<None_>::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::Contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                            Graph::Get_const(
                                Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(
                                    this,
                                )),
                                BranchOp::condition(branch).base,
                            ),
                        ) {
                            GraphVisitor_98b2::turboshaft_CloneBlockAndGoto_Block_ptr_69a7d(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                                destination_origin,
                            );
                            return V::<None_>::new();
                        } else if Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_2b8fd(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor_98b2::turboshaft_CloneBlockAndGoto_Block_ptr_69a7d(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                                destination_origin,
                            );
                            return V::<None_>::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>(
                last_op,
            ) {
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
                if Block::PredecessorCount(Assembler_GraphVisitor_0103::current_block(Self::Asm::<
                    Assembler_GraphVisitor_0103,
                >(this)))
                    == 1
                    && Block::begin(Assembler_GraphVisitor_0103::current_block(
                        Self::Asm::<Assembler_GraphVisitor_0103>(this),
                    ))
                    .op_eq(Graph::next_operation_index(
                        Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                    ))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_0103::current_block(Self::Asm::<
                        Assembler_GraphVisitor_0103,
                    >(
                        this
                    ))) as *const Block;
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>(
                        Block::turboshaft_LastOperation_Graph_ref_const_70277(
                            prev_block,
                            Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                        ),
                    ) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_98b2::turboshaft_CloneAndInlineBlock_Block_ptr_94a99(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                    destination_origin,
                );
                return V::<None_>::new();
            } else {
                let goto_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    GotoOp,
                    { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                >(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_e3720(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor_98b2::turboshaft_CloneAndInlineBlock_Block_ptr_94a99(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2,
                            destination_origin,
                        );
                        return V::<None_>::new();
                    }
                }
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_9f049(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, destination, is_backedge))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_7127e(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<
                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                        >::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<
                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                        >::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_66e1f::__Cr_op_arrow_020a9(&raw mut condition_value)).IsNonZero()
                && !negated)
                || ((*__Cr_optional_KnownCondition_66e1f::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::<None_>::new_OpIndex(
                    UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceDeoptimize_ed66(
                        this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
                        frame_state,
                        parameters,
                    ),
                );
            } else {
                // The condition is false, so we never deoptimize.
                return V::<None_>::Invalid();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceDeoptimizeIf_V_Word32_e739(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_93a81(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<
                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                        >::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<
                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                        >::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
            .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<WordWithBits<32>>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word32Constant_i32_473c7(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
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
                    if (*__Cr_optional_KnownCondition_66e1f::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_cab02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_9f399(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            }
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReduceTrapIf_V_Word32_f390(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReplayMissingPredecessors_Block_ptr_1495a(this: *mut Self, new_block: *mut Block) {
        // Collect blocks that need to be replayed.
        rt::local!(missing_blocks, base_SmallVector_fb147<*mut Block, 32>);
        <base_SmallVector_fb147<*mut Block, 32>>::ctor::<{ base_kInlineSize_ac348 }>(missing_blocks);
        let _missing_blocks = rt::guard(missing_blocks);
        let mut dom = RandomAccessStackDominatorNode_Block::GetDominator(
            new_block as *const RandomAccessStackDominatorNode_Block,
        );
        while !dom.is_null() && dom != *ZoneVector::<*mut Block>::back(&raw mut (*this).dominator_path_) {
            <base_SmallVector_fb147<*mut Block, 32>>::base_push_back_T_935c9(missing_blocks, dom);
            dom =
                RandomAccessStackDominatorNode_Block::GetDominator(dom as *const RandomAccessStackDominatorNode_Block);
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range_1 = base_Reversed_T_104_473a1::<*mut Block, 32>(missing_blocks);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut Block>(begin_1, end_1) {
            'next: {
                let block = *begin_1.__Cr_op_deref_const_71233();
                Self::StartLayer(this, block);
                if Block::IsBranchTarget(block) {
                    let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                        Block::LastPredecessor(block),
                        Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                    ) as *const Operation;
                    let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                        BranchOp,
                        { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
                    >(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: BranchEliminationReducer_KnownCondition<
                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                        > = if Block::index((*branch).if_true).valid() {
                            if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_KnownCondition::<
                                    turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                                >::NonZero()
                            } else {
                                BranchEliminationReducer_KnownCondition::<
                                    turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                                >::Zero()
                            }
                        } else if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                            BranchEliminationReducer_KnownCondition::<
                                turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                            >::Zero()
                        } else {
                            BranchEliminationReducer_KnownCondition::<
                                turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                            >::NonZero()
                        };
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                            condition_value,
                        );
                    } else {
                        let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                            SwitchOp,
                            { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                        >(op);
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
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_KnownCondition::<
                                            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
                                        >::Exact((*cas).value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            reverse_iterator::<*mut *mut Block>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_2b8fd(
        this: *mut Self,
        idx: OpIndex,
        cond_input_block: *const Block,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {kMaxDepth} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > BranchEliminationReducer_CanBeConstantFolded_kMaxDepth {
            return false;
        }
        let op = Graph::Get_const(
            Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            idx,
        );
        if !Block::Contains(cond_input_block, idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op);
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
            let curr_block_pred_idx = Block::GetPredecessorIndex(
                cond_input_block,
                Block::OriginForBlockEnd(Assembler_GraphVisitor_0103::current_block(Self::Asm::<
                    Assembler_GraphVisitor_0103,
                >(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_2b8fd(
                this,
                Operation::input(op, curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op) {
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
            if !Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_2b8fd(
                this,
                Operation::input(op, i as usize),
                cond_input_block,
                has_phi,
                depth + 1,
            ) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_e3720(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            block,
        ));
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
                return false;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        true
    }
}

impl<Next: Copy> BranchEliminationReducer<Next> {
    // # General overview
    //
    // BranchEliminationAssembler optimizes branches in a few ways:
    //
    //   1- When a branch is nested in another branch and uses the same condition,
    //     then we can get rid of this branch and keep only the correct target.
    //     For instance:
    //
    //         if (cond) {
    //              if (cond) print("B1");
    //              else print("B2");
    //         } else {
    //              if (cond) print("B3");
    //              else print("B4");
    //         }
    //
    //     Will be simplified to:
    //
    //         if (cond) {
    //              print("B1");
    //         } else {
    //              print("B4");
    //         }
    //
    //     Because the 1st nested "if (cond)" is always true, and the 2nd is
    //     always false.
    //
    //     Or, if you prefer a more graph-oriented visual representation:
    //
    //           condition                             condition
    //           |   |   |                                 |
    //       -----   |   ------                            |
    //       |       |        |                            |
    //       |       v        |                            v
    //       |     branch     |                         branch
    //       |     /     \    |                          /   \
    //       |    /       \   |                         /     \
    //       v   /         \  v         becomes        v       v
    //       branch      branch         ======>       B1       B4
    //        /  \        /  \
    //       /    \      /    \
    //      B1     B2   B3     B4
    //
    //
    //   2- When 2 consecutive branches (where the 2nd one is after the merging of
    //     the 1st one) have the same condition, we can pull up the 2nd branch to
    //     get rid of the merge of the 1st branch and the branch of the 2nd
    //     branch. For instance:
    //
    //         if (cond) {
    //             B1;
    //         } else {
    //             B2;
    //         }
    //         B3;
    //         if (cond) {
    //             B4;
    //         } else {
    //             B5;
    //         }
    //
    //     Will be simplified to:
    //
    //         if (cond) {
    //             B1;
    //             B3;
    //             B4;
    //         } else {
    //             B2;
    //             B3;
    //             B5;
    //         }
    //
    //     Or, if you prefer a more graph-oriented visual representation:
    //
    //           condition                           condition
    //           |     |                                 |
    //     -------     |                                 |
    //     |           v                                 v
    //     |        branch                            branch
    //     |         /  \                              /  \
    //     |        /    \                            /    \
    //     |       B1    B2                          B1    B2
    //     |        \    /                           |     |
    //     |         \  /         becomes            |     |
    //     |        merge1        ======>            B3    B3
    //     |          B3                             |     |
    //     -------> branch                           |     |
    //               /  \                            B4    B5
    //              /    \                            \    /
    //             B4    B5                            \  /
    //              \    /                             merge
    //               \  /
    //              merge2
    //
    //   2bis- In the 2nd optimization, if `cond` is a Phi of 2 values that come
    //   from B1 and B2, then the same optimization can be applied for a similar
    //   result. For instance:
    //
    //     if (cond) {                                if (cond) {
    //       x = 1                                        x = 1;
    //     } else {                becomes                B1
    //       x = 0                 ======>            } else {
    //     }                                              x = 0;
    //     if (x) B1 else B2                              B2;
    //                                                }
    //
    //   If `x` is more complex than a simple boolean, then the 2nd branch will
    //   remain, except that it will be on `x`'s value directly rather than on a
    //   Phi (so, it avoids creating a Phi, and it will probably be better for
    //   branch prediction).
    //
    //
    //   3- Optimizing {Return} nodes through merges. It checks that
    //    the return value is actually a {Phi} and the Return is dominated
    //    only by the Phi.
    //
    //    if (c) {                         if (c) {
    //       v = 42;            ====>         v = 42;
    //    } else {                            return v;
    //       v = 5;                        } else {
    //    }                                   v = 5;
    //    return v;                           return v;
    //                                     }
    //
    //    And here's the graph representation:
    //
    //    +----B1----+    <Some other           +----B1'----+     +----B2'----+
    //    | p1 = ... |      block(s):           | p1 = ...  |     | p2 = ...  |
    //    | <...>    |      B2,...>             | <...>     |     | <...>     |
    //    +----------+        /                 | return p1 |     | return p2 |
    //         \             /                  +-----------+     +-----------+
    //          \           /          =====>
    //           \         /
    //            \       |
    //        +--------B3-------+
    //        | p = Phi(p1,...) |
    //        | <...>           |
    //        | return p        |
    //        +-----------------+
    //
    //
    //    4- Eliminating merges: if the 2 merged branches are empty,
    //    and the merge block doesn't have a Phi (which is either the first
    //    operation or is only preceded by FrameState operations),
    //    we can remove the merge and instead Goto the block from the new graph.
    //
    //    5- Eliminating unneeded control flow edges: if a block has only one
    //    successor and the successor only has one predecessor, we can merge these
    //    blocks.
    //
    // # Technical overview of the implementation
    //
    // We iterate the graph in dominator order, and maintain a hash map of
    // conditions with a resolved value along the current path. For instance, if
    // we have:
    //     if (c) { B1 } else { B2 }
    // when iterating B1, we'll know that |c| is true, while when iterating
    // over B2, we'll know that |c| is false.
    // When reaching a Branch, we'll insert the condition in the hash map, while
    // when reaching a Merge, we'll remove it.
    //
    // Then, the 1st optimization (nested branches with the same condition) is
    // trivial: we just look in the hashmap if the condition is known, and only
    // generate the right branch target without generating the branch itself.
    //
    // For the 2nd optimization, when generating a Goto, we check if the
    // destination block ends with a branch whose condition is already known. If
    // that's the case, then we copy the destination block, and the 1st
    // optimization will replace its final Branch by a Goto when reaching it.

    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    /// Resets {known_conditions_} and {dominator_path_} up to the 1st dominator of
    /// {block} that they contain.
    #[inline]
    pub unsafe fn ResetToBlock(this: *mut Self, block: *mut Block) {
        let mut target =
            RandomAccessStackDominatorNode_Block::GetDominator(block as *const RandomAccessStackDominatorNode_Block);
        while !ZoneVector::<*mut Block>::empty(&raw const (*this).dominator_path_)
            && !target.is_null()
            && *ZoneVector::<*mut Block>::back(&raw mut (*this).dominator_path_) != target
        {
            if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector::<*mut Block>::back(
                &raw mut (*this).dominator_path_,
            ) as *const RandomAccessStackDominatorNode_Block)
                > RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                Self::ClearCurrentEntries(this);
            } else if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector::<*mut Block>::back(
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

    /// Removes the latest entry in {known_conditions_} and {dominator_path_}.
    #[inline]
    pub unsafe fn ClearCurrentEntries(this: *mut Self) {
        LayeredHashMap::<BranchEliminationReducer_KnownCondition<Next>>::DropLastLayer(
            &raw mut (*this).known_conditions_,
        );
        ZoneVector::<*mut Block>::internal_pop_back_25ff7(&raw mut (*this).dominator_path_);
    }

    #[inline]
    pub unsafe fn StartLayer(this: *mut Self, block: *mut Block) {
        LayeredHashMap::<BranchEliminationReducer_KnownCondition<Next>>::StartLayer(&raw mut (*this).known_conditions_);
        ZoneVector::<*mut Block>::internal_push_back_T_8c5cf(&raw mut (*this).dominator_path_, &raw const block);
    }

    #[inline]
    pub unsafe fn GetExact(this: *mut Self, index: OpIndex) -> __Cr_optional_15d95<i32> {
        let mut cond_value = LayeredHashMap::<BranchEliminationReducer_KnownCondition<Next>>::Get(
            &raw mut (*this).known_conditions_,
            V::<WordWithBits<32>>::new_OpIndex(index),
        );
        if cond_value.base.base.base.base.base.__Cr_has_value_const_bef97()
            && (*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<Next>>::__Cr_op_arrow_020a9(
                &raw mut cond_value,
            ))
            .IsExact()
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                (*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<Next>>::__Cr_op_arrow_020a9(
                    &raw mut cond_value,
                ))
                .value(),
            );
        }
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }
}

/// Maximum size up to which we allow cloning a block. Cloning too large
/// blocks will lead to increasing the size of the graph too much, which will
/// lead to slower compile time, and larger generated code.
/// TODO(dmercadier): we might want to exclude Phis from this, since they are
/// typically removed when we clone a block. However, computing the number of
/// operations in a block excluding Phis is more costly (because we'd have to
/// iterate all of the operations one by one).
/// TODO(dmercadier): this "13" was selected fairly arbitrarily (= it sounded
/// reasonable). It could be useful to run a few benchmarks to see if we can
/// find a more optimal number.
pub const BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning: i32 = 13;

/// We limit the depth of the search to {kMaxDepth} in order to avoid
/// potentially visiting a lot of nodes.
pub const BranchEliminationReducer_CanBeConstantFolded_kMaxDepth: i32 = 4;

pub type BranchEliminationReducer_KnownConditionType = u8;
pub mod branch_elimination_reducer_known_condition_type {
    pub const kInvalid: u8 = 0;
    pub const kAnyNonZero: u8 = 1;
    pub const kExact: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationReducer_KnownCondition<Next> {
    pub type_: BranchEliminationReducer_KnownConditionType,
    /// Only set if {type} is kExact.
    pub value_: i32,
    pub _of: std::marker::PhantomData<Next>,
}

impl<Next: Copy> BranchEliminationReducer_KnownCondition<Next> {
    /// TODO(dmercadier): remove this constructor once we've moved to using a
    /// SnapshotTable instead of a LayeredHashMap.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: branch_elimination_reducer_known_condition_type::kInvalid,
            value_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn NonZero() -> Self {
        Self::new_KnownConditionType(branch_elimination_reducer_known_condition_type::kAnyNonZero)
    }

    #[inline]
    pub unsafe fn Zero() -> Self { Self::Exact(0) }

    #[inline]
    pub unsafe fn Exact(value: i32) -> Self {
        Self::new_KnownConditionType_i32(branch_elimination_reducer_known_condition_type::kExact, value)
    }

    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.type_ == branch_elimination_reducer_known_condition_type::kExact }

    #[inline]
    pub unsafe fn IsZero(self) -> bool {
        match self.type_ {
            branch_elimination_reducer_known_condition_type::kExact => return self.value() == 0,
            branch_elimination_reducer_known_condition_type::kAnyNonZero => return false,
            branch_elimination_reducer_known_condition_type::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IsNonZero(self) -> bool { !self.IsZero() }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }

    #[inline]
    pub unsafe fn new_KnownConditionType_i32(type_: BranchEliminationReducer_KnownConditionType, value: i32) -> Self {
        Self { type_, value_: value, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_KnownConditionType(type_: BranchEliminationReducer_KnownConditionType) -> Self {
        Self { type_, value_: 0, _of: std::marker::PhantomData }
    }
}
