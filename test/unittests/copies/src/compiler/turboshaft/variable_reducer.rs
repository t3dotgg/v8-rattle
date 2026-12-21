// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalVariable, optional_3};
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::{
    IntrusiveSetVariable, IntrusiveSetVariable_11, IntrusiveSetVariable_13, IntrusiveSetVariable_14,
    IntrusiveSetVariable_17, IntrusiveSetVariable_18, IntrusiveSetVariable_19, IntrusiveSetVariable_2,
    IntrusiveSetVariable_3, IntrusiveSetVariable_5, IntrusiveSetVariable_7, IntrusiveSetVariable_8,
    IntrusiveSetVariable_9,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list, vector_of_vector};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
    AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceStoreStoreEliminationReducer,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableOpIndexVariableData, SnapshotTableSnapshot, Variable};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerVariableReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne,
};
use rt::{Place as _, Ptr, Text as _};

impl
    VariableReducer<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_branch_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerBranchEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerBranchEliminationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerBranchEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerBranchEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerBranchEliminationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BranchEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>::bind(self, new_block);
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
                    .asm::<AssemblerBranchEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_branch_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerBranchEliminationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_branch_elimination_reducer(var, pending_loop_phi.base);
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
        let result = BranchEliminationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
        >::reduce_goto(self, destination, is_backedge);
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
                    (*self.asm::<AssemblerBranchEliminationReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerBranchEliminationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerBranchEliminationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_branch_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerBranchEliminationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_branch_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerBranchEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_branch_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_branch_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerBranchEliminationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBranchEliminationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_branch_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBranchEliminationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_branch_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerBranchEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceBranchEliminationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_stack_bottom_branch_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BranchEliminationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >::bind(self, new_block);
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
                    .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_branch_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_2::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_2::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_2::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_2::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_stack_bottom_branch_elimination_reducer(var, pending_loop_phi.base);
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
        let result = BranchEliminationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >::reduce_goto(self, destination, is_backedge);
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
                    (*self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self
            .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
            .input_graph()
            .max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_stack_bottom_branch_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_branch_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_branch_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_branch_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self
                    .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx))
                .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
            );
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_branch_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().phase_zone(),
            );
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
                let new_input = self.merge_op_indices_stack_bottom_branch_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_dead_code_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerDeadCodeEliminationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerDeadCodeEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_dead_code_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_3::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_3::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_3::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_3::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_dead_code_elimination_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >::reduce_goto_dead_code_elimination_reducer(
            self, destination, is_backedge
        ));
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
                let pending_phi = (*self.asm::<AssemblerDeadCodeEliminationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerDeadCodeEliminationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerDeadCodeEliminationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_dead_code_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerDeadCodeEliminationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_dead_code_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerDeadCodeEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_dead_code_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_dead_code_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerDeadCodeEliminationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_dead_code_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDeadCodeEliminationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_dead_code_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerDeadCodeEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_duplication_optimization_reducer(&self) {
        RequiredOptimizationReducer::<
            DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerDuplicationOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerDuplicationOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDuplicationOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_duplication_optimization_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_5::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_5::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_5::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_5::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerDuplicationOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDuplicationOptimizationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_duplication_optimization_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceDuplicationOptimizationReducer,
        >::reduce_goto_2(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerDuplicationOptimizationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerDuplicationOptimizationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerDuplicationOptimizationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_duplication_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerDuplicationOptimizationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_duplication_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerDuplicationOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDuplicationOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerDuplicationOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_duplication_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_duplication_optimization_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerDuplicationOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_duplication_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDuplicationOptimizationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_duplication_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerDuplicationOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDuplicationOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::construct(self);
        self.table.construct(self.asm::<AssemblerVariableReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerVariableReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerVariableReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerVariableReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerVariableReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerVariableReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerVariableReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceVariableReducer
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
                let mut pending_phis =
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerVariableReducer>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerVariableReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceVariableReducer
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
            UniformReducerAdapter::<AssemblerOpInterfaceVariableReducer>::reduce_goto_2(self, destination, is_backedge),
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
                    (*self.asm::<AssemblerVariableReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerVariableReducer>().output_graph().replace(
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
        if self.asm::<AssemblerVariableReducer>().generating_unreachable_operations() {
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
            rt::base_after!(self.asm::<AssemblerVariableReducer>(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerVariableReducer>()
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
                (*self.asm::<AssemblerVariableReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerVariableReducer>().phase_zone());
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
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerVariableReducer>().phase_zone());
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
        rt::base_after!(self.asm::<AssemblerVariableReducer>(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .frame_state(
                vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
                first_frame.inlined,
                first_frame.data,
            )
            .base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>> {
    #[inline]
    pub unsafe fn construct_assembler_emit_projection_reducer(&self) {
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerValueNumberingReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerValueNumberingReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerValueNumberingReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerValueNumberingReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerValueNumberingReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceValueNumberingReducer>::bind(self, new_block);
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
                    .asm::<AssemblerValueNumberingReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceValueNumberingReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_emit_projection_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_7::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_7::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerValueNumberingReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_7::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_7::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceValueNumberingReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_emit_projection_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>,
        >::reduce_goto_2(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerValueNumberingReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerValueNumberingReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerValueNumberingReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_emit_projection_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerValueNumberingReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_emit_projection_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerValueNumberingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceValueNumberingReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerValueNumberingReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_emit_projection_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_emit_projection_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerValueNumberingReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerValueNumberingReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self
                    .merge_frame_state_assembler_emit_projection_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerValueNumberingReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_emit_projection_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerValueNumberingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceValueNumberingReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_instruction_selection_normalization_reducer(&self) {
        RequiredOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(), 0);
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
                    .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                        AssemblerData,
                        AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_instruction_selection_normalization_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_8::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_8::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_8::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_8::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                            AssemblerData,
                            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_instruction_selection_normalization_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self
            .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
            .input_graph()
            .max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_instruction_selection_normalization_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_instruction_selection_normalization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                AssemblerData,
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_instruction_selection_normalization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_instruction_selection_normalization_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self
                    .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                    .output_graph()
                    .get_mut(idx))
                .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(),
            );
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self
                    .merge_frame_state_assembler_instruction_selection_normalization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().phase_zone(),
            );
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
                let new_input = self.merge_op_indices_assembler_instruction_selection_normalization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
            AssemblerData,
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_late_load_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            LateLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLateLoadEliminationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerLateLoadEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_late_load_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_9::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_9::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_9::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_9::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_late_load_elimination_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerLateLoadEliminationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLateLoadEliminationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerLateLoadEliminationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_late_load_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLateLoadEliminationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_late_load_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLateLoadEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLateLoadEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_late_load_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_late_load_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerLateLoadEliminationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_late_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLateLoadEliminationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_late_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLateLoadEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_load_store_simplification_reducer(&self) {
        RequiredOptimizationReducer::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoadStoreSimplificationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerLoadStoreSimplificationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_load_store_simplification_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_11::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_11::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_11::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_11::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_load_store_simplification_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerLoadStoreSimplificationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoadStoreSimplificationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerLoadStoreSimplificationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_load_store_simplification_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLoadStoreSimplificationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_load_store_simplification_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoadStoreSimplificationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_load_store_simplification_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_load_store_simplification_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerLoadStoreSimplificationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_load_store_simplification_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoadStoreSimplificationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_load_store_simplification_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoadStoreSimplificationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LoopPeelingReducerAssembler> {
    #[inline]
    pub unsafe fn construct_assembler_loop_peeling_reducer(&self) {
        RequiredOptimizationReducer::<LoopPeelingReducerAssembler>::construct(self);
        self.table.construct(self.asm::<AssemblerLoopPeelingReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoopPeelingReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoopPeelingReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoopPeelingReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerLoopPeelingReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerLoopPeelingReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_loop_peeling_reducer(predecessors, var.data().rep)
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
                let mut pending_phis =
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerLoopPeelingReducer>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoopPeelingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopPeelingReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler_loop_peeling_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLoopPeelingReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoopPeelingReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerLoopPeelingReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_loop_peeling_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLoopPeelingReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_loop_peeling_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoopPeelingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopPeelingReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoopPeelingReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_loop_peeling_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_loop_peeling_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerLoopPeelingReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoopPeelingReducer>().phase_zone());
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
                    self.merge_frame_state_assembler_loop_peeling_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoopPeelingReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_loop_peeling_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoopPeelingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopPeelingReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> {
    #[inline]
    pub unsafe fn construct_assembler_machine_lowering_reducer(&self) {
        RequiredOptimizationReducer::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerMachineLoweringReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMachineLoweringReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMachineLoweringReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMachineLoweringReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerMachineLoweringReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerMachineLoweringReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineLoweringReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_machine_lowering_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_13::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_13::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerMachineLoweringReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_13::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_13::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineLoweringReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_machine_lowering_reducer(var, pending_loop_phi.base);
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
            UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_goto_2(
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
                    (*self.asm::<AssemblerMachineLoweringReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMachineLoweringReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerMachineLoweringReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_machine_lowering_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerMachineLoweringReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_machine_lowering_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMachineLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineLoweringReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMachineLoweringReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_machine_lowering_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_machine_lowering_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerMachineLoweringReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMachineLoweringReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self
                    .merge_frame_state_assembler_machine_lowering_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMachineLoweringReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_machine_lowering_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMachineLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineLoweringReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_machine_optimization_reducer(&self) {
        RequiredOptimizationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerMachineOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMachineOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMachineOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMachineOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerMachineOptimizationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_machine_optimization_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_14::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_14::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerMachineOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_14::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_14::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_machine_optimization_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerMachineOptimizationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMachineOptimizationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerMachineOptimizationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_machine_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerMachineOptimizationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_machine_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMachineOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_machine_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_machine_optimization_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerMachineOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMachineOptimizationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_machine_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMachineOptimizationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_machine_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>> {
    #[inline]
    pub unsafe fn construct_assembler_select_lowering_reducer(&self) {
        RequiredOptimizationReducer::<
            SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerSelectLoweringReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerSelectLoweringReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerSelectLoweringReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerSelectLoweringReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerSelectLoweringReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerSelectLoweringReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerSelectLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceSelectLoweringReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_select_lowering_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_17::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_17::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerSelectLoweringReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_17::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_17::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerSelectLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceSelectLoweringReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_select_lowering_reducer(var, pending_loop_phi.base);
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
            UniformReducerAdapter::<AssemblerOpInterfaceSelectLoweringReducer>::reduce_goto_2(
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
                    (*self.asm::<AssemblerSelectLoweringReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerSelectLoweringReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerSelectLoweringReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_select_lowering_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerSelectLoweringReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_select_lowering_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerSelectLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceSelectLoweringReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerSelectLoweringReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_select_lowering_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_select_lowering_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerSelectLoweringReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerSelectLoweringReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self
                    .merge_frame_state_assembler_select_lowering_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerSelectLoweringReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_select_lowering_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerSelectLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceSelectLoweringReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_store_store_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerStoreStoreEliminationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerStoreStoreEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerStoreStoreEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceStoreStoreEliminationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_store_store_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_18::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_18::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_18::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_18::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerStoreStoreEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceStoreStoreEliminationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_store_store_elimination_reducer(var, pending_loop_phi.base);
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
            UniformReducerAdapter::<AssemblerOpInterfaceStoreStoreEliminationReducer>::reduce_goto_2(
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
                let pending_phi = (*self.asm::<AssemblerStoreStoreEliminationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerStoreStoreEliminationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerStoreStoreEliminationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_store_store_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerStoreStoreEliminationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_store_store_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerStoreStoreEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceStoreStoreEliminationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerStoreStoreEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_store_store_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_store_store_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerStoreStoreEliminationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_store_store_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerStoreStoreEliminationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_store_store_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerStoreStoreEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceStoreStoreEliminationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl
    VariableReducer<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct_assembler_wasm_load_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            WasmLoadEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmLoadEliminationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerWasmLoadEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_wasm_load_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_19::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_19::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_19::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_19::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_assembler_wasm_load_elimination_reducer(var, pending_loop_phi.base);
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
        >::reduce_goto_2(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerWasmLoadEliminationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmLoadEliminationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn can_create_n_variables(&self, n: usize) -> bool {
        // Merges with many predecessors combined with many variables can quickly
        // blow up memory since the SnapshotTable needs to create a state whose
        // size can be up to number_of_predecessor*variable_count (note: in
        // practice, it's often not quite variable_count but less since only
        // variables that are live in at least one predecessor are counted). To
        // avoid OOM or otherwise huge memory consumption, we thus stop creating
        // variables (and bail out on optimizations that need variables) when this
        // number becomes too large. I somewhat arbitrarily selected 100K here,
        // which sounds high, but in terms of memory, it's just 100K*8=800KB, which
        // is less than 1MB, which isn't going to amount for much in a function
        // that is probably very large if it managed to reach this limit.
        let max_allowed_merge_state_size: u32 = 100_000;
        let can_create = (self.asm::<AssemblerWasmLoadEliminationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_wasm_load_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmLoadEliminationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_wasm_load_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmLoadEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmLoadEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_wasm_load_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_wasm_load_elimination_reducer(
        &self,
        frame_states_indices: Vector<OpIndex>,
    ) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerWasmLoadEliminationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_assembler_wasm_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmLoadEliminationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_wasm_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmLoadEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}
