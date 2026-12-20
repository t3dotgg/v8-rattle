// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h

use crate::lib::optional::optional;
use crate::src::base::iterator::iterator_range;
use crate::src::base::template_meta_programming::list::{List1GraphEmitter, List1ReducerBase};
use crate::src::base::vector::Vector;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, KnownCondition, MAX_OP_COUNT_FOR_CLONING,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, AnyOrNone, ConstOrV, EagerFrameState, None_, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, DeoptimizeIfOp, GotoOp, OPERATION_T_OPCODE, Operation, OperationT, PhiOp, ReturnOp,
    SelectOpImplementation, SwitchOp, SwitchOpCase,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
};

impl BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = Self::get_exact(this, input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional::<i32>::deref_mut(&raw mut cond_value) {
                        AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_switch_word32_2(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor::<
                BranchEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                >,
            >::origin_for_block_start(
                (Self::asm::<AssemblerBranchEliminationReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor::<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >::origin_for_block_start(
                    (Self::asm::<AssemblerBranchEliminationReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const GraphVisitor<
                            BranchEliminationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                            >,
                        >,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerBranchEliminationReducer::input_graph(Self::asm::<AssemblerBranchEliminationReducer>(
                            this,
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerBranchEliminationReducer::input_graph(Self::asm::<AssemblerBranchEliminationReducer>(
                            this,
                        )),
                    );
                    let true_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_true);
                    let false_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::has_phis(
                            merge_block,
                            AssemblerBranchEliminationReducer::input_graph(Self::asm::<
                                AssemblerBranchEliminationReducer,
                            >(this)),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(
                                    this,
                                )),
                                GraphVisitor::<
                                    BranchEliminationReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                    >,
                                >::map_to_new_graph(
                                    (Self::asm::<AssemblerBranchEliminationReducer>(this) as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitor<
                                            BranchEliminationReducer<
                                                EmitProjectionReducer<
                                                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
                                                >,
                                            >,
                                        >,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::goto_graph_visitor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    if (*optional::<
                        KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                    >::arrow_mut_2(&raw mut cond_value))
                    .is_zero()
                    {
                        if_false
                    } else {
                        if_true
                    },
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_branch_2::<
                V<Word32>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                cond,
                if_true,
                if_false,
                hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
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
            let mut cond_value = LayeredHashMap::<
                KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                if (*optional::<
                    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                >::arrow_mut_2(&raw mut cond_value))
                .is_zero()
                {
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
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                implem,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor::<
                BranchEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                >,
            >::origin_for_block_start(
                (Self::asm::<AssemblerBranchEliminationReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >,
                destination,
            );
            if destination_origin.is_null() || !Block::is_merge(destination_origin) {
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
            let last_op = Block::last_operation(
                destination_origin,
                AssemblerBranchEliminationReducer::input_graph(Self::asm::<AssemblerBranchEliminationReducer>(this)),
            );
            if Block::op_count_upper_bound(destination_origin) > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !VariableReducer::<
                BranchEliminationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                >,
            >::can_create_n_variables::<AssemblerBranchEliminationReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                Block::op_count_upper_bound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(AssemblerBranchEliminationReducer::data(Self::asm::<
                AssemblerBranchEliminationReducer,
            >(this)))
            {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = Graph::operations(
                    AssemblerBranchEliminationReducer::input_graph(Self::asm::<AssemblerBranchEliminationReducer>(
                        this,
                    )),
                    destination_origin,
                );
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(op) {
                        break 'no_change;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(last_op);
            if !branch.is_null() {
                let condition = GraphVisitor::<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >::map_to_new_graph_v::<Word32, true, AssemblerBranchEliminationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    BranchOp::condition(branch),
                    -1,
                );
                if condition.base.valid() {
                    if !LayeredHashMap::<
                        KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                    >::contains(&raw mut (*this).known_conditions, condition)
                    {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<
                        BranchEliminationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                        >,
                    >::clone_block_and_goto::<AssemblerBranchEliminationReducer, List1GraphEmitter>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                        destination_origin,
                    );
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                            AssemblerBranchEliminationReducer::input_graph(Self::asm::<
                                AssemblerBranchEliminationReducer,
                            >(this)),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor::<
                                BranchEliminationReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >,
                            >::clone_block_and_goto::<AssemblerBranchEliminationReducer, List1GraphEmitter>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(
                                    this,
                                )),
                                destination_origin,
                            );
                            return V::new();
                        } else if Self::can_be_constant_folded::<AssemblerBranchEliminationReducer>(
                            this,
                            BranchOp::condition(branch).base,
                            destination_origin,
                            false,
                            0,
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<
                                BranchEliminationReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                                >,
                            >::clone_block_and_goto::<AssemblerBranchEliminationReducer, List1GraphEmitter>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(
                                    this,
                                )),
                                destination_origin,
                            );
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(last_op) {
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
                if Block::predecessor_count(AssemblerBranchEliminationReducer::current_block(Self::asm::<
                    AssemblerBranchEliminationReducer,
                >(this)))
                    == 1
                    && Block::begin(AssemblerBranchEliminationReducer::current_block(Self::asm::<
                        AssemblerBranchEliminationReducer,
                    >(this)))
                    .eq(Graph::next_operation_index(AssemblerBranchEliminationReducer::output_graph(Self::asm::<
                        AssemblerBranchEliminationReducer,
                    >(
                        this
                    ))))
                {
                    let prev_block =
                        Block::last_predecessor(AssemblerBranchEliminationReducer::current_block(Self::asm::<
                            AssemblerBranchEliminationReducer,
                        >(
                            this
                        ))) as *const Block;
                    if Operation::is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>(Block::last_operation_mut(
                        prev_block,
                        AssemblerBranchEliminationReducer::output_graph(
                            Self::asm::<AssemblerBranchEliminationReducer>(this),
                        ),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<
                    BranchEliminationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    >,
                >::clone_and_inline_block_2::<AssemblerBranchEliminationReducer, List1GraphEmitter>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    destination_origin,
                );
                return V::new();
            } else {
                let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(last_op);
                if !goto_op.is_null() {
                    if Block::is_merge((*goto_op).destination)
                        && Block::predecessor_count((*goto_op).destination) > 1
                        && Self::contains_only_phis_and_goto::<AssemblerBranchEliminationReducer>(
                            this,
                            destination_origin,
                        )
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<
                            BranchEliminationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                            >,
                        >::clone_and_inline_block_2::<AssemblerBranchEliminationReducer, List1GraphEmitter>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                            destination_origin,
                        );
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_goto_3(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                destination,
                is_backedge,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::non_zero()
                    } else {
                        KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::zero()
                    },
                );
                break 'no_change;
            }
            if ((*optional::<
                KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            >::arrow_mut_2(&raw mut condition_value))
            .is_non_zero()
                && !negated)
                || ((*optional::<
                    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                >::arrow_mut_2(&raw mut condition_value))
                .is_zero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(UniformReducerAdapter::<
                    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
                >::reduce_deoptimize_2::<V<EagerFrameState>>(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_deoptimize_if_2::<
                V<Word32>,
                V<EagerFrameState>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                condition,
                frame_state,
                negated,
                parameters,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
                    condition,
                    if negated {
                        KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::non_zero()
                    } else {
                        KnownCondition::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::zero()
                    },
                );
                break 'no_change;
            }
            if (*AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::matcher(
                (Self::asm::<AssemblerBranchEliminationReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
            ))
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word32>(condition))
            {
                break 'no_change;
            }
            let static_condition = AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                if (*optional::<
                    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
                >::arrow_mut_2(&raw mut condition_value))
                .is_zero()
                {
                    0
                } else {
                    1
                },
            );
            if negated {
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducer>(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_trap_if_2::<
                V<Word32>,
                OptionalV<EagerFrameState>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
                condition,
                frame_state,
                negated,
                trap_id,
            ),
        )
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
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut cond_value = Self::get_exact(this, input.base);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove this switch and
                // just Goto to the right destination.
                for cas in rt::each(cases.begin(), cases.end()) {
                    if (*cas).value == *optional::<i32>::deref_mut(&raw mut cond_value) {
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (*cas).destination);
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), default_case);
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_switch_3(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let if_true_origin = GraphVisitor::<
                BranchEliminationReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::origin_for_block_start(
                (Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor::<
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::origin_for_block_start(
                    (Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<
                            BranchEliminationReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this
                        )),
                    );
                    let true_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_true);
                    let false_goto =
                        Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(first_op_false);
                    // We apply the fourth optimization, replacing empty braches with a
                    // Goto to their destination (if it's the same block).
                    if !true_goto.is_null()
                        && !false_goto.is_null()
                        && (*true_goto).destination == (*false_goto).destination
                    {
                        let merge_block = (*true_goto).destination;
                        if !Block::has_phis(
                            merge_block,
                            AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), GraphVisitor::<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>::map_to_new_graph((Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>, merge_block));
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), if (*optional::<KnownCondition<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>::arrow_mut_2(&raw mut cond_value)).is_zero() { if_false } else { if_true });
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_branch_3(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
            cond.base,
            if_true,
            if_false,
            hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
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
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                if (*optional::<
                    KnownCondition<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut cond_value))
                .is_zero()
                {
                    return vfalse;
                } else {
                    return vtrue;
                }
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_select_3(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let destination_origin = GraphVisitor::<
                BranchEliminationReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::origin_for_block_start(
                (Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                destination,
            );
            if destination_origin.is_null() || !Block::is_merge(destination_origin) {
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
            let last_op = Block::last_operation(
                destination_origin,
                AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
            );
            if Block::op_count_upper_bound(destination_origin) > MAX_OP_COUNT_FOR_CLONING {
                break 'no_change;
            }
            if !VariableReducer::<
                BranchEliminationReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::can_create_n_variables::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                Block::op_count_upper_bound(destination_origin) as usize,
            ) {
                break 'no_change;
            }
            if PipelineData::is_wasm(AssemblerBranchEliminationReducerMachineOptimizationReducer::data(Self::asm::<
                AssemblerBranchEliminationReducerMachineOptimizationReducer,
            >(
                this
            ))) {
                // Wasm cannot handle it if too many deoptimization exits are created
                // (TooManyDeoptimizationBailouts in the CodeGenerator). In Wasm,
                // DeoptimizeIfOps are rare and cloning them is probably not worth the
                // metadata overhead.
                let range = Graph::operations(
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(
                        this
                    )),
                    destination_origin,
                );
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    if Operation::is::<{ OperationT::<DeoptimizeIfOp>::OPCODE as u8 }>(op) {
                        break 'no_change;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(last_op);
            if !branch.is_null() {
                let condition =
                    GraphVisitor::<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::map_to_new_graph_v::<Word32, true, AssemblerBranchEliminationReducerMachineOptimizationReducer>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        BranchOp::condition(branch),
                        -1,
                    );
                if condition.base.valid() {
                    if !LayeredHashMap::<
                        KnownCondition<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::contains(&raw mut (*this).known_conditions, condition)
                    {
                        // We've already visited the subsequent block's Branch condition, but
                        // we don't know its value right now.
                        break 'no_change;
                    }
                    // The next block {new_dst} is a Merge, and ends with a Branch whose
                    // condition is already known. As per the 2nd optimization, we'll
                    // process {new_dst} right away, and we'll end it with a Goto instead of
                    // its current Branch.
                    GraphVisitor::<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::clone_block_and_goto::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        destination_origin,
                    );
                    return V::new();
                } else {
                    // Optimization 2bis:
                    // {condition} hasn't been visited yet, and thus it doesn't have a
                    // mapping to the new graph. However, if it's the result of a Phi whose
                    // input is coming from the current block, then it still makes sense to
                    // inline {destination_origin}: the condition will then be known.
                    if Block::contains(destination_origin, BranchOp::condition(branch).base) {
                        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(Graph::get(
                            AssemblerBranchEliminationReducerMachineOptimizationReducer::input_graph(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(
                                this
                            )),
                            BranchOp::condition(branch).base,
                        )) {
                            GraphVisitor::<
                                BranchEliminationReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >::clone_block_and_goto::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else if Self::can_be_constant_folded::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this, BranchOp::condition(branch).base, destination_origin, false, 0
                        ) {
                            // If the {cond} only uses constant Phis that come from the current
                            // block, it's probably worth it to clone the block in order to
                            // constant-fold away the Branch.
                            GraphVisitor::<
                                BranchEliminationReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >::clone_block_and_goto::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                destination_origin,
                            );
                            return V::new();
                        } else {
                            break 'no_change;
                        }
                    }
                }
            } else if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(last_op) {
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
                if Block::predecessor_count(AssemblerBranchEliminationReducerMachineOptimizationReducer::current_block(
                    Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this),
                )) == 1
                    && Block::begin(AssemblerBranchEliminationReducerMachineOptimizationReducer::current_block(
                        Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this),
                    ))
                    .eq(Graph::next_operation_index(
                        AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this
                        )),
                    ))
                {
                    let prev_block = Block::last_predecessor(
                        AssemblerBranchEliminationReducerMachineOptimizationReducer::current_block(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this
                        )),
                    ) as *const Block;
                    if Operation::is::<{ OperationT::<SwitchOp>::OPCODE as u8 }>(Block::last_operation_mut(
                        prev_block,
                        AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(
                            this
                        )),
                    )) {
                        break 'no_change;
                    }
                }
                // The destination block in the old graph ends with a Return
                // and the old destination is a merge block, so we can directly
                // inline the destination block in place of the Goto.
                GraphVisitor::<
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::clone_and_inline_block_2::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    destination_origin,
                );
                return V::new();
            } else {
                let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(last_op);
                if !goto_op.is_null() {
                    if Block::is_merge((*goto_op).destination)
                        && Block::predecessor_count((*goto_op).destination) > 1
                        && Self::contains_only_phis_and_goto::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this, destination_origin)
                    {
                        // The destination block in the old graph is a merge block that only
                        // merges Phis and immediately jumps to another merge block, so we can
                        // inline it into the current block and jump directly to the outer merge
                        // block.
                        GraphVisitor::<
                            BranchEliminationReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >::clone_and_inline_block_2::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            List1ReducerBase,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            destination_origin,
                        );
                        return V::new();
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_goto_3(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, destination, is_backedge))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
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
            if ((*optional::<
                KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::arrow_mut_2(&raw mut condition_value))
            .is_non_zero()
                && !negated)
                || ((*optional::<
                    KnownCondition<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::arrow_mut_2(&raw mut condition_value))
                .is_zero()
                    && negated)
            {
                // The condition is true, so we always deoptimize.
                return V::from_op_index(UniformReducerAdapter::<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >::reduce_deoptimize_2::<V<EagerFrameState>>(
                    this as *mut UniformReducerAdapter<
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                    >,
                    frame_state,
                    parameters,
                ));
            } else {
                // The condition is false, so we never deoptimize.
                return V::invalid();
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_deoptimize_if_2(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
            condition,
            frame_state,
            negated,
            parameters,
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut condition_value = LayeredHashMap::<
                KnownCondition<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, condition);
            if !condition_value.base.base.base.base.base.has_value() {
                LayeredHashMap::<
                    KnownCondition<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                >::insert_new_key(
                    &raw mut (*this).known_conditions,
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
            if (*AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::matcher(
                (Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            ))
            .is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word32>(condition))
            {
                break 'no_change;
            }
            let static_condition =
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::arrow_mut_2(&raw mut condition_value))
                    .is_zero()
                    {
                        0
                    } else {
                        1
                    },
                );
            if negated {
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            } else {
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(static_condition),
                    frame_state,
                    trap_id,
                );
            }
            return V::invalid();
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >::reduce_trap_if_3(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
            condition,
            frame_state,
            negated,
            trap_id,
        )
    }
}
