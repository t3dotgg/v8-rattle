// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_KnownCondition_332b2};
use crate::src::base::iterator::{base_Reversed_T_104_473a1, iterator_range};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ac348};
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_2ea3, EmitProjectionReducer_a72d, GraphEmitter_2364, GraphEmitter_ba5e,
    ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, BranchEliminationReducer_CanBeConstantFolded_kMaxDepth,
    BranchEliminationReducer_KnownCondition, BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_e067};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator, RandomAccessStackDominatorNode_Block};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, EagerFrameState, None_, OpIndex, OptionalV, V, V_AnyOrNone, WordWithBits,
};
use crate::src::compiler::turboshaft::layered_hash_map::{
    LayeredHashMap, turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, DeoptimizeIfOp, GotoOp, OpEffects, Operation, OperationT, PhiOp, ReturnOp, SelectOp_Implementation,
    SwitchOp, SwitchOp_Case, opcode_,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_45ad, UniformReducerAdapter_cbd2};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducer_2c3b};
use crate::src::copies::base::iterator::IterateWithoutLast_9368;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
};

impl BranchEliminationReducer<EmitProjectionReducer_a72d> {
    #[inline]
    pub unsafe fn turboshaft_ctor_fd354(this: *mut Self) {
        EmitProjectionReducer_a72d::turboshaft_ctor_0490a(this as *mut EmitProjectionReducer_a72d);
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_d67f,
            >(this)));
        LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_d67f::input_graph(
                Self::Asm::<Assembler_GraphVisitor_d67f>(this),
            ))
            .wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_fa377(this: *mut Self) {
        EmitProjectionReducer_a72d::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_a72d);
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_ffa3d(this: *mut Self, new_block: *mut Block) {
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
        Self::turboshaft_ReplayMissingPredecessors_Block_ptr_3d13c(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions_}.
            let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
            ) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                if LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d> =
                    if (*branch).if_true == new_block {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Zero()
                    };
                LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(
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
                    if LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Contains(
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
                            LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(&raw mut (*this).known_conditions_, SwitchOp::input(switch_op), BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Exact((*cas).value));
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
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_cac4a(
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
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Goto_Block_ptr_c6a2d(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this))
                                .base_GraphVisitor_cea6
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Goto_Block_ptr_c6a2d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this))
                        .base_GraphVisitor_cea6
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
        V::<None_>::new_OpIndex(UniformReducerAdapter_45ad::ReduceSwitch_V_Word32_e7dd(
            this as *mut UniformReducerAdapter_45ad,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_4da03(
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
                GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6,
                    if_true,
                );
            if !if_true_origin.is_null() {
                let if_false_origin =
                    GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::OriginForBlockStart(
                        &raw const (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6,
                        if_false,
                    );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                    );
                    let first_op_false = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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
                            Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Goto_Block_ptr_c6a2d(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this))
                                    .base_GraphVisitor_cea6
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::MapToNewGraph(
                                    &raw const (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6,
                                    merge_block,
                                ),
                            );
                            return V::<None_>::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Get(
                    &raw mut (*this).known_conditions_,
                    cond,
                );
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Goto_Block_ptr_c6a2d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, if (*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() { if_false } else { if_true });
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_45ad::ReduceBranch_V_Word32_8f85(
            this as *mut UniformReducerAdapter_45ad,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_ac386(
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
                LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Get(
                    &raw mut (*this).known_conditions_,
                    cond,
                );
            if cond_value.__Cr_to_bool_const_b2e93() {
                if (*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_45ad::ReduceSelect_V_Word32_V_Any_a461(
            this as *mut UniformReducerAdapter_45ad,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_9f35e(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin =
                GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6,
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
                Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
            );
            if Block::OpCountUpperBound(destination_origin) > BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CanCreateNVariables_usize_01afb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base, Block::OpCountUpperBound(destination_origin) as usize) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_d67f::data(Self::Asm::<Assembler_GraphVisitor_d67f>(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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
                let condition = GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_MapToNewGraph_1_Word32_V_Word32_i32_263_e7d80(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, BranchOp::condition(branch), -1);
                if condition.base.valid() {
                    if !LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Contains(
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
                    GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CloneBlockAndGoto_Block_ptr_86bd6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, destination_origin);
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
                                Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(
                                    this,
                                )),
                                BranchOp::condition(branch).base,
                            ),
                        ) {
                            GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CloneBlockAndGoto_Block_ptr_86bd6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, destination_origin);
                            return V::<None_>::new();
                        } else if Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_7cf82(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CloneBlockAndGoto_Block_ptr_86bd6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, destination_origin);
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
                if Block::PredecessorCount(Assembler_GraphVisitor_d67f::current_block(Self::Asm::<
                    Assembler_GraphVisitor_d67f,
                >(this)))
                    == 1
                    && Block::begin(Assembler_GraphVisitor_d67f::current_block(
                        Self::Asm::<Assembler_GraphVisitor_d67f>(this),
                    ))
                    .op_eq(Graph::next_operation_index(
                        Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                    ))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_d67f::current_block(Self::Asm::<
                        Assembler_GraphVisitor_d67f,
                    >(
                        this
                    ))) as *const Block;
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>(
                        Block::turboshaft_LastOperation_Graph_ref_const_70277(
                            prev_block,
                            Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                        ),
                    ) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CloneAndInlineBlock_Block_ptr_93be4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, destination_origin);
                return V::<None_>::new();
            } else {
                let goto_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    GotoOp,
                    { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
                >(last_op);
                if !goto_op.is_null() {
                    if Block::IsMerge((*goto_op).destination)
                        && Block::PredecessorCount((*goto_op).destination) > 1
                        && Self::turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_e85e9(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_CloneAndInlineBlock_Block_ptr_93be4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6, destination_origin);
                        return V::<None_>::new();
                    }
                }
            }
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_45ad::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_6a5a5(
                this as *mut UniformReducerAdapter_45ad,
                destination,
                is_backedge,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_83818(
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
            let mut condition_value = LayeredHashMap::<
                BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>,
            >::Get(&raw mut (*this).known_conditions_, condition);
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::__Cr_op_arrow_020a9(&raw mut condition_value)).IsNonZero() && !negated) || ((*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() && negated) {
                // The condition is true, so we always deoptimize.
                return V::<None_>::new_OpIndex(UniformReducerAdapter_45ad::ReduceDeoptimize_7b6f(this as *mut UniformReducerAdapter_45ad, frame_state, parameters));
            } else {
                // The condition is false, so we never deoptimize.
                return V::<None_>::Invalid();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_45ad::ReduceDeoptimizeIf_V_Word32_3e99(
            this as *mut UniformReducerAdapter_45ad,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_5ea2a(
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
            let mut condition_value = LayeredHashMap::<
                BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>,
            >::Get(&raw mut (*this).known_conditions_, condition);
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_d67f>(this))
                    .base_GraphVisitor_cea6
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
            let static_condition = AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Word32Constant_i32_9dbc5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, if (*__Cr_optional_15d95::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() { 0 } else { 1 });
            if negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_a560d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_e18f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            }
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_45ad::ReduceTrapIf_V_Word32_905e(
            this as *mut UniformReducerAdapter_45ad,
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
    pub unsafe fn turboshaft_ReplayMissingPredecessors_Block_ptr_3d13c(this: *mut Self, new_block: *mut Block) {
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
                        Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                    ) as *const Operation;
                    let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                        BranchOp,
                        { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
                    >(op);
                    if !branch.is_null() {
                        if LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Contains(&raw mut (*this).known_conditions_, BranchOp::condition(branch)) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d> =
                            if Block::index((*branch).if_true).valid() {
                                if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::NonZero()
                                } else {
                                    BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Zero()
                                }
                            } else if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                                BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Zero()
                            } else {
                                BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::NonZero()
                            };
                        LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(&raw mut (*this).known_conditions_, BranchOp::condition(branch), condition_value);
                    } else {
                        let switch_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                            SwitchOp,
                            { OperationT::<SwitchOp>::turboshaft_opcode_5ec9c },
                        >(op);
                        if !switch_op.is_null() {
                            if LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::Contains(&raw mut (*this).known_conditions_, SwitchOp::input(switch_op)) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    LayeredHashMap::<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>::InsertNewKey(&raw mut (*this).known_conditions_, SwitchOp::input(switch_op), BranchEliminationReducer_KnownCondition::<EmitProjectionReducer_a72d>::Exact((*cas).value));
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
    pub unsafe fn turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_7cf82(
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
            Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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
                Block::OriginForBlockEnd(Assembler_GraphVisitor_d67f::current_block(Self::Asm::<
                    Assembler_GraphVisitor_d67f,
                >(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_7cf82(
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
            if !Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_7cf82(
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
    pub unsafe fn turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_e85e9(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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

impl BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_1efdb(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ctor_ef929(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
        );
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_edd0,
            >(this)));
        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::ctor(
            &raw mut (*this).known_conditions_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
            Graph::DominatorTreeDepth(Assembler_GraphVisitor_edd0::input_graph(
                Self::Asm::<Assembler_GraphVisitor_edd0>(this),
            ))
            .wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_9476e(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_dtor_407ff(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_d129a(this: *mut Self, new_block: *mut Block) {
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
        Self::turboshaft_ReplayMissingPredecessors_Block_ptr_0a8d9(this, new_block);
        Self::StartLayer(this, new_block);
        if Block::IsBranchTarget(new_block) {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions_}.
            let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(
                Block::LastPredecessor(new_block),
                Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
            ) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
                    &raw mut (*this).known_conditions_,
                    BranchOp::condition(branch),
                ) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                let condition_value: BranchEliminationReducer_KnownCondition<
                    MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                > = if (*branch).if_true == new_block {
                    BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::NonZero()
                } else {
                    BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::Zero()
                };
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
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
                    for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                        if (*cas).destination == new_block {
                            turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                                &raw mut (*this).known_conditions_,
                                SwitchOp::input(switch_op),
                                BranchEliminationReducer_KnownCondition::<
                                    MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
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
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_930dc(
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
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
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
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_add5a(this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>, input, cases, default_case, default_hint)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_d6e0d(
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
            let if_true_origin = GraphVisitor_e067::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor_e067::OriginForBlockStart(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::FirstOperation(
                        if_true_origin,
                        Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                    );
                    let first_op_false = Block::FirstOperation(
                        if_false_origin,
                        Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
                            Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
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
                                    &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
                                    merge_block,
                                ),
                            );
                            return V::<None_>::Invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    if (*__Cr_optional_KnownCondition_332b2::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::<None_>::Invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ReduceBranch_OpIndex_Block_ptr_Block_ptr_BranchHint_0497b(this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>, cond.base, if_true, if_false, hint)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_303e9(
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
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(&raw mut (*this).known_conditions_, cond);
            if cond_value.__Cr_to_bool_const_b2e93() {
                if (*__Cr_optional_KnownCondition_332b2::__Cr_op_arrow_020a9(&raw mut cond_value)).IsZero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_83551(this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>, cond, vtrue, vfalse, rep, hint, implem)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_4a7c3(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor_e067::OriginForBlockStart(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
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
                Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
            );
            if Block::OpCountUpperBound(destination_origin) > BranchEliminationReducer_ReduceGoto_kMaxOpCountForCloning
            {
                break 'no_change;
            }
            if !VariableReducer_2c3b::turboshaft_CanCreateNVariables_usize_0b60d(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base,
                Block::OpCountUpperBound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(Assembler_GraphVisitor_edd0::data(Self::Asm::<Assembler_GraphVisitor_edd0>(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (kTooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range_1 = Graph::operations_const(
                    Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
                let condition = GraphVisitor_e067::turboshaft_MapToNewGraph_1_Word32_V_Word32_i32_263_38c39(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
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
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor_e067::turboshaft_CloneBlockAndGoto_Block_ptr_1861b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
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
                                Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(
                                    this,
                                )),
                                BranchOp::condition(branch).base,
                            ),
                        ) {
                            GraphVisitor_e067::turboshaft_CloneBlockAndGoto_Block_ptr_1861b(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
                                destination_origin,
                            );
                            return V::<None_>::new();
                        } else if Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_71df9(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor_e067::turboshaft_CloneBlockAndGoto_Block_ptr_1861b(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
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
                if Block::PredecessorCount(Assembler_GraphVisitor_edd0::current_block(Self::Asm::<
                    Assembler_GraphVisitor_edd0,
                >(this)))
                    == 1
                    && Block::begin(Assembler_GraphVisitor_edd0::current_block(
                        Self::Asm::<Assembler_GraphVisitor_edd0>(this),
                    ))
                    .op_eq(Graph::next_operation_index(
                        Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                    ))
                {
                    let prev_block = Block::LastPredecessor(Assembler_GraphVisitor_edd0::current_block(Self::Asm::<
                        Assembler_GraphVisitor_edd0,
                    >(
                        this
                    ))) as *const Block;
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>(
                        Block::turboshaft_LastOperation_Graph_ref_const_70277(
                            prev_block,
                            Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                        ),
                    ) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor_e067::turboshaft_CloneAndInlineBlock_Block_ptr_4a641(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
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
                        && Self::turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_dfc5a(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor_e067::turboshaft_CloneAndInlineBlock_Block_ptr_4a641(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067,
                            destination_origin,
                        );
                        return V::<None_>::new();
                    }
                }
            }
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_cbd2::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_823b8(
                this as *mut UniformReducerAdapter_cbd2,
                destination,
                is_backedge,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_d58d7(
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::Zero()
                    },
                );
                break 'no_change;
            }
            if ((*__Cr_optional_KnownCondition_332b2::__Cr_op_arrow_020a9(&raw mut condition_value)).IsNonZero()
                && !negated)
                || ((*__Cr_optional_KnownCondition_332b2::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimize_fee4(
                    this as *mut UniformReducerAdapter_cbd2,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::<None_>::Invalid();
            }
        }
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_a29fd(this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>, condition, frame_state, negated, parameters)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_f1ca2(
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
            let mut condition_value = turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Get(
                &raw mut (*this).known_conditions_,
                condition,
            );
            if !condition_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                    &raw mut (*this).known_conditions_,
                    condition,
                    if negated {
                        BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::NonZero()
                    } else {
                        BranchEliminationReducer_KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::Zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    if (*__Cr_optional_KnownCondition_332b2::__Cr_op_arrow_020a9(&raw mut condition_value)).IsZero() {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_da122(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_57a80(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(static_condition), frame_state, trap_id);
            }
            return V::<None_>::Invalid();
        }
        MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_ff936(this as *mut MachineOptimizationReducer<EmitProjectionReducer_2ea3>, condition, frame_state, negated, trap_id)
    }

    #[inline]
    pub unsafe fn turboshaft_ReplayMissingPredecessors_Block_ptr_0a8d9(this: *mut Self, new_block: *mut Block) {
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
                        Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                    ) as *const Operation;
                    let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                        BranchOp,
                        { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
                    >(op);
                    if !branch.is_null() {
                        if turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::Contains(
                            &raw mut (*this).known_conditions_,
                            BranchOp::condition(branch),
                        ) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        let condition_value: BranchEliminationReducer_KnownCondition<
                            MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                        > = if Block::index((*branch).if_true).valid() {
                            if Block::index((*branch).if_true).op_eq(Block::index(block)) {
                                BranchEliminationReducer_KnownCondition::<
                                    MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                                >::NonZero()
                            } else {
                                BranchEliminationReducer_KnownCondition::<
                                    MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                                >::Zero()
                            }
                        } else if Block::index((*branch).if_false).op_eq(Block::index(block)) {
                            BranchEliminationReducer_KnownCondition::<
                                MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                            >::Zero()
                        } else {
                            BranchEliminationReducer_KnownCondition::<
                                MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
                            >::NonZero()
                        };
                        turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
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
                            for cas in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                                if Block::index((*cas).destination).op_eq(Block::index(block)) {
                                    turboshaft_LayeredHashMap_V_Word32_KnownCondition_5c616::InsertNewKey(
                                        &raw mut (*this).known_conditions_,
                                        SwitchOp::input(switch_op),
                                        BranchEliminationReducer_KnownCondition::<
                                            MachineOptimizationReducer<EmitProjectionReducer_2ea3>,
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
    pub unsafe fn turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_71df9(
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
            Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
                Block::OriginForBlockEnd(Assembler_GraphVisitor_edd0::current_block(Self::Asm::<
                    Assembler_GraphVisitor_edd0,
                >(this))),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_71df9(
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
            if !Self::turboshaft_CanBeConstantFolded_OpIndex_Block_ptr_bool_i32_71df9(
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
    pub unsafe fn turboshaft_ContainsOnlyPhisAndGoto_Block_ptr_dfc5a(this: *mut Self, block: *const Block) -> bool {
        let range_1 = IterateWithoutLast_9368(&Graph::operations_const(
            Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
