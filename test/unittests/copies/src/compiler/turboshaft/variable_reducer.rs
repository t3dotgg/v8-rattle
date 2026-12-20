// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::optional::{OptionalMoveBaseVariablePairZoneVector, OptionalSnapshotTableSnapshot, optional_2};
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::{
    IntrusiveSet, IntrusiveSetIterator, IntrusiveSetIteratorVariable_11, IntrusiveSetIteratorVariable_13,
    IntrusiveSetIteratorVariable_15, IntrusiveSetIteratorVariable_17, IntrusiveSetIteratorVariable_18,
    IntrusiveSetIteratorVariable_20, IntrusiveSetIteratorVariable_24, IntrusiveSetIteratorVariable_26,
    IntrusiveSetIteratorVariable_29, IntrusiveSetIteratorVariable_3, IntrusiveSetIteratorVariable_31,
    IntrusiveSetIteratorVariable_34, IntrusiveSetIteratorVariable_4, IntrusiveSetIteratorVariable_5,
    IntrusiveSetVariable_11, IntrusiveSetVariable_13, IntrusiveSetVariable_15, IntrusiveSetVariable_17,
    IntrusiveSetVariable_18, IntrusiveSetVariable_20, IntrusiveSetVariable_24, IntrusiveSetVariable_26,
    IntrusiveSetVariable_29, IntrusiveSetVariable_3, IntrusiveSetVariable_31, IntrusiveSetVariable_34,
    IntrusiveSetVariable_4, IntrusiveSetVariable_5,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_op_index};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer, EmitProjectionReducerBranchEliminationReducerGraphVisitor,
    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
    EmitProjectionReducerDeadCodeEliminationReducer, EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
    GraphEmitterBranchEliminationReducerGraphVisitor, GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
    GraphEmitterDeadCodeEliminationReducerGraphVisitor, GraphEmitterDuplicationOptimizationReducer,
    GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor,
    GraphEmitterLateLoadEliminationReducerGraphVisitor, GraphEmitterLoadStoreSimplificationReducerGraphVisitor,
    GraphEmitterLoopPeelingReducerGraphVisitor, GraphEmitterMachineLoweringReducer,
    GraphEmitterMachineOptimizationReducerGraphVisitor, GraphEmitterSelectLoweringReducer,
    GraphEmitterStoreStoreEliminationReducer, GraphEmitterValueNumberingReducer, GraphEmitterVariableReducer,
    GraphEmitterWasmLoadEliminationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{FrameStateOp, LoadRootRegisterOp, Operation, OperationT, VariableData};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, ne};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, ChangeTrackingSnapshotTableVariableTable_11,
    ChangeTrackingSnapshotTableVariableTable_13, ChangeTrackingSnapshotTableVariableTable_15,
    ChangeTrackingSnapshotTableVariableTable_17, ChangeTrackingSnapshotTableVariableTable_18,
    ChangeTrackingSnapshotTableVariableTable_20, ChangeTrackingSnapshotTableVariableTable_24,
    ChangeTrackingSnapshotTableVariableTable_26, ChangeTrackingSnapshotTableVariableTable_29,
    ChangeTrackingSnapshotTableVariableTable_3, ChangeTrackingSnapshotTableVariableTable_31,
    ChangeTrackingSnapshotTableVariableTable_34, ChangeTrackingSnapshotTableVariableTable_4,
    ChangeTrackingSnapshotTableVariableTable_5, SnapshotTableKeyVariableData, SnapshotTableSnapshot,
    SnapshotTableVariableData,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerBindClosure,
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
    VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
    VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorSnapshotTableSnapshot_2, ZoneVectorVariable};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerVariableReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapBlockIndex;

impl VariableReducer<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        BranchEliminationReducer::<EmitProjectionReducerBranchEliminationReducerGraphVisitor>::bind_2::<
            AssemblerBranchEliminationReducer,
        >(
            this as *mut BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>, new_block
        );
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_3::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<
                BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
            >,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_3::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_3::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_3::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerBranchEliminationReducer::phase_zone(Self::asm::<
                        AssemblerBranchEliminationReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_3::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_3::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_3::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_3::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerBranchEliminationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerBranchEliminationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_3::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerBranchEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerBranchEliminationReducer::output_graph(Self::asm::<AssemblerBranchEliminationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerBranchEliminationReducer::output_graph(Self::asm::<AssemblerBranchEliminationReducer>(
                        this,
                    )),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerBranchEliminationReducer::phase_zone(Self::asm::<
                    AssemblerBranchEliminationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerBranchEliminationReducer::phase_zone(Self::asm::<
                    AssemblerBranchEliminationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerBranchEliminationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>::bind_2::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this as *mut BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>, new_block);
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(&raw mut (*this).predecessors, Block::predecessor_count(new_block) as usize);
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(&raw mut (*this).block_to_snapshot_mapping.base, Block::index(pred));
            ZoneVectorSnapshotTableSnapshot_2::push_back(&raw mut (*this).predecessors, OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot));
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors), ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors));
        let merge_variables = VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerBranchEliminationReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), *inputs.index(0))) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this, inputs)
        } else { OpIndex::invalid() }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(SmallVector<*const FrameStateOp, 32>, frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6());
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(frame_states, Operation::cast::<FrameStateOp>(Graph::get_mut(AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), idx)));
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerBranchEliminationReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back_move(&raw mut indices_to_merge, &mut FrameStateOp::parent_frame_state(frame_state).base);
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same && FrameStateOp::parent_frame_state(first_frame).base.eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerBranchEliminationReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back(&raw mut indices_to_merge, &FrameStateOp::state_value(frame_state, i as usize));
                all_inputs_are_the_same = all_inputs_are_the_same && FrameStateOp::state_value(first_frame, i as usize).eq(FrameStateOp::state_value(frame_state, i as usize));
            }
            if all_inputs_are_the_same {
                // This input does not need to be merged, since its identical for all of
                // the frame states.
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::state_value(first_frame, i as usize));
            } else {
                let rep = FrameStateOp::state_value_rep(first_frame, i as usize);
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables =
            VariableReducerBindClosure::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_4::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_4::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_4::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_4::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerDeadCodeEliminationReducer::phase_zone(Self::asm::<
                        AssemblerDeadCodeEliminationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_4::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_4::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_4::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_4::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerDeadCodeEliminationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_4::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerDeadCodeEliminationReducer::output_graph(Self::asm::<AssemblerDeadCodeEliminationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerDeadCodeEliminationReducer::output_graph(
                        Self::asm::<AssemblerDeadCodeEliminationReducer>(this),
                    ),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerDeadCodeEliminationReducer::phase_zone(Self::asm::<
                    AssemblerDeadCodeEliminationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerDeadCodeEliminationReducer::phase_zone(Self::asm::<
                    AssemblerDeadCodeEliminationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_5::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<
                DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
            >,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_5::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_5::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_5::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerDuplicationOptimizationReducer::phase_zone(Self::asm::<
                        AssemblerDuplicationOptimizationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_5::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_5::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_5::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_5::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDuplicationOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerDuplicationOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_5::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerDuplicationOptimizationReducer::output_graph(
                Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
            ),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerDuplicationOptimizationReducer::output_graph(Self::asm::<
                        AssemblerDuplicationOptimizationReducer,
                    >(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerDuplicationOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerDuplicationOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducerVariableReducer> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<EmitProjectionReducerVariableReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_11::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerVariableReducer>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_11::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_11::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_11::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerVariableReducer::phase_zone(
                        Self::asm::<AssemblerVariableReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_11::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_11::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_11::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_11::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterVariableReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerVariableReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerVariableReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_11::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerVariableReducer::output_graph(Self::asm::<AssemblerVariableReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerVariableReducer::output_graph(Self::asm::<AssemblerVariableReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerVariableReducer::phase_zone(
                    Self::asm::<AssemblerVariableReducer>(this),
                ));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerVariableReducer::phase_zone(
                    Self::asm::<AssemblerVariableReducer>(this),
                ));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerVariableReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerValueNumberingReducer::bind(
            this as *mut ValueNumberingReducerValueNumberingReducer,
            new_block,
        );
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables =
            VariableReducerBindClosure::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_13::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_13::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_13::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_13::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerValueNumberingReducer::phase_zone(Self::asm::<
                        AssemblerValueNumberingReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_13::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_13::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_13::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_13::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterValueNumberingReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerValueNumberingReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterValueNumberingReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerValueNumberingReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_13::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterValueNumberingReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerValueNumberingReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterValueNumberingReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerValueNumberingReducer::output_graph(Self::asm::<AssemblerValueNumberingReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerValueNumberingReducer::output_graph(Self::asm::<AssemblerValueNumberingReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerValueNumberingReducer::phase_zone(Self::asm::<
                    AssemblerValueNumberingReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerValueNumberingReducer::phase_zone(Self::asm::<
                    AssemblerValueNumberingReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterValueNumberingReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerValueNumberingReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterValueNumberingReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl
    VariableReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >
{
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
            >,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_15::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
                >,
            >,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_15::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_15::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_15::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerInstructionSelectionNormalizationReducerGraphVisitor::phase_zone(
                        Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_15::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_15::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_15::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_15::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_15::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>::phi_op_index(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerInstructionSelectionNormalizationReducerGraphVisitor::output_graph(Self::asm::<
                AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerInstructionSelectionNormalizationReducerGraphVisitor::output_graph(Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
                    >(
                        this
                    )),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerInstructionSelectionNormalizationReducerGraphVisitor::phase_zone(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                ));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerInstructionSelectionNormalizationReducerGraphVisitor::phase_zone(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                ));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>::frame_state(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_17::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_17::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_17::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_17::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLateLoadEliminationReducer::phase_zone(Self::asm::<
                        AssemblerLateLoadEliminationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_17::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_17::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_17::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_17::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLateLoadEliminationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_17::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLateLoadEliminationReducer::output_graph(Self::asm::<AssemblerLateLoadEliminationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerLateLoadEliminationReducer::output_graph(
                        Self::asm::<AssemblerLateLoadEliminationReducer>(this),
                    ),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLateLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerLateLoadEliminationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLateLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerLateLoadEliminationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_18::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<
                LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
            >,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_18::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_18::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_18::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLoadStoreSimplificationReducer::phase_zone(Self::asm::<
                        AssemblerLoadStoreSimplificationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_18::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_18::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_18::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_18::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoadStoreSimplificationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_18::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoadStoreSimplificationReducer::output_graph(
                Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
            ),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerLoadStoreSimplificationReducer::output_graph(Self::asm::<
                        AssemblerLoadStoreSimplificationReducer,
                    >(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoadStoreSimplificationReducer::phase_zone(Self::asm::<
                    AssemblerLoadStoreSimplificationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoadStoreSimplificationReducer::phase_zone(Self::asm::<
                    AssemblerLoadStoreSimplificationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<LoopPeelingReducerAssembler> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<LoopPeelingReducerAssembler> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_20::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LoopPeelingReducerAssembler>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_20::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_20::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_20::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLoopPeelingReducer::phase_zone(Self::asm::<
                        AssemblerLoopPeelingReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_20::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_20::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_20::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_20::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoopPeelingReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoopPeelingReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_20::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerLoopPeelingReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoopPeelingReducer::output_graph(Self::asm::<AssemblerLoopPeelingReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerLoopPeelingReducer::output_graph(Self::asm::<AssemblerLoopPeelingReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopPeelingReducer::phase_zone(Self::asm::<
                    AssemblerLoopPeelingReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopPeelingReducer::phase_zone(Self::asm::<
                    AssemblerLoopPeelingReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLoopPeelingReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables =
            VariableReducerBindClosure::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_24::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_24::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_24::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_24::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerMachineLoweringReducer::phase_zone(Self::asm::<
                        AssemblerMachineLoweringReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_24::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_24::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_24::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_24::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineLoweringReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerMachineLoweringReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineLoweringReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerMachineLoweringReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_24::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineLoweringReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerMachineLoweringReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineLoweringReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerMachineLoweringReducer::output_graph(Self::asm::<AssemblerMachineLoweringReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerMachineLoweringReducer::output_graph(Self::asm::<AssemblerMachineLoweringReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineLoweringReducer::phase_zone(Self::asm::<
                    AssemblerMachineLoweringReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineLoweringReducer::phase_zone(Self::asm::<
                    AssemblerMachineLoweringReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineLoweringReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerMachineLoweringReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineLoweringReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables =
            VariableReducerBindClosure::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_26::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_26::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_26::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_26::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerMachineOptimizationReducer::phase_zone(Self::asm::<
                        AssemblerMachineOptimizationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_26::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_26::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_26::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_26::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerMachineOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerMachineOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_26::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerMachineOptimizationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerMachineOptimizationReducer::output_graph(
                        Self::asm::<AssemblerMachineOptimizationReducer>(this),
                    ),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerMachineOptimizationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerMachineOptimizationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerMachineOptimizationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables =
            VariableReducerBindClosure::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_29::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_29::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_29::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_29::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerSelectLoweringReducer::phase_zone(Self::asm::<
                        AssemblerSelectLoweringReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_29::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_29::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_29::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_29::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterSelectLoweringReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerSelectLoweringReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_29::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerSelectLoweringReducer::output_graph(Self::asm::<AssemblerSelectLoweringReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerSelectLoweringReducer::output_graph(Self::asm::<AssemblerSelectLoweringReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerSelectLoweringReducer::phase_zone(Self::asm::<
                    AssemblerSelectLoweringReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerSelectLoweringReducer::phase_zone(Self::asm::<
                    AssemblerSelectLoweringReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_31::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_31::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_31::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_31::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerStoreStoreEliminationReducer::phase_zone(Self::asm::<
                        AssemblerStoreStoreEliminationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_31::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_31::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_31::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_31::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterStoreStoreEliminationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerStoreStoreEliminationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_31::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerStoreStoreEliminationReducer::output_graph(Self::asm::<AssemblerStoreStoreEliminationReducer>(
                this,
            )),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerStoreStoreEliminationReducer::output_graph(Self::asm::<
                        AssemblerStoreStoreEliminationReducer,
                    >(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerStoreStoreEliminationReducer::phase_zone(Self::asm::<
                    AssemblerStoreStoreEliminationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerStoreStoreEliminationReducer::phase_zone(Self::asm::<
                    AssemblerStoreStoreEliminationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        Self::seal_and_save_variable_snapshot(this);
        ZoneVectorSnapshotTableSnapshot_2::clear(&raw mut (*this).predecessors);
        ZoneVectorSnapshotTableSnapshot_2::reserve(
            &raw mut (*this).predecessors,
            Block::predecessor_count(new_block) as usize,
        );
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVectorSnapshotTableSnapshot_2::push_back(
                &raw mut (*this).predecessors,
                OptionalSnapshotTableSnapshot::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<OpIndex, VariableData>, 0>(
            ZoneVectorSnapshotTableSnapshot_2::begin(&raw mut (*this).predecessors),
            ZoneVectorSnapshotTableSnapshot_2::end(&raw mut (*this).predecessors),
        );
        let merge_variables = VariableReducerBindClosure::<
            WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
        > {
            this_: this,
        };
        ChangeTrackingSnapshotTableVariableTable_34::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<
                WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
            >,
        >(
            &raw mut (*this).table.base,
            vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_variables,
        );
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSetVariable_34::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_34::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_34::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerWasmLoadEliminationReducer::phase_zone(Self::asm::<
                        AssemblerWasmLoadEliminationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_34::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_34::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_34::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_34::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerWasmLoadEliminationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_34::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(
                    RawHashMapBlockIndex::index(
                        &raw mut (*this).loop_pending_phis.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmLoadEliminationReducer::output_graph(Self::asm::<AssemblerWasmLoadEliminationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerWasmLoadEliminationReducer::output_graph(
                        Self::asm::<AssemblerWasmLoadEliminationReducer>(this),
                    ),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerWasmLoadEliminationReducer,
                >(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back_move(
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerWasmLoadEliminationReducer,
                >(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                <SmallVector<*const FrameStateOp, 32>>::begin(frame_states),
                <SmallVector<*const FrameStateOp, 32>>::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::push_back(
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducerBindClosure<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerBranchEliminationReducer::output_graph(VariableReducer::<
                    BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
                >::asm::<AssemblerBranchEliminationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>::asm::<AssemblerBranchEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this: *const Self, mut var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>((*this).this_)), idx)) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::load_root_register(&raw mut (*VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>);
            }
        }
        VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerDeadCodeEliminationReducer::output_graph(VariableReducer::<
                    DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>,
                >::asm::<AssemblerDeadCodeEliminationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::asm::<AssemblerDeadCodeEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerDuplicationOptimizationReducer::output_graph(VariableReducer::<
                    DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
                >::asm::<AssemblerDuplicationOptimizationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>::load_root_register(&raw mut (*VariableReducer::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::asm::<AssemblerDuplicationOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDuplicationOptimizationReducer>>);
            }
        }
        VariableReducer::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerVariableReducer> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerVariableReducer::output_graph(VariableReducer::<EmitProjectionReducerVariableReducer>::asm::<
                    AssemblerVariableReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<EmitProjectionReducerVariableReducer>::asm::<AssemblerVariableReducer>(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                );
            }
        }
        VariableReducer::<EmitProjectionReducerVariableReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerValueNumberingReducer::output_graph(VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>,
                >::asm::<AssemblerValueNumberingReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterValueNumberingReducer>>::load_root_register(&raw mut (*VariableReducer::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>::asm::<AssemblerValueNumberingReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterValueNumberingReducer>>);
            }
        }
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl
    VariableReducerBindClosure<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >
{
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerInstructionSelectionNormalizationReducerGraphVisitor::output_graph(VariableReducer::<
                    InstructionSelectionNormalizationReducer<
                        EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
                    >,
                >::asm::<
                    AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>,
                >::load_root_register(
                    &raw mut (*VariableReducer::<
                        InstructionSelectionNormalizationReducer<
                            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
                        >,
                    >::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                        (*this).this_
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>,
                        >,
                );
            }
        }
        VariableReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerLateLoadEliminationReducer::output_graph(VariableReducer::<
                    LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
                >::asm::<AssemblerLateLoadEliminationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::asm::<AssemblerLateLoadEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl
    VariableReducerBindClosure<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerLoadStoreSimplificationReducer::output_graph(VariableReducer::<
                    LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
                >::asm::<AssemblerLoadStoreSimplificationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>::asm::<AssemblerLoadStoreSimplificationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LoopPeelingReducerAssembler> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerLoopPeelingReducer::output_graph(VariableReducer::<LoopPeelingReducerAssembler>::asm::<
                    AssemblerLoopPeelingReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<LoopPeelingReducerAssembler>::asm::<AssemblerLoopPeelingReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerGraphVisitor>>);
            }
        }
        VariableReducer::<LoopPeelingReducerAssembler>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerMachineLoweringReducer::output_graph(VariableReducer::<
                    MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>,
                >::asm::<AssemblerMachineLoweringReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineLoweringReducer>>::load_root_register(&raw mut (*VariableReducer::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>::asm::<AssemblerMachineLoweringReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineLoweringReducer>>);
            }
        }
        VariableReducer::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerMachineOptimizationReducer::output_graph(VariableReducer::<
                    MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                >::asm::<AssemblerMachineOptimizationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>::asm::<AssemblerMachineOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerSelectLoweringReducer::output_graph(VariableReducer::<
                    SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>,
                >::asm::<AssemblerSelectLoweringReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::load_root_register(&raw mut (*VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::asm::<AssemblerSelectLoweringReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>);
            }
        }
        VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerStoreStoreEliminationReducer::output_graph(VariableReducer::<
                    StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
                >::asm::<AssemblerStoreStoreEliminationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>::load_root_register(&raw mut (*VariableReducer::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::asm::<AssemblerStoreStoreEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterStoreStoreEliminationReducer>>);
            }
        }
        VariableReducer::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl
    VariableReducerBindClosure<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                AssemblerWasmLoadEliminationReducer::output_graph(VariableReducer::<
                    WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
                >::asm::<AssemblerWasmLoadEliminationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>::load_root_register(&raw mut (*VariableReducer::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::asm::<AssemblerWasmLoadEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerGraphVisitor>>);
            }
        }
        VariableReducer::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}
