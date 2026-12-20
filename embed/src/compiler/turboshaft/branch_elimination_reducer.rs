// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/branch-elimination-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/branch_elimination_reducer.rs, or alone.

use super::*;

impl
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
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
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                            LoopStackCheckElisionReducerReducerBase,
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                    >,
                                >,
                            >,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                    LoopStackCheckElisionReducerReducerBase,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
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
            let if_true_origin = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::origin_for_block_start(
                (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::origin_for_block_start(
                    (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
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
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::input_graph(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                                LoopStackCheckElisionReducerReducerBase,
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                        >,
                                    >,
                                >,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >(this)),
                                GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::map_to_new_graph(
                                    (Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitor<LoopStackCheckElisionReducerReducerBase>,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                    LoopStackCheckElisionReducerReducerBase,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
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
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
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
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                            MachineOptimizationReducer<
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                        >,
                                    >,
                                >,
                            >,
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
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
            let if_true_origin = GraphVisitorBranchEliminationReducer::origin_for_block_start(
                (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>()) as *const GraphVisitorBranchEliminationReducer,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin = GraphVisitorBranchEliminationReducer::origin_for_block_start(
                    (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitorBranchEliminationReducer,
                    if_false,
                );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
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
                            AssemblerMachineOptimizationReducerBranchEliminationReducer::input_graph(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                                MachineOptimizationReducer<
                                    BranchEliminationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                            >,
                                        >,
                                    >,
                                >,
                                BranchEliminationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                        >,
                                    >,
                                >,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                                >(this)),
                                GraphVisitorBranchEliminationReducer::map_to_new_graph(
                                    (Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitorBranchEliminationReducer,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value = LayeredHashMap::<
                KnownCondition<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >::get(&raw mut (*this).known_conditions, cond);
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    if (*optional::<
                        KnownCondition<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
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
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> {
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
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                            LateEscapeAnalysisReducerValueNumberingReducer,
                            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            (*cas).destination,
                        );
                        return V::invalid();
                    }
                }
                // No case matched the current value of the input, which means that we'll
                // end up in the default case.
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    default_case,
                );
                return V::invalid();
            }
            // We can't optimize this branch.
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_switch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            input,
            cases,
            default_case,
            default_hint,
        ))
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
            let if_true_origin = GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::origin_for_block_start(
                (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                if_true,
            );
            if !if_true_origin.is_null() {
                let if_false_origin =
                    GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::origin_for_block_start(
                        (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                            .add(size_of::<AssemblerData>())
                            as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                        if_false,
                    );
                if !if_false_origin.is_null() {
                    let first_op_true = Block::first_operation(
                        if_true_origin,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(
                            this
                        )),
                    );
                    let first_op_false = Block::first_operation(
                        if_false_origin,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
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
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(
                                this
                            )),
                        ) {
                            // Using `ReduceInputGraphGoto()` here enables more optimizations.
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                                LateEscapeAnalysisReducerValueNumberingReducer,
                                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph(
                                    (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)
                                        as *const u8)
                                        .add(size_of::<AssemblerData>())
                                        as *const GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>,
                                    merge_block,
                                ),
                            );
                            return V::invalid();
                        }
                    }
                }
            }
            let mut cond_value =
                LayeredHashMap::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::get(
                    &raw mut (*this).known_conditions,
                    cond,
                );
            if cond_value.to_bool() {
                // We already know the value of {cond}. We thus remove the branch (this is
                // the "first" optimization in the documentation at the top of this
                // module).
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    if (*optional::<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::arrow_mut_2(
                        &raw mut cond_value,
                    ))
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
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_branch::<
            V<Word32>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            cond,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl<Next: Copy, T: Copy, U: Copy> Bind<T, U, (), (), (), (), (), (), (), (), (), (), ()>
    for BranchEliminationReducer<Next>
where
    T: OutputGraph,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<Next>::bind::<T, U>(this, new_block)
    }
}

rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>> as ReduceGoto<(), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>::reduce_goto);

rt::forward!(BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>> as ReduceGoto<(), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>::reduce_goto);

rt::forward!(BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>> as ReduceGoto<(), (), (), ()>: reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_goto);
