// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalVariable, optional_3};
use crate::lib::utility::pair;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list, vector_of_vector};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableSnapshot, Variable};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne,
};
use rt::{Place as _, Ptr, Text as _};

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>::construct(
            self,
        );
        self.table.construct(self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerBytecodeHandlerReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        self.seal_and_save_variable_snapshot();
        self.predecessors.clear();
        self.predecessors.reserve(new_block.predecessor_count() as usize);
        let range = new_block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let pred_snapshot = *self.block_to_snapshot_mapping.index(pred.index());
            // DCHECK(pred_snapshot.has_value());
            self.predecessors.push_back_copy(pred_snapshot.value_mut());
            begin.inc();
        }
        reverse(self.predecessors.begin_mut(), self.predecessors.end_mut());
        let merge_variables = move |var: Variable, predecessors: Vector<OpIndex>| -> OpIndex {
            for idx in rt::values(predecessors.begin(), predecessors.end()) {
                if !idx.valid() {
                    // If any of the predecessors' value is Invalid, then we shouldn't
                    // merge {var}.
                    return OpIndex::invalid();
                } else if self
                    .asm::<AssemblerBytecodeHandlerReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerBytecodeHandlerReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBytecodeHandlerReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = self.table.active_loop_variables.begin();
            let active_loop_variables_end = self.table.active_loop_variables.end();
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBytecodeHandlerReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBytecodeHandlerReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler(var, pending_loop_phi.base);
                    pending_phis.push_back(Ptr::to(&mut pair::with_u1_any(var, pending_loop_phi)));
                    begin_2.inc();
                }
                raw_hash_map::<RawHashSetVariable>::index::<
                    BlockIndex,
                    OptionalVariable,
                    BlockIndex,
                    RawHashSetIteratorBlockIndex,
                    BlockIndex,
                >(&self.loop_pending_phis, Ptr::to(&mut new_block.index()))
                .emplace_with_arg::<Ptr<ZoneVector<pair<Variable, OpIndex>>>, ZoneVector<pair<Variable, OpIndex>>, ()>(
                    pending_phis.p(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> {
        let result = V::<None_>::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_goto_3(
                self,
                destination,
                is_backedge,
            ),
        );
        if !destination.is_bound() {
            return result;
        }
        // For loops, we have to "fix" the PendingLoopPhis (= replace them with
        // regular loop phis).
        // DCHECK(destination->is_loop());
        // DCHECK_EQ(destination->predecessor_count(), 2);
        let it = RawHashSetVariable::find_mut::<BlockIndex, map_slot_type<BlockIndex, OptionalVariable>, ()>(
            &self.loop_pending_phis,
            Ptr::to(&mut destination.index()),
        );
        if ne(
            it.p(),
            Ptr::to(&mut RawHashSetVariable::end_mut::<map_slot_type<BlockIndex, OptionalVariable>>(
                &self.loop_pending_phis,
            )),
        ) {
            let range = it.arrow().second.value_mut();
            for at_1 in rt::each(range.begin_mut(), range.end_mut()) {
                let pair { first: var, second: pending_phi_idx } = *at_1;
                let pending_phi =
                    (*self.asm::<AssemblerBytecodeHandlerReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerBytecodeHandlerReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn set_variable_assembler(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerBytecodeHandlerReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerBytecodeHandlerReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBytecodeHandlerReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerBytecodeHandlerReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler(&self, frame_states_indices: Vector<OpIndex>) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerBytecodeHandlerReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state =
                    self.merge_frame_state_assembler(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBytecodeHandlerReducer>().phase_zone());
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back_copy(Ptr::to(&mut frame_state.state_value(i as usize)));
                all_inputs_are_the_same = all_inputs_are_the_same
                    && first_frame.state_value(i as usize).eq(frame_state.state_value(i as usize));
            }
            if all_inputs_are_the_same {
                // This input does not need to be merged, since its identical for all of
                // the frame states.
                new_inputs.push_back(first_frame.state_value(i as usize));
            } else {
                let rep = first_frame.state_value_rep(i as usize);
                let new_input = self.merge_op_indices_assembler(vector_of(indices_to_merge.p()).to_vector(), rep.base);
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerBytecodeHandlerReducer>(),
            AssemblerData,
            AssemblerOpInterfaceBytecodeHandlerReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}
