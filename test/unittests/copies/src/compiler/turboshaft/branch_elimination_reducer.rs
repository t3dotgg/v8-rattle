// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::iterator::{ne, reverse_iterator};
use crate::src::base::iterator::{iterate_without_last, reversed};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::Vector;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, KnownCondition, MAX_DEPTH, MAX_OP_COUNT_FOR_CLONING,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, EagerFrameState, None_, OpIndex, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, DeoptimizeIfOp, GotoOp, OPERATION_T_OPCODE, OperationT, PhiOp, ReturnOp, SelectOpImplementation,
    SwitchOp, SwitchOpCase,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
};
use rt::{Place as _, Ptr, Text as _};

impl BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::construct(self);
        self.m().dominator_path =
            ZoneVector::<Ptr<Block>>::new(self.asm::<AssemblerBranchEliminationReducer>().phase_zone());
        self.known_conditions.construct(
            self.asm::<AssemblerBranchEliminationReducer>().phase_zone(),
            self.asm::<AssemblerBranchEliminationReducer>().input_graph().dominator_tree_depth().wrapping_mul(2),
        );
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        if should_skip_optimization_step() {
            // It's important to have a should_skip_optimization_step here, because
            // {known_conditions} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions}). If we stop doing ReduceBranch because of
            // should_skip_optimization_step, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions} based on where {new_block} is in the dominator
        // tree.
        self.reset_to_block(new_block);
        self.replay_missing_predecessors(new_block);
        self.start_layer(new_block);
        if new_block.is_branch_target() {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions}.
            // DCHECK_EQ(new_block->predecessor_count(), 1);
            let op = new_block
                .last_predecessor()
                .last_operation_mut(self.asm::<AssemblerBranchEliminationReducer>().output_graph());
            let branch = op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                if self.known_conditions.contains(branch.condition()) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                // DCHECK_EQ(new_block, any_of(branch->if_true, branch->if_false));
                let condition_value: KnownCondition<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                > = if branch.if_true == new_block {
                    KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::non_zero()
                } else {
                    KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::zero()
                };
                self.known_conditions.insert_new_key(branch.condition(), condition_value);
            } else {
                let switch_op = op.try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>();
                if !switch_op.is_null() {
                    if self.known_conditions.contains(switch_op.input()) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    for cas in rt::each(switch_op.cases.begin(), switch_op.cases.end()) {
                        if cas.destination == new_block {
                            self.known_conditions.insert_new_key(
                                switch_op.input(),
                                KnownCondition::<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >::exact(cas.value),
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
    pub unsafe fn reduce_switch(
        &self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond_value = self.get_exact(input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if cas.value == *cond_value.deref_mut() {
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                        )
                        .goto(cas.destination);
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                )
                .goto(default_case);
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_switch_word32_3(
                self,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_branch(
        &self,
        cond: V<Word32>,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                GraphVisitor<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >
            )
            .origin_for_block_start(if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .origin_for_block_start(if_false);
                if !if_false_origin.is_null() {
                    let first_op_true =
                        if_true_origin.first_operation(self.asm::<AssemblerBranchEliminationReducer>().input_graph());
                    let first_op_false =
                        if_false_origin.first_operation(self.asm::<AssemblerBranchEliminationReducer>().input_graph());
                    let true_goto = first_op_true.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                    let false_goto = first_op_false.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null() && !false_goto.is_null() && true_goto.destination == false_goto.destination
                    {
                        let merge_block = true_goto.destination;
                        if !merge_block.has_phis(self.asm::<AssemblerBranchEliminationReducer>().input_graph()) {
                            // Using `reduce_input_graph_goto()` here enables more optimizations.
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                            )
                            .goto(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducer>(),
                                    AssemblerData,
                                    GraphVisitor<
                                        BranchEliminationReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
                                            >,
                                        >,
                                    >
                                )
                                .map_to_new_graph(merge_block),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let cond_value = self.known_conditions.get(cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                )
                .goto(if cond_value.arrow_mut().is_zero() { if_false } else { if_true });
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_branch_2::<
                V<Word32>,
            >(self, cond, if_true, if_false, hint),
        )
    }

    #[inline]
    pub unsafe fn reduce_select(
        &self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond_value = self.known_conditions.get(cond);
            if cond_value.to_bool() {
                if cond_value.arrow_mut().is_zero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_select_3::<
                V<Word32>,
                V<Any>,
                0,
            >(self, cond, vtrue, vfalse, rep, hint, implem),
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                GraphVisitor<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >
            )
            .origin_for_block_start(destination);
            if destination_origin.is_null() || !destination_origin.is_merge() {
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
            let last_op =
                destination_origin.last_operation(self.asm::<AssemblerBranchEliminationReducer>().input_graph());
            if destination_origin.op_count_upper_bound() > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                VariableReducer<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >
            )
            .can_create_n_variables(destination_origin.op_count_upper_bound() as usize)
            {
                break 'no_change;
            }
            if self.asm::<AssemblerBranchEliminationReducer>().data().is_wasm() {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range =
                    self.asm::<AssemblerBranchEliminationReducer>().input_graph().operations(destination_origin);
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let op = begin.deref_const();
                    if op.is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>() {
                        break 'no_change;
                    }
                    begin.inc();
                }
            }
            let branch = last_op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                let condition = rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .map_to_new_graph_v::<true, _, AssemblerBranchEliminationReducer>(branch.condition(), -1);
                if condition.valid() {
                    if !self.known_conditions.contains(condition) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducer>(),
                        AssemblerData,
                        GraphVisitor<
                            BranchEliminationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                            >,
                        >
                    )
                    .clone_block_and_goto(destination_origin);
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if destination_origin.contains(branch.condition().base) {
                        if self
                            .asm::<AssemblerBranchEliminationReducer>()
                            .input_graph()
                            .get(branch.condition().base)
                            .is::<{ OperationT::<PhiOp>::OPCODE as u8 }>()
                        {
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducer>(),
                                AssemblerData,
                                GraphVisitor<
                                    BranchEliminationReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                    >,
                                >
                            )
                            .clone_block_and_goto(destination_origin);
                            return V::new();
                        } else if self.can_be_constant_folded(branch.condition().base, destination_origin, false, 0) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducer>(),
                                AssemblerData,
                                GraphVisitor<
                                    BranchEliminationReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                    >,
                                >
                            )
                            .clone_block_and_goto(destination_origin);
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if last_op.is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>() {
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
                if self.asm::<AssemblerBranchEliminationReducer>().current_block().predecessor_count() == 1
                    && self
                        .asm::<AssemblerBranchEliminationReducer>()
                        .current_block()
                        .begin()
                        .eq(self.asm::<AssemblerBranchEliminationReducer>().output_graph().next_operation_index())
                {
                    let prev_block = self.asm::<AssemblerBranchEliminationReducer>().current_block().last_predecessor();
                    if prev_block
                        .last_operation_mut(self.asm::<AssemblerBranchEliminationReducer>().output_graph())
                        .is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>()
                    {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >
                )
                .clone_and_inline_block(destination_origin);
                return V::new();
            } else {
                let goto_op = last_op.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                if !goto_op.is_null() {
                    if goto_op.destination.is_merge()
                        && goto_op.destination.predecessor_count() > 1
                        && self.contains_only_phis_and_goto(destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducer>(),
                            AssemblerData,
                            GraphVisitor<
                                BranchEliminationReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >,
                            >
                        )
                        .clone_and_inline_block(destination_origin);
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_goto_2(
                self,
                destination,
                is_backedge,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let condition_value = self.known_conditions.get(condition);
            if !condition_value.base.base.base.base.base.has_value() {
                self.known_conditions.insert_new_key(condition, if negated { KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::non_zero() } else { KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::zero() });
                break 'no_change;
            }
            if (condition_value.arrow_mut().is_non_zero() && !negated)
                || (condition_value.arrow_mut().is_zero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(self.reduce_deoptimize_2::<V<EagerFrameState>>(frame_state, parameters));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_deoptimize_if_2::<
                V<Word32>,
                V<EagerFrameState>,
            >(self, condition, frame_state, negated, parameters),
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let condition_value = self.known_conditions.get(condition);
            if !condition_value.base.base.base.base.base.has_value() {
                self.known_conditions.insert_new_key(condition, if negated { KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::non_zero() } else { KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::zero() });
                break 'no_change;
            }
            if rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
            )
            .matcher()
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_word32_word_with_bits(condition))
            {
                break 'no_change;
            }
            let static_condition = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
            )
            .word32_constant_i32(if condition_value.arrow_mut().is_zero() { 0 } else { 1 });
            if negated {
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                )
                .trap_if_eager_frame_state(ConstOrV::from_v(static_condition), frame_state, trap_id);
            }
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_trap_if_2::<
                V<Word32>,
                OptionalV<EagerFrameState>,
            >(self, condition, frame_state, negated, trap_id),
        )
    }

    /// replay_missing_predecessors adds to {known_conditions} and {dominator_path}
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
    /// block is not B3/1 but rather B3/2, so, we have to reset {known_conditions}
    /// to B0, and thus miss that we actually know branch condition of B0/B3/B6 and
    /// we thus won't optimize the 3rd diamond.
    ///
    /// To overcome this issue, replay_missing_predecessors will add the information
    /// of the missing predecessors of the current block to {known_conditions}. In
    /// the example above, this means that when visiting B4,
    /// replay_missing_predecessors will add the information of B3/1 to
    /// {known_conditions}.
    #[inline]
    pub unsafe fn replay_missing_predecessors(&self, new_block: Ptr<Block>) {
        // Collect blocks that need to be replayed.
        rt::object!(SmallVector<Ptr<Block>, 32>, missing_blocks = <SmallVector<Ptr<Block>, 32>>::construct());
        let mut dom = new_block.get_dominator();
        while !dom.is_null() && dom != *self.dominator_path.back_mut() {
            missing_blocks.push_back(dom);
            dom = dom.get_dominator();
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range = reversed::<_, reverse_iterator<Ptr<Ptr<Block>>>, SmallVector<Ptr<Block>, 32>>(missing_blocks);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            'next: {
                let block = *begin.deref();
                self.start_layer(block);
                if block.is_branch_target() {
                    let op = block
                        .last_predecessor()
                        .last_operation_mut(self.asm::<AssemblerBranchEliminationReducer>().output_graph());
                    let branch = op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
                    if !branch.is_null() {
                        if self.known_conditions.contains(branch.condition()) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        // DCHECK(branch->if_true->index() == block->index() || branch->if_false->index() == block->index());
                        let condition_value: KnownCondition<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        > = if branch.if_true.index().valid() {
                            if branch.if_true.index().eq(block.index()) {
                                KnownCondition::<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >::non_zero()
                            } else {
                                KnownCondition::<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >::zero()
                            }
                        } else if branch.if_false.index().eq(block.index()) {
                            KnownCondition::<
                                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                            >::zero()
                        } else {
                            KnownCondition::<
                                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                            >::non_zero()
                        };
                        self.known_conditions.insert_new_key(branch.condition(), condition_value);
                    } else {
                        let switch_op = op.try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>();
                        if !switch_op.is_null() {
                            if self.known_conditions.contains(switch_op.input()) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            for cas in rt::each(switch_op.cases.begin(), switch_op.cases.end()) {
                                if cas.destination.index().eq(block.index()) {
                                    self.known_conditions.insert_new_key(
                                        switch_op.input(),
                                        KnownCondition::<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
                                            >,
                                        >::exact(cas.value),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            begin.inc();
        }
    }

    /// Checks that {idx} only depends on only on Constants or on Phi whose input
    /// from the current block is a Constant, and on a least one Phi (whose input
    /// from the current block is a Constant). If it is the case and {idx} is used
    /// in a Branch, then the Branch's block could be cloned in the current block,
    /// and {idx} could then be constant-folded away such that the Branch becomes a
    /// Goto.
    #[inline]
    pub unsafe fn can_be_constant_folded(
        &self,
        idx: OpIndex,
        cond_input_block: Ptr<Block>,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {MAX_DEPTH} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > MAX_DEPTH {
            return false;
        }
        let op = self.asm::<AssemblerBranchEliminationReducer>().input_graph().get(idx);
        if !cond_input_block.contains(idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && op.is::<{ OPERATION_T_OPCODE as u8 }>();
        }
        if op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
            let curr_block_pred_idx = cond_input_block.get_predecessor_index(
                self.asm::<AssemblerBranchEliminationReducer>().current_block().origin_for_block_end(),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return self.can_be_constant_folded(
                op.input(curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if op.is::<{ OPERATION_T_OPCODE as u8 }>() {
            return true;
        } else if op.input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, load_root_register).
            return false;
        } else if !op.effects().can_be_constant_folded() {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..op.input_count as i32 {
            if !self.can_be_constant_folded(op.input(i as usize), cond_input_block, has_phi, depth + 1) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn contains_only_phis_and_goto(&self, block: Ptr<Block>) -> bool {
        let range = iterate_without_last(Ptr::to(
            &mut self.asm::<AssemblerBranchEliminationReducer>().input_graph().operations(block),
        ));
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            if !op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                return false;
            }
            begin.inc();
        }
        // DCHECK(block->last_operation(__ input_graph()).template Is<GotoOp>());
        true
    }
}

impl
    BranchEliminationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::construct(self);
        self.m().dominator_path = ZoneVector::<Ptr<Block>>::new(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.known_conditions.construct(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                .input_graph()
                .dominator_tree_depth()
                .wrapping_mul(2),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        if should_skip_optimization_step() {
            // It's important to have a should_skip_optimization_step here, because
            // {known_conditions} assumes that we perform all branch elimination
            // possible (which implies that we don't ever insert twice the same thing
            // in {known_conditions}). If we stop doing ReduceBranch because of
            // should_skip_optimization_step, then this assumption doesn't hold anymore,
            // and we should thus stop updating {known_conditions} to not trigger
            // some DCHECKs.
            return;
        }
        // Update {known_conditions} based on where {new_block} is in the dominator
        // tree.
        self.reset_to_block(new_block);
        self.replay_missing_predecessors(new_block);
        self.start_layer(new_block);
        if new_block.is_branch_target() {
            // The current block is a branch target, so we add the branch condition
            // along with its value in {known_conditions}.
            // DCHECK_EQ(new_block->predecessor_count(), 1);
            let op = new_block.last_predecessor().last_operation_mut(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph(),
            );
            let branch = op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                if self.known_conditions.contains(branch.condition()) {
                    // We won't learn anything new about the condition here.
                    return;
                }
                // DCHECK_EQ(new_block, any_of(branch->if_true, branch->if_false));
                let condition_value: KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                > = if branch.if_true == new_block {
                    KnownCondition::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >::non_zero()
                } else {
                    KnownCondition::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >::zero()
                };
                self.known_conditions.insert_new_key(branch.condition(), condition_value);
            } else {
                let switch_op = op.try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>();
                if !switch_op.is_null() {
                    if self.known_conditions.contains(switch_op.input()) {
                        // TODO(dmercadier): The LayeredHashMap doesn't support updating
                        // existing entries. If it did, then we could here only skip Exact and
                        // still update the entry in the AnyNonZero case. Switching to a
                        // SnapshotTable would fix this issue.
                        return;
                    }
                    for cas in rt::each(switch_op.cases.begin(), switch_op.cases.end()) {
                        if cas.destination == new_block {
                            self.known_conditions.insert_new_key(
                                switch_op.input(),
                                KnownCondition::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >::exact(cas.value),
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
    pub unsafe fn reduce_switch(
        &self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond_value = self.get_exact(input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if cas.value == *cond_value.deref_mut() {
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .goto(cas.destination);
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .goto(default_case);
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_switch_3(self, input, cases, default_case, default_hint)
    }

    #[inline]
    pub unsafe fn reduce_branch(
        &self,
        cond: V<Word32>,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                GraphVisitor<
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >
            )
            .origin_for_block_start(if_true);
            if !if_true_origin.is_null() {
                let if_false_origin = rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >
                )
                .origin_for_block_start(if_false);
                if !if_false_origin.is_null() {
                    let first_op_true = if_true_origin.first_operation(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph(),
                    );
                    let first_op_false = if_false_origin.first_operation(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph(),
                    );
                    let true_goto = first_op_true.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                    let false_goto = first_op_false.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null() && !false_goto.is_null() && true_goto.destination == false_goto.destination
                    {
                        let merge_block = true_goto.destination;
                        if !merge_block.has_phis(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph(),
                        ) {
                            // Using `reduce_input_graph_goto()` here enables more optimizations.
                            rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).goto(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, GraphVisitor<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>).map_to_new_graph(merge_block));
                            return V::invalid();
                        }
                    }
                }
            }
            let cond_value = self.known_conditions.get(cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .goto(if cond_value.arrow_mut().is_zero() { if_false } else { if_true });
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_branch_3(self, cond.base, if_true, if_false, hint)
    }

    #[inline]
    pub unsafe fn reduce_select(
        &self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond_value = self.known_conditions.get(cond);
            if cond_value.to_bool() {
                if cond_value.arrow_mut().is_zero() {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_select_3(self, cond, vtrue, vfalse, rep, hint, implem)
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                GraphVisitor<
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >
            )
            .origin_for_block_start(destination);
            if destination_origin.is_null() || !destination_origin.is_merge() {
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
            let last_op = destination_origin.last_operation(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph(),
            );
            if destination_origin.op_count_upper_bound() > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                VariableReducer<
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >
            )
            .can_create_n_variables(destination_origin.op_count_upper_bound() as usize)
            {
                break 'no_change;
            }
            if self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().data().is_wasm() {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = self
                    .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                    .input_graph()
                    .operations(destination_origin);
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let op = begin.deref_const();
                    if op.is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>() {
                        break 'no_change;
                    }
                    begin.inc();
                }
            }
            let branch = last_op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if !branch.is_null() {
                let condition = rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >
                )
                .map_to_new_graph_v::<true, _, AssemblerBranchEliminationReducerMachineOptimizationReducer>(
                    branch.condition(),
                    -1,
                );
                if condition.valid() {
                    if !self.known_conditions.contains(condition) {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        GraphVisitor<
                            BranchEliminationReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >
                    )
                    .clone_block_and_goto(destination_origin);
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if destination_origin.contains(branch.condition().base) {
                        if self
                            .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                            .input_graph()
                            .get(branch.condition().base)
                            .is::<{ OperationT::<PhiOp>::OPCODE as u8 }>()
                        {
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                GraphVisitor<
                                    BranchEliminationReducer<
                                        MachineOptimizationReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                    >,
                                >
                            )
                            .clone_block_and_goto(destination_origin);
                            return V::new();
                        } else if self.can_be_constant_folded(branch.condition().base, destination_origin, false, 0) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                GraphVisitor<
                                    BranchEliminationReducer<
                                        MachineOptimizationReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                    >,
                                >
                            )
                            .clone_block_and_goto(destination_origin);
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if last_op.is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>() {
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
                if self
                    .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                    .current_block()
                    .predecessor_count()
                    == 1
                    && self
                        .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                        .current_block()
                        .begin()
                        .eq(self
                            .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                            .output_graph()
                            .next_operation_index())
                {
                    let prev_block = self
                        .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                        .current_block()
                        .last_predecessor();
                    if prev_block
                        .last_operation_mut(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph(),
                        )
                        .is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>()
                    {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    GraphVisitor<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >
                )
                .clone_and_inline_block(destination_origin);
                return V::new();
            } else {
                let goto_op = last_op.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
                if !goto_op.is_null() {
                    if goto_op.destination.is_merge()
                        && goto_op.destination.predecessor_count() > 1
                        && self.contains_only_phis_and_goto(destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            GraphVisitor<
                                BranchEliminationReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >
                        )
                        .clone_and_inline_block(destination_origin);
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_goto_2(self, destination, is_backedge))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let condition_value = self.known_conditions.get(condition);
            if !condition_value.base.base.base.base.base.has_value() {
                self.known_conditions.insert_new_key(
                    condition,
                    if negated {
                        KnownCondition::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if (condition_value.arrow_mut().is_non_zero() && !negated)
                || (condition_value.arrow_mut().is_zero() && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(self.reduce_deoptimize_2::<V<EagerFrameState>>(frame_state, parameters));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_deoptimize_if_2(self, condition, frame_state, negated, parameters)
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let condition_value = self.known_conditions.get(condition);
            if !condition_value.base.base.base.base.base.has_value() {
                self.known_conditions.insert_new_key(
                    condition,
                    if negated {
                        KnownCondition::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::non_zero()
                    } else {
                        KnownCondition::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::zero()
                    },
                );
                break 'no_change;
            }
            if rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .matcher()
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_word32_word_with_bits(condition))
            {
                break 'no_change;
            }
            let static_condition = rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .word32_constant_i32(if condition_value.arrow_mut().is_zero() { 0 } else { 1 });
            if negated {
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .trap_if_eager_frame_state(ConstOrV::from_v(static_condition), frame_state, trap_id);
            }
            return V::invalid();
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_trap_if_3(self, condition, frame_state, negated, trap_id)
    }

    #[inline]
    pub unsafe fn replay_missing_predecessors(&self, new_block: Ptr<Block>) {
        // Collect blocks that need to be replayed.
        rt::object!(SmallVector<Ptr<Block>, 32>, missing_blocks = <SmallVector<Ptr<Block>, 32>>::construct());
        let mut dom = new_block.get_dominator();
        while !dom.is_null() && dom != *self.dominator_path.back_mut() {
            missing_blocks.push_back(dom);
            dom = dom.get_dominator();
        }
        // Actually does the replaying, starting from the oldest block and finishing
        // with the newest one (so that they will later be removed in the correct
        // order).
        let range = reversed::<_, reverse_iterator<Ptr<Ptr<Block>>>, SmallVector<Ptr<Block>, 32>>(missing_blocks);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            'next: {
                let block = *begin.deref();
                self.start_layer(block);
                if block.is_branch_target() {
                    let op = block.last_predecessor().last_operation_mut(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph(),
                    );
                    let branch = op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
                    if !branch.is_null() {
                        if self.known_conditions.contains(branch.condition()) {
                            // We won't learn anything new about the condition here.
                            break 'next;
                        }
                        // DCHECK(branch->if_true->index() == block->index() || branch->if_false->index() == block->index());
                        let condition_value: KnownCondition<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        > = if branch.if_true.index().valid() {
                            if branch.if_true.index().eq(block.index()) {
                                KnownCondition::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >::non_zero()
                            } else {
                                KnownCondition::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >::zero()
                            }
                        } else if branch.if_false.index().eq(block.index()) {
                            KnownCondition::<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >::zero()
                        } else {
                            KnownCondition::<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >::non_zero()
                        };
                        self.known_conditions.insert_new_key(branch.condition(), condition_value);
                    } else {
                        let switch_op = op.try_cast::<SwitchOp, { OperationT::<SwitchOp>::OPCODE as u8 }>();
                        if !switch_op.is_null() {
                            if self.known_conditions.contains(switch_op.input()) {
                                // TODO(dmercadier): The LayeredHashMap doesn't support updating
                                // existing entries. If it did, then we could here only skip Exact
                                // and still update the entry in the AnyNonZero case. Switching to a
                                // SnapshotTable would fix this issue.
                                break 'next;
                            }
                            for cas in rt::each(switch_op.cases.begin(), switch_op.cases.end()) {
                                if cas.destination.index().eq(block.index()) {
                                    self.known_conditions.insert_new_key(switch_op.input(), KnownCondition::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>::exact(cas.value));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn can_be_constant_folded(
        &self,
        idx: OpIndex,
        cond_input_block: Ptr<Block>,
        has_phi: bool,
        depth: i32,
    ) -> bool {
        // We limit the depth of the search to {MAX_DEPTH} in order to avoid
        // potentially visiting a lot of nodes.
        if depth > MAX_DEPTH {
            return false;
        }
        let op = self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph().get(idx);
        if !cond_input_block.contains(idx) {
            // If we reach a ConstantOp without having gone through a Phi, then the
            // condition can be constant-folded without performing block cloning.
            return has_phi && op.is::<{ OPERATION_T_OPCODE as u8 }>();
        }
        if op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
            let curr_block_pred_idx = cond_input_block.get_predecessor_index(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                    .current_block()
                    .origin_for_block_end(),
            );
            // There is no need to increment {depth} on this recursive call, because
            // it will anyways exit early because {idx} won't be in
            // {cond_input_block}.
            return self.can_be_constant_folded(
                op.input(curr_block_pred_idx as usize),
                cond_input_block,
                /* has_phi */ true,
                depth,
            );
        } else if op.is::<{ OPERATION_T_OPCODE as u8 }>() {
            return true;
        } else if op.input_count == 0 {
            // Any operation that has no input but is not a ConstantOp probably won't
            // be able to be constant-folded away (eg, load_root_register).
            return false;
        } else if !op.effects().can_be_constant_folded() {
            // Operations with side-effects won't be able to be constant-folded.
            return false;
        }
        for i in 0..op.input_count as i32 {
            if !self.can_be_constant_folded(op.input(i as usize), cond_input_block, has_phi, depth + 1) {
                return false;
            }
        }
        has_phi
    }

    #[inline]
    pub unsafe fn contains_only_phis_and_goto(&self, block: Ptr<Block>) -> bool {
        let range = iterate_without_last(Ptr::to(
            &mut self
                .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                .input_graph()
                .operations(block),
        ));
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            if !op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                return false;
            }
            begin.inc();
        }
        // DCHECK(block->last_operation(__ input_graph()).template Is<GotoOp>());
        true
    }
}
