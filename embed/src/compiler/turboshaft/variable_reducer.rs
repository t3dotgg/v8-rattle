// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/variable_reducer.rs, or alone.

use super::*;
use crate::src::base::template_meta_programming::list::{
    List1, List1GraphEmitter, List1GraphVisitor, List1MachineLoweringReducer, List1ReducerBase,
    List1RequiredOptimizationReducer, List1WasmJSLoweringReducer, List1_2, List1_3,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceGraphVisitorGraphVisitor,
    AssemblerOpInterfaceGraphVisitorReschedulingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, AssemblerTypedOptimizationsReducer,
    AssemblerWasmInJSInliningReducer, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer,
    ReducePhi,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{ConstantOp, PhiOp, RttCanonOp};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceFrameStateContinuation_2, ReduceOperationWith3ArgsOpIndexVectorVector_2,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;

impl<AfterNext: Copy> VariableReducer<AfterNext> {
    #[inline]
    pub unsafe fn bind_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        new_block: *mut Block,
    ) where
        T: Bind<W, Z, T2, (), (), (), (), (), (), (), (), (), ()>,
        U: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: LoadRootRegister + PendingLoopPhiOpIndex,
        Self: MergeOpIndices<T2_2, T2_3, T2_4, T2_5, T2_6>,
    {
        <T as Bind<W, Z, T2, (), (), (), (), (), (), (), (), (), ()>>::bind(this as *mut T, new_block);
        Self::seal_and_save_variable_snapshot(this);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::clear(&raw mut (*this).predecessors);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::push_back_copy(
                &raw mut (*this).predecessors,
                optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::begin_mut(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::end_mut(&raw mut (*this).predecessors),
        );
        let merge_variables = move |mut var: Variable, predecessors: ConstVector<OpIndex>| -> OpIndex {
            for idx in rt::values(predecessors.begin(), predecessors.end()) {
                if !idx.valid() {
                    // If any of the predecessors' value is Invalid, then we shouldn't
                    // merge {var}.
                    return OpIndex::invalid();
                } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
                    idx,
                )) {
                    // Variables that once contain the root register never contain another
                    // value.
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadRootRegister>::load_root_register(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)));
                }
            }
            <Self as MergeOpIndices<T2_2, T2_3, T2_4, T2_5, T2_6>>::merge_op_indices(
                this,
                predecessors,
                (*Variable::data(&raw mut var)).rep,
            )
        };
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::start_new_snapshot_with_merge_fun(
            &raw mut (*this).table.base,
            vector_of::<
                ZoneVector<SnapshotTableSnapshot<OpIndex, VariableData>>,
                SnapshotTableSnapshot<OpIndex, VariableData>,
            >(&raw mut (*this).predecessors)
            .to_snapshot_table_snapshot_vector(),
            merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::begin(
                &raw const (*this).table.active_loop_variables.base,
            );
            let active_loop_variables_end = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::end(
                &raw const (*this).table.active_loop_variables.base,
            );
            if IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair<Variable, OpIndex>>::new(<U as PhaseZone>::phase_zone(Self::asm::<U>(this)));
                let mut begin_2 = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::begin(
                    &raw const (*this).table.active_loop_variables.base,
                );
                let end_2 = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::end(
                    &raw const (*this).table.active_loop_variables.base,
                );
                while IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::ne(
                    &raw const begin_2,
                    end_2,
                ) {
                    let mut var = IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::deref(
                        &raw mut begin_2,
                    );
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = index::V::<Any>::from_op_index(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                    > as PendingLoopPhiOpIndex>::pending_loop_phi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        *SnapshotTableOpIndexVariableData::get(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<U>(this, var, pending_loop_phi.base);
                    ZoneVector::<pair<Variable, OpIndex>>::push_back_2(
                        &raw mut pending_phis,
                        &mut pair::<Variable, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::inc(&raw mut begin_2);
                }
                OptionalVariable::emplace_variable(
                    raw_hash_map::<RawHashSetVariable>::index::<
                        BlockIndex,
                        OptionalVariable,
                        BlockIndex,
                        RawHashSetIteratorBlockIndex,
                        BlockIndex,
                    >(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn bind<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadRootRegister + PendingLoopPhiOpIndex,
        Self: MergeOpIndices<V, W, (), (), ()>,
    {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::clear(&raw mut (*this).predecessors);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::push_back_copy(
                &raw mut (*this).predecessors,
                optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::begin_mut(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::end_mut(&raw mut (*this).predecessors),
        );
        let merge_variables = move |mut var: Variable, predecessors: ConstVector<OpIndex>| -> OpIndex {
            for idx in rt::values(predecessors.begin(), predecessors.end()) {
                if !idx.valid() {
                    // If any of the predecessors' value is Invalid, then we shouldn't
                    // merge {var}.
                    return OpIndex::invalid();
                } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                    <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
                    idx,
                )) {
                    // Variables that once contain the root register never contain another
                    // value.
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as LoadRootRegister>::load_root_register(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)));
                }
            }
            <Self as MergeOpIndices<V, W, (), (), ()>>::merge_op_indices(
                this,
                predecessors,
                (*Variable::data(&raw mut var)).rep,
            )
        };
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::start_new_snapshot_with_merge_fun(
            &raw mut (*this).table.base,
            vector_of::<
                ZoneVector<SnapshotTableSnapshot<OpIndex, VariableData>>,
                SnapshotTableSnapshot<OpIndex, VariableData>,
            >(&raw mut (*this).predecessors)
            .to_snapshot_table_snapshot_vector(),
            merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::begin(
                &raw const (*this).table.active_loop_variables.base,
            );
            let active_loop_variables_end = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::end(
                &raw const (*this).table.active_loop_variables.base,
            );
            if IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair<Variable, OpIndex>>::new(<T as PhaseZone>::phase_zone(Self::asm::<T>(this)));
                let mut begin_2 = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::begin(
                    &raw const (*this).table.active_loop_variables.base,
                );
                let end_2 = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::end(
                    &raw const (*this).table.active_loop_variables.base,
                );
                while IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::ne(
                    &raw const begin_2,
                    end_2,
                ) {
                    let mut var = IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::deref(
                        &raw mut begin_2,
                    );
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = index::V::<Any>::from_op_index(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    > as PendingLoopPhiOpIndex>::pending_loop_phi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        *SnapshotTableOpIndexVariableData::get(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<T>(this, var, pending_loop_phi.base);
                    ZoneVector::<pair<Variable, OpIndex>>::push_back_2(
                        &raw mut pending_phis,
                        &mut pair::<Variable, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::inc(&raw mut begin_2);
                }
                OptionalVariable::emplace_variable(
                    raw_hash_map::<RawHashSetVariable>::index::<
                        BlockIndex,
                        OptionalVariable,
                        BlockIndex,
                        RawHashSetIteratorBlockIndex,
                        BlockIndex,
                    >(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_goto<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        UniformReducerAdapter<T>: ReduceGoto_2<V, W>,
        U: Get + OutputGraph,
    {
        let result = index::V::<None_>::from_op_index(<UniformReducerAdapter<T> as ReduceGoto_2<V, W>>::reduce_goto(
            this as *mut UniformReducerAdapter<T>,
            destination,
            is_backedge,
        ));
        if !Block::is_bound(destination) {
            return result;
        }
        // For loops, we have to "fix" the PendingLoopPhis (= replace them with
        // regular loop phis).
        let it = RawHashSetVariable::find_mut::<
            BlockIndex,
            map_slot_type<BlockIndex, OptionalVariable>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).loop_pending_phis.base.base.base, &Block::index(destination));
        if ne_2::<
            FlatHashMapPolicy<BlockIndex, OptionalVariable>,
            Hash<BlockIndex>,
            equal_to<BlockIndex>,
            pair<BlockIndex, OptionalVariable>,
            map_slot_type<BlockIndex, OptionalVariable>,
        >(
            &raw const it,
            &RawHashSetVariable::end_mut::<map_slot_type<BlockIndex, OptionalVariable>>(
                &raw mut (*this).loop_pending_phis.base.base.base,
            ),
        ) {
            let range =
                OptionalVariable::value_mut(&raw mut (*RawHashSetIteratorBlockIndex::arrow(&raw const it)).second);
            for at_1 in rt::each(
                ZoneVector::<pair<Variable, OpIndex>>::begin_mut(range),
                ZoneVector::<pair<Variable, OpIndex>>::end_mut(range),
            ) {
                let pair { first: var, second: pending_phi_idx } = *at_1;
                let pending_phi =
                    Operation::cast::<PendingLoopPhiOp>(<U as Get>::get(Self::asm::<U>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
                    pending_phi_idx,
                    vector_of_initializer_list::<OpIndex>(initializer_list::of(&[
                        PendingLoopPhiOp::first(pending_phi),
                        Self::get_variable(this, var),
                    ])),
                    (*pending_phi).rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_goto_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        T: uniform_reducer_adapter::ReduceGoto<V, W, X, W>,
        U: Get + OutputGraph,
    {
        let result = <T as uniform_reducer_adapter::ReduceGoto<V, W, X, W>>::reduce_goto(
            this as *mut T,
            destination,
            is_backedge,
        );
        if !Block::is_bound(destination) {
            return result;
        }
        // For loops, we have to "fix" the PendingLoopPhis (= replace them with
        // regular loop phis).
        let it = RawHashSetVariable::find_mut::<
            BlockIndex,
            map_slot_type<BlockIndex, OptionalVariable>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).loop_pending_phis.base.base.base, &Block::index(destination));
        if ne_2::<
            FlatHashMapPolicy<BlockIndex, OptionalVariable>,
            Hash<BlockIndex>,
            equal_to<BlockIndex>,
            pair<BlockIndex, OptionalVariable>,
            map_slot_type<BlockIndex, OptionalVariable>,
        >(
            &raw const it,
            &RawHashSetVariable::end_mut::<map_slot_type<BlockIndex, OptionalVariable>>(
                &raw mut (*this).loop_pending_phis.base.base.base,
            ),
        ) {
            let range =
                OptionalVariable::value_mut(&raw mut (*RawHashSetIteratorBlockIndex::arrow(&raw const it)).second);
            for at_1 in rt::each(
                ZoneVector::<pair<Variable, OpIndex>>::begin_mut(range),
                ZoneVector::<pair<Variable, OpIndex>>::end_mut(range),
            ) {
                let pair { first: var, second: pending_phi_idx } = *at_1;
                let pending_phi =
                    Operation::cast::<PendingLoopPhiOp>(<U as Get>::get(Self::asm::<U>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
                    pending_phi_idx,
                    vector_of_initializer_list::<OpIndex>(initializer_list::of(&[
                        PendingLoopPhiOp::first(pending_phi),
                        Self::get_variable(this, var),
                    ])),
                    (*pending_phi).rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn merge_op_indices_op_index<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + OutputGraph + PhaseZone,
        RequiredOptimizationReducer<AfterNext>: ReducePhi<V, W>,
        EmitProjectionReducer<X>:
            ReduceOperationWith3ArgsOpIndexVectorVector_2<ConstVector<OpIndex>, ReduceFrameStateContinuation_2<X>>,
    {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_op_index_2::<AfterNext, V, W>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_op_index::<T, U, X, V, W>(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_op_index<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
        EmitProjectionReducer<V>:
            ReduceOperationWith3ArgsOpIndexVectorVector_2<ConstVector<OpIndex>, ReduceFrameStateContinuation_2<V>>,
        RequiredOptimizationReducer<AfterNext>: ReducePhi<W, X>,
    {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct::<{ INLINE_SIZE_32 }>()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast_mut::<FrameStateOp>(Graph::get_mut(
                    <T as OutputGraph>::output_graph(Self::asm::<T>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index_mut(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct::<{ INLINE_SIZE_32 }>());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(<T as PhaseZone>::phase_zone(Self::asm::<T>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin_mut(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end_mut(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
                    &raw mut indices_to_merge,
                    &mut FrameStateOp::parent_frame_state(frame_state).base,
                );
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && FrameStateOp::parent_frame_state(first_frame)
                        .base
                        .eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_op_index::<T, U, V, W, X>(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(<T as PhaseZone>::phase_zone(Self::asm::<T>(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin_mut(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end_mut(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_copy(
                    &raw mut indices_to_merge,
                    &FrameStateOp::state_value(frame_state, i as usize),
                );
                all_inputs_are_the_same = all_inputs_are_the_same
                    && FrameStateOp::state_value(first_frame, i as usize)
                        .eq(FrameStateOp::state_value(frame_state, i as usize));
            }
            if all_inputs_are_the_same {
                // This input does not need to be merged, since its identical for all of
                // the frame states.
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::state_value(first_frame, i as usize));
            } else {
                let rep = FrameStateOp::state_value_rep(first_frame, i as usize);
                let new_input = Self::merge_op_indices_op_index::<T, U, W, X, V>(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::frame_state_any_frame_state::<V>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl<T: Copy> VariableReducer<BranchEliminationReducer<T>> {
    #[inline]
    pub unsafe fn bind_3<U: Copy, V: Copy>(this: *mut Self, new_block: *mut Block)
    where
        U: OutputGraph
            + GeneratingUnreachableOperations
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + Get,
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>:
            Asm_2<U>
                + WrapInTupleIfNeeded_2<LoadRootRegisterOp>
                + WrapInTupleIfNeeded_2<PendingLoopPhiOp>
                + WrapInTupleIfNeeded_2<ConstantOp>
                + WrapInTupleIfNeeded_2<RttCanonOp>
                + WrapInTupleIfNeeded_2<PhiOp>
                + WrapInTupleIfNeeded_2<FrameStateOp>,
    {
        BranchEliminationReducer::<T>::bind_2::<U>(this as *mut BranchEliminationReducer<T>, new_block);
        Self::seal_and_save_variable_snapshot(this);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::clear(&raw mut (*this).predecessors);
        ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::push_back_copy(
                &raw mut (*this).predecessors,
                optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::begin_mut(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::end_mut(&raw mut (*this).predecessors),
        );
        let merge_variables = move |mut var: Variable, predecessors: ConstVector<OpIndex>| -> OpIndex {
            for idx in rt::values(predecessors.begin(), predecessors.end()) {
                if !idx.valid() {
                    // If any of the predecessors' value is Invalid, then we shouldn't
                    // merge {var}.
                    return OpIndex::invalid();
                } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
                    idx,
                )) {
                    // Variables that once contain the root register never contain another
                    // value.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root_register_2::<
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)));
                }
            }
            Self::merge_op_indices_op_index::<
                U,
                V,
                U,
                V,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>,
            >(this, predecessors, (*Variable::data(&raw mut var)).rep)
        };
        <ChangeTrackingSnapshotTable<VariableTable<BranchEliminationReducer<T>>, OpIndex>>::start_new_snapshot_with_merge_fun(&raw mut (*this).table.base, vector_of::<ZoneVector<SnapshotTableSnapshot<OpIndex, VariableData>>, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<
                Variable,
                GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>,
            >::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<
                Variable,
                GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>,
            >::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>>::ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair<Variable, OpIndex>>::new(<U as PhaseZone>::phase_zone(Self::asm::<U>(this)));
                let mut begin_2 =
                    IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>>::begin(
                        &raw const (*this).table.active_loop_variables.base,
                    );
                let end_2 = IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>>::end(
                    &raw const (*this).table.active_loop_variables.base,
                );
                while IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>>::ne(
                    &raw const begin_2,
                    end_2,
                ) {
                    let mut var = IntrusiveSetIterator::<
                        Variable,
                        GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>,
                    >::deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = index::V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                    >::pending_loop_phi_op_index_2::<
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        *SnapshotTableOpIndexVariableData::get(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<U>(this, var, pending_loop_phi.base);
                    ZoneVector::<pair<Variable, OpIndex>>::push_back_2(
                        &raw mut pending_phis,
                        &mut pair::<Variable, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIterator::<Variable, GetActiveLoopVariablesIndex<BranchEliminationReducer<T>>>::inc(
                        &raw mut begin_2,
                    );
                }
                OptionalVariable::emplace_variable(
                    raw_hash_map::<RawHashSetVariable>::index::<
                        BlockIndex,
                        OptionalVariable,
                        BlockIndex,
                        RawHashSetIteratorBlockIndex,
                        BlockIndex,
                    >(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)),
                    &raw mut pending_phis,
                );
            }
        }
    }
}

pub trait MergeOpIndices<T, U, V, W, X>: Sized {
    unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex;
}

impl<
    AfterNext: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
    T2_6: Copy,
> Bind<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6> for VariableReducer<AfterNext>
where
    T: Bind<W, Z, T2, (), (), (), (), (), (), (), (), (), ()>,
    U: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: LoadRootRegister + PendingLoopPhiOpIndex,
    Self: MergeOpIndices<T2_2, T2_3, T2_4, T2_5, T2_6>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<AfterNext>::bind_2::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(this, new_block)
    }
}

pub trait ReduceGoto_2<T, U>: Sized {
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex;
}

impl<AfterNext: Copy, T: Copy, U: Copy, V: Copy, W: Copy> uniform_reducer_adapter::ReduceGoto<T, U, V, W>
    for VariableReducer<AfterNext>
where
    UniformReducerAdapter<T>: ReduceGoto_2<V, W>,
    U: Get + OutputGraph,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> index::V<None_> {
        VariableReducer::<AfterNext>::reduce_goto::<T, U, V, W>(this, destination, is_backedge)
    }
}

rt::forward!(VariableReducer<AssertTypesReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerAssertTypesReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<BlockInstrumentationReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerBlockInstrumentationReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>, (), ()>);

rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerGraphVisitor, List1_3, (), (), ()>);

rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerGraphVisitor_2, List1GraphEmitter, (), (), ()>);

rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase, (), (), ()>);

rt::forward!(VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerSimplifiedOptimizationReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<IfElseCascadeToSwitchReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerIfElseCascadeToSwitchReducer, List1_2, IfElseCascadeToSwitchReducer, (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> MergeOpIndices<U, V, W, X, Y>
    for VariableReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: PhiOpIndex<W, X, Y> + FrameState<AnyFrameState>,
    U: OutputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        VariableReducer::<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>::merge_op_indices::<U, V, W, X, Y>(
            this, inputs, maybe_rep,
        )
    }
}

rt::forward!(VariableReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, List1ReducerBase, (), (), ()>);

rt::forward!(VariableReducer<LoopOptimizationReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerLoopOptimizationReducer, List1ReducerBase, (), (), ()>);

rt::forward!(VariableReducer<LoopPeelingReducerStackBottom> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1, (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> MergeOpIndices<U, V, W, X, Y>
    for VariableReducer<LoopStackCheckElisionReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: PhiOpIndex<W, X, Y> + FrameState<AnyFrameState>,
    U: OutputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        VariableReducer::<LoopStackCheckElisionReducer<T>>::merge_op_indices::<U, V, W, X, Y>(this, inputs, maybe_rep)
    }
}

rt::forward!(VariableReducerBranchEliminationReducer as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase, (), (), ()>);

rt::forward!(VariableReducerMemoryOptimizationReducer as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<MaglevAssertTypesReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, (), (), ()>);

rt::forward!(VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, (), (), ()>);

rt::forward!(VariableReducerMachineOptimizationReducerSelectLoweringReducer as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer, (), (), ()>);

rt::forward!(VariableReducer<TypedOptimizationsReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerTypedOptimizationsReducer, List1ReducerBase, (), (), ()>);

rt::forward!(VariableReducer<WasmInJSInliningReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerWasmInJSInliningReducer, List1, (), (), ()>);

rt::forward!(VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase, (), (), ()>);

impl<T: Copy, U: Copy, V: Copy> MergeOpIndices<U, V, (), (), ()> for VariableReducer<WasmLoweringReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        PhiOpIndex<(), (), ()> + FrameState<AnyFrameState>,
    U: OutputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        VariableReducer::<WasmLoweringReducer<T>>::merge_op_indices::<U, V, (), (), ()>(this, inputs, maybe_rep)
    }
}

rt::forward!(VariableReducer<WasmRevecReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerWasmRevecReducer, List1GraphEmitter, (), (), ()>);

rt::forward!(VariableReducer<WasmShuffleReducer> as MergeOpIndices<(), (), (), (), ()>: merge_op_indices(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex = Self::merge_op_indices::<AssemblerWasmShuffleReducer, List1GraphEmitter, (), (), ()>);

impl<T: Copy, U: Copy, V: Copy> MergeOpIndices<U, V, (), (), ()> for VariableReducer<BranchEliminationReducer<T>>
where
    U: GeneratingUnreachableOperations
        + Get
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm_2<U>
        + WrapInTupleIfNeeded_2<ConstantOp>
        + WrapInTupleIfNeeded_2<RttCanonOp>
        + WrapInTupleIfNeeded_2<PhiOp>
        + WrapInTupleIfNeeded_2<FrameStateOp>,
{
    #[inline(always)]
    unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        VariableReducer::<BranchEliminationReducer<T>>::merge_op_indices_op_index::<
            U,
            V,
            U,
            V,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>,
        >(this, inputs, maybe_rep)
    }
}
