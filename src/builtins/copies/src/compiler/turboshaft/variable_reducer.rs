// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::functional::equal_to;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{OptionalMoveBaseVariablePairZoneVector, OptionalSnapshotTableSnapshot, optional_2};
use crate::lib::utility::{PairBlockIndex, pair};
use crate::src::base::intrusive_set::{IntrusiveSetIteratorVariable_6, IntrusiveSetVariable_6};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list, vector_of_op_index};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerBytecodeHandlerReducer, GraphEmitterBytecodeHandlerReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, ne};
use crate::src::compiler::turboshaft::sidetable::GrowingSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTableVariableTable_6, SnapshotTableKeyVariableData, SnapshotTableSnapshot,
    SnapshotTableVariableData,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducerBindClosure};
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorSnapshotTableSnapshot_2, ZoneVectorVariable};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, FlatHashMapPolicyVariable};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeVariable;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapBlockIndex;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBlockIndex, RawHashSetIteratorBlockIndex, ne_4,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl VariableReducer<EmitProjectionReducerBytecodeHandlerReducer> {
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
        let merge_variables = VariableReducerBindClosure::<EmitProjectionReducerBytecodeHandlerReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_6::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerBytecodeHandlerReducer>,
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
                IntrusiveSetVariable_6::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_6::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_6::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerBytecodeHandlerReducer::phase_zone(Self::asm::<
                        AssemblerBytecodeHandlerReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_6::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_6::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_6::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_6::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerBytecodeHandlerReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerBytecodeHandlerReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_6::inc(&raw mut begin_2);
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
    pub unsafe fn reduce_goto_6(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        let result = V::<None_>::from_op_index(UniformReducerAdapterBytecodeHandlerReducer::reduce_goto_4(
            this as *mut UniformReducerAdapterBytecodeHandlerReducer,
            destination,
            is_backedge,
        ));
        if !Block::is_bound(destination) {
            return result;
        }
        // For loops, we have to "fix" the PendingLoopPhis (= replace them with
        // regular loop phis).
        let it = RawHashSetBlockIndex::find::<BlockIndex, MapSlotTypeVariable, FlatHashMapPolicyBase>(
            &raw mut (*this).loop_pending_phis.base.base.base,
            &Block::index(destination),
        );
        if ne_4::<FlatHashMapPolicyVariable, Hash<BlockIndex>, equal_to<BlockIndex>, PairBlockIndex, MapSlotTypeVariable>(
            &raw const it,
            &RawHashSetBlockIndex::end::<MapSlotTypeVariable>(&raw mut (*this).loop_pending_phis.base.base.base),
        ) {
            let range = optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::value_mut(
                &raw mut (*RawHashSetIteratorBlockIndex::arrow(&raw const it)).second,
            );
            for at_1 in rt::each(ZoneVectorVariable::begin(range), ZoneVectorVariable::end(range)) {
                let pair { first: var, second: pending_phi_idx } = *at_1;
                let pending_phi = Operation::cast_const::<PendingLoopPhiOp>(AssemblerBytecodeHandlerReducer::get(
                    Self::asm::<AssemblerBytecodeHandlerReducer>(this),
                    pending_phi_idx,
                ));
                Graph::replace::<RegisterRepresentation>(
                    AssemblerBytecodeHandlerReducer::output_graph(Self::asm::<AssemblerBytecodeHandlerReducer>(this)),
                    pending_phi_idx,
                    vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                        __begin: &[PendingLoopPhiOp::first(pending_phi), Self::get_variable(this, var)]
                            as *const [OpIndex; 2] as *const OpIndex,
                        __size: 2,
                    }),
                    (*pending_phi).rep,
                );
            }
        }
        result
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerBytecodeHandlerReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerBytecodeHandlerReducer::output_graph(Self::asm::<AssemblerBytecodeHandlerReducer>(this)),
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
                    AssemblerBytecodeHandlerReducer::output_graph(Self::asm::<AssemblerBytecodeHandlerReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerBytecodeHandlerReducer::phase_zone(Self::asm::<
                    AssemblerBytecodeHandlerReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerBytecodeHandlerReducer::phase_zone(Self::asm::<
                    AssemblerBytecodeHandlerReducer,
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerBytecodeHandlerReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerBytecodeHandlerReducer> {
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
                AssemblerBytecodeHandlerReducer::output_graph(VariableReducer::<
                    EmitProjectionReducerBytecodeHandlerReducer,
                >::asm::<AssemblerBytecodeHandlerReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::asm::<
                        AssemblerBytecodeHandlerReducer,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                );
            }
        }
        VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}
