// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::imports::cout;
use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalVariable, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::{
    IntrusiveSetIndex, IntrusiveSetVariable_10, IntrusiveSetVariable_12, IntrusiveSetVariable_15,
    IntrusiveSetVariable_16, IntrusiveSetVariable_20, IntrusiveSetVariable_4, IntrusiveSetVariable_6,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list, vector_of_vector};
use crate::src::compiler::turboshaft::{copying_phase, representations};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceGraphVisitorGraphVisitor, AssemblerOpInterfaceGraphVisitorReschedulingReducer,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoopOptimizationReducer, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer, AssemblerOpInterfaceWasmRevecReducer,
    AssemblerOpInterfaceWasmShuffleReducer, AssemblerSimplifiedOptimizationReducer,
    AssemblerTurbolevEarlyLoweringReducer, AssemblerTypedOptimizationsReducer, AssemblerWasmInJSInliningReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, EmitProjectionReducer, SetVariable,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{Bind, ReduceGoto};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducerValueNumberingReducer,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer, LateLoadEliminationReducerMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    LoopStackCheckElisionReducer, LoopStackCheckElisionReducerReducerBase, LoopUnrollingReducer,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer, RequiredOptimizationReducerBranchEliminationReducer,
    RequiredOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
    RequiredOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, SnapshotTableOpIndexVariableData, SnapshotTableSnapshot, Variable,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapVariable, ZoneIntrusiveSet, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceMachineLoweringReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, AssemblerOpInterfaceSelectLoweringReducer,
    AssemblerOpInterfaceStoreStoreEliminationReducer, AssemblerOpInterfaceValueNumberingReducer,
    AssemblerOpInterfaceVariableReducer, AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;

pub trait Construct: Sized {
    unsafe fn construct(&self);
}

// When cloning a Block or duplicating an Operation, we end up with some
// Operations of the old graph mapping to multiple Operations in the new graph.
// When using those Operations in subsequent Operations, we need to know which
// of the new-Operation to use, and, in particular, if a Block has 2
// predecessors that have a mapping for the same old-Operation, we need to
// merge them in a Phi node. All of this is handled by the VariableAssembler.
//
// The typical workflow when working with the VariableAssembler would be:
//    - At some point, you need to introduce a Variable (for instance
//      because you cloned a block or an Operation) and call NewVariable or
//      new_loop_invariant_variable to get a fresh Variable. A loop invariant
//      variable must not need loop phis, that is, not change its value
//      depending on loop iteration while being visible across loop iterations.
//    - You can then Set the new-OpIndex associated with this Variable in the
//      current Block with the Set method.
//    - If you later need to set an OpIndex for this Variable in another Block,
//      call Set again.
//    - At any time, you can call Get to get the new-Operation associated to
//      this Variable. Get will return:
//         * if the current block is dominated by a block who did a Set on the
//           Variable, then the Operation that was Set then.
//         * otherwise, the current block must be dominated by a Merge whose
//           predecessors have all Set this Variable. In that case, the
//           VariableAssembler introduced a Phi in this merge, and will return
//           this Phi.
//
// Note that the VariableAssembler does not do "old-OpIndex => Variable"
// book-keeping: the users of the Variable should do that themselves (which
// is what CopyingPhase does for instance).

/// VariableReducer always adds a RequiredOptimizationReducer, because phis
/// with constant inputs introduced by `VariableReducer` need to be eliminated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer<AfterNext> {
    pub base: RequiredOptimizationReducer<AfterNext>,
    pub table: VariableTable<AfterNext>,
    pub current_block: Ptr<Block>,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional_3<SnapshotTableSnapshot<OpIndex, VariableData>>>,
    pub is_temporary: bool,
    /// Tracks the number of variables that have been created.
    pub variable_count: u32,
    pub too_many_variables_bailouts_count: u32,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<OpIndex, VariableData>>,
    /// Map from loop headers to the pending loop phis in these headers which have
    /// to be patched on backedges.
    pub loop_pending_phis: ZoneAbslFlatHashMapVariable,
}

rt::derives!([AfterNext: Copy] VariableReducer<AfterNext>, base: RequiredOptimizationReducer<AfterNext>);

impl VariableReducer<AssertTypesReducer> {
    #[inline]
    pub unsafe fn construct_graph_emitter_assert_types_reducer(&self) {
        RequiredOptimizationReducer::<AssertTypesReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerAssertTypesReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerAssertTypesReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerAssertTypesReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerAssertTypesReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerAssertTypesReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::bind(self, new_block);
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
                    .asm::<AssemblerAssertTypesReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceAssertTypesReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_assert_types_reducer(predecessors, var.data().rep)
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
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerAssertTypesReducer>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceAssertTypesReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_graph_emitter_assert_types_reducer(var, pending_loop_phi.base);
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
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::reduce_goto_block::<
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
        >(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerAssertTypesReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerAssertTypesReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerAssertTypesReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_graph_emitter_assert_types_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerAssertTypesReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_assert_types_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceAssertTypesReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerAssertTypesReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_assert_types_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_assert_types_reducer(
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
                (*self.asm::<AssemblerAssertTypesReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerAssertTypesReducer>().phase_zone());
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
                    .merge_frame_state_graph_emitter_assert_types_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerAssertTypesReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_graph_emitter_assert_types_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerAssertTypesReducer>(),
            AssemblerData,
            AssemblerOpInterfaceAssertTypesReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<BlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn construct_graph_emitter_block_instrumentation_reducer(&self) {
        RequiredOptimizationReducer::<BlockInstrumentationReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerBlockInstrumentationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BlockInstrumentationReducer::bind(self, new_block);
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
                    .asm::<AssemblerBlockInstrumentationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerBlockInstrumentationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBlockInstrumentationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_block_instrumentation_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBlockInstrumentationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBlockInstrumentationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_graph_emitter_block_instrumentation_reducer(var, pending_loop_phi.base);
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
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_goto_block_instrumentation_reducer(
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
                let pending_phi = (*self.asm::<AssemblerBlockInstrumentationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerBlockInstrumentationReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerBlockInstrumentationReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_graph_emitter_block_instrumentation_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerBlockInstrumentationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_block_instrumentation_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerBlockInstrumentationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBlockInstrumentationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerBlockInstrumentationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_block_instrumentation_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_block_instrumentation_reducer(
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
                (*self.asm::<AssemblerBlockInstrumentationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_graph_emitter_block_instrumentation_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerBlockInstrumentationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_graph_emitter_block_instrumentation_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerBlockInstrumentationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceBlockInstrumentationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> {
    #[inline]
    pub unsafe fn construct_emit_projection_reducer_instruction_selection_normalization_reducer(&self) {
        RequiredOptimizationReducer::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::construct(self);
        self.table.construct(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_emit_projection_reducer_instruction_selection_normalization_reducer(
                predecessors,
                var.data().rep,
            )
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_4::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_4::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_4::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_4::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_emit_projection_reducer_instruction_selection_normalization_reducer(
                        var,
                        pending_loop_phi.base,
                    );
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
            UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer>>::reduce_goto_block::<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >(self, destination, is_backedge),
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
                    (*self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().output_graph().replace(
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
            .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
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
    pub unsafe fn set_variable_emit_projection_reducer_instruction_selection_normalization_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_emit_projection_reducer_instruction_selection_normalization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_emit_projection_reducer_instruction_selection_normalization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_emit_projection_reducer_instruction_selection_normalization_reducer(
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
                    .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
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
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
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
                    .merge_frame_state_emit_projection_reducer_instruction_selection_normalization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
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
                let new_input = self
                    .merge_op_indices_emit_projection_reducer_instruction_selection_normalization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                        rep.base,
                    );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>>::construct(
            self,
        );
        self.table.construct(self.asm::<AssemblerGraphVisitor>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerGraphVisitor>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerGraphVisitor>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerGraphVisitor>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerGraphVisitor>().phase_zone(), 0);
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
                    .asm::<AssemblerGraphVisitor>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerGraphVisitor>(),
                        AssemblerData,
                        AssemblerOpInterfaceGraphVisitorGraphVisitor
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
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerGraphVisitor>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerGraphVisitor>(),
                            AssemblerData,
                            AssemblerOpInterfaceGraphVisitorGraphVisitor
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
            UniformReducerAdapter::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_goto(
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
                    (*self.asm::<AssemblerGraphVisitor>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerGraphVisitor>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerGraphVisitor>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerGraphVisitor>().generating_unreachable_operations() {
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
                self.asm::<AssemblerGraphVisitor>(),
                AssemblerData,
                AssemblerOpInterfaceGraphVisitorGraphVisitor
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerGraphVisitor>()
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
                (*self.asm::<AssemblerGraphVisitor>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerGraphVisitor>().phase_zone());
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
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerGraphVisitor>().phase_zone());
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
            self.asm::<AssemblerGraphVisitor>(),
            AssemblerData,
            AssemblerOpInterfaceGraphVisitorGraphVisitor
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::construct(self);
        self.table.construct(self.asm::<AssemblerGraphVisitor_2>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerGraphVisitor_2>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerGraphVisitor_2>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerGraphVisitor_2>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerGraphVisitor_2>().phase_zone(), 0);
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
                    .asm::<AssemblerGraphVisitor_2>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerGraphVisitor_2>(),
                        AssemblerData,
                        AssemblerOpInterfaceGraphVisitorReschedulingReducer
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
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerGraphVisitor_2>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerGraphVisitor_2>(),
                            AssemblerData,
                            AssemblerOpInterfaceGraphVisitorReschedulingReducer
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerGraphVisitor_2>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerGraphVisitor_2>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerGraphVisitor_2>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerGraphVisitor_2>().generating_unreachable_operations() {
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
                self.asm::<AssemblerGraphVisitor_2>(),
                AssemblerData,
                AssemblerOpInterfaceGraphVisitorReschedulingReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerGraphVisitor_2>()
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
                (*self.asm::<AssemblerGraphVisitor_2>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerGraphVisitor_2>().phase_zone());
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
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerGraphVisitor_2>().phase_zone());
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
            self.asm::<AssemblerGraphVisitor_2>(),
            AssemblerData,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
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
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().output_graph().replace(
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
        if self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().generating_unreachable_operations()
        {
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
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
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
                (*self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(),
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
                let merged_parent_frame_state =
                    self.merge_frame_state_assembler(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_assembler(vector_of(indices_to_merge.p()).to_vector(), rep.base);
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> {
    #[inline]
    pub unsafe fn construct_assembler(&self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::construct(self);
        self.table.construct(self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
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
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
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
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().output_graph().replace(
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
        if self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().generating_unreachable_operations() {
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
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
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
                (*self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone());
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
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerDataViewLoweringReducerVariableReducer>().phase_zone());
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
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>> {
    #[inline]
    pub unsafe fn construct_assembler_emit_projection_reducer(&self) {
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerSimplifiedOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceSimplifiedOptimizationReducer>::bind(self, new_block);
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
                    .asm::<AssemblerSimplifiedOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceSimplifiedOptimizationReducer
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
            let active_loop_variables_begin = IntrusiveSetVariable_6::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_6::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_6::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_6::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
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
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerSimplifiedOptimizationReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerSimplifiedOptimizationReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn set_variable_assembler_emit_projection_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerSimplifiedOptimizationReducer>().generating_unreachable_operations() {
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
                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceSimplifiedOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerSimplifiedOptimizationReducer>()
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
                (*self.asm::<AssemblerSimplifiedOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone());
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
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerSimplifiedOptimizationReducer>().phase_zone());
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
            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceSimplifiedOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<IfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn construct_assembler_op_interface_machine_optimization_reducer(&self) {
        RequiredOptimizationReducer::<IfElseCascadeToSwitchReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>::bind(self, new_block);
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
                    .asm::<AssemblerIfElseCascadeToSwitchReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_op_interface_machine_optimization_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler_op_interface_machine_optimization_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerIfElseCascadeToSwitchReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerIfElseCascadeToSwitchReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerIfElseCascadeToSwitchReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_op_interface_machine_optimization_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerIfElseCascadeToSwitchReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_op_interface_machine_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                AssemblerData,
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerIfElseCascadeToSwitchReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_op_interface_machine_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_op_interface_machine_optimization_reducer(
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
                (*self.asm::<AssemblerIfElseCascadeToSwitchReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone());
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
                    .merge_frame_state_assembler_op_interface_machine_optimization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_op_interface_machine_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
            AssemblerData,
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

pub type VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer = VariableReducer<
    LateEscapeAnalysisReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

impl VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer {
    #[inline]
    pub unsafe fn construct_graph_emitter_late_escape_analysis_reducer(&self) {
        RequiredOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::construct(self);
        self.table.construct(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_late_escape_analysis_reducer(predecessors, var.data().rep)
        };
        <ChangeTrackingSnapshotTable<VariableTableMachineOptimizationReducerLateEscapeAnalysisReducer, OpIndex>>::start_new_snapshot_with_merge_fun(&self.table, vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = self.table.active_loop_variables.begin();
            let active_loop_variables_end = self.table.active_loop_variables.end();
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_graph_emitter_late_escape_analysis_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().output_graph().replace(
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
        let can_create =
            (self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().input_graph().max_merge_pred_count()
                as usize)
                .wrapping_mul((self.variable_count as usize).wrapping_add(n))
                < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_graph_emitter_late_escape_analysis_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().generating_unreachable_operations() {
            return;
        }
        <ChangeTrackingSnapshotTable<VariableTableMachineOptimizationReducerLateEscapeAnalysisReducer, OpIndex>>::set(
            &self.table,
            var,
            new_index,
        );
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_late_escape_analysis_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_late_escape_analysis_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_late_escape_analysis_reducer(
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
                (*self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state_graph_emitter_late_escape_analysis_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_graph_emitter_late_escape_analysis_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer> {
    #[inline]
    pub unsafe fn construct_emit_projection_reducer_wasm_code_coverage_reducer(&self) {
        RequiredOptimizationReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::bind(self, new_block);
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
                    .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_emit_projection_reducer_wasm_code_coverage_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_emit_projection_reducer_wasm_code_coverage_reducer(var, pending_loop_phi.base);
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
        let result = BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::reduce_goto(
            self,
            destination,
            is_backedge,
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
                    (*self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().output_graph().replace(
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
            .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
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
    pub unsafe fn set_variable_emit_projection_reducer_wasm_code_coverage_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_emit_projection_reducer_wasm_code_coverage_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_emit_projection_reducer_wasm_code_coverage_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_emit_projection_reducer_wasm_code_coverage_reducer(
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
                    .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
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
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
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
                    .merge_frame_state_emit_projection_reducer_wasm_code_coverage_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_emit_projection_reducer_wasm_code_coverage_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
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
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_graph_emitter_late_load_elimination_reducer(&self) {
        RequiredOptimizationReducer::<
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_late_load_elimination_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_10::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_10::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_10::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_10::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_graph_emitter_late_load_elimination_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().output_graph().replace(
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
            .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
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
    pub unsafe fn set_variable_graph_emitter_late_load_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_late_load_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_late_load_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_late_load_elimination_reducer(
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
                    .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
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
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state_graph_emitter_late_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_graph_emitter_late_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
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
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_stack_bottom_load_store_simplification_reducer(&self) {
        RequiredOptimizationReducer::<
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
        >::construct(self);
        self.table.construct(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>().phase_zone(),
        );
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                .input_graph()
                .block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>().phase_zone(),
            0,
        );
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
                    .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_load_store_simplification_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_12::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_12::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                        .phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_12::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_12::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(rt::base_after!(self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(), AssemblerData, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer).pending_loop_phi_op_index(*SnapshotTableOpIndexVariableData::get(&self.table, var), RegisterRepresentation::with_rep(rep)));
                    self.set_variable_stack_bottom_load_store_simplification_reducer(var, pending_loop_phi.base);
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
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self
                    .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                    .get(pending_phi_idx))
                .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                    .output_graph()
                    .replace(
                        pending_phi_idx,
                        vector_of_initializer_list(initializer_list::of(&[
                            pending_phi.first(),
                            self.get_variable(var),
                        ])),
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
            .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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
    pub unsafe fn set_variable_stack_bottom_load_store_simplification_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_load_store_simplification_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_load_store_simplification_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_load_store_simplification_reducer(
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
                    .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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
                self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                    .phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_load_store_simplification_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                    .phase_zone(),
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
                let new_input = self.merge_op_indices_stack_bottom_load_store_simplification_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LoopOptimizationReducer> {
    #[inline]
    pub unsafe fn construct_stack_bottom_loop_optimization_reducer(&self) {
        RequiredOptimizationReducer::<LoopOptimizationReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerLoopOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoopOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoopOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoopOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerLoopOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceLoopOptimizationReducer>::bind(self, new_block);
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
                    .asm::<AssemblerLoopOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_loop_optimization_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerLoopOptimizationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoopOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopOptimizationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_stack_bottom_loop_optimization_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLoopOptimizationReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoopOptimizationReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerLoopOptimizationReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_stack_bottom_loop_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLoopOptimizationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_loop_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoopOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoopOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_loop_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_loop_optimization_reducer(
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
                (*self.asm::<AssemblerLoopOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoopOptimizationReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_loop_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerLoopOptimizationReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_stack_bottom_loop_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoopOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LoopPeelingReducerStackBottom> {
    #[inline]
    pub unsafe fn construct_graph_emitter_loop_peeling_reducer(&self) {
        RequiredOptimizationReducer::<LoopPeelingReducerStackBottom>::construct(self);
        self.table.construct(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_loop_peeling_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_graph_emitter_loop_peeling_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().output_graph().replace(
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
        let can_create =
            (self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().input_graph().max_merge_pred_count()
                as usize)
                .wrapping_mul((self.variable_count as usize).wrapping_add(n))
                < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_graph_emitter_loop_peeling_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_loop_peeling_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_loop_peeling_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_loop_peeling_reducer(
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
                (*self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(),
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
                    .merge_frame_state_graph_emitter_loop_peeling_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_graph_emitter_loop_peeling_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LoopStackCheckElisionReducerReducerBase> {
    #[inline]
    pub unsafe fn construct_assembler_op_interface_branch_elimination_reducer(&self) {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducerReducerBase>::construct(self);
        self.table
            .construct(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        LoopStackCheckElisionReducerReducerBase::bind(self, new_block);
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
                    .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_op_interface_branch_elimination_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler_op_interface_branch_elimination_reducer(var, pending_loop_phi.base);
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
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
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
                let pending_phi = (*self
                    .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
                    .get(pending_phi_idx))
                .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().output_graph().replace(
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
            .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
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
    pub unsafe fn set_variable_assembler_op_interface_branch_elimination_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_op_interface_branch_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_op_interface_branch_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_op_interface_branch_elimination_reducer(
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
                    .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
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
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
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
                    .merge_frame_state_assembler_op_interface_branch_elimination_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_assembler_op_interface_branch_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline]
    pub unsafe fn construct_reducer_base(&self) {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::construct(self);
        self.table.construct(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        LoopStackCheckElisionReducer::<LoopUnrollingReducer>::bind(self, new_block);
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
                    .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_reducer_base(predecessors, var.data().rep)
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_reducer_base(var, pending_loop_phi.base);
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
    pub unsafe fn restore_temporary_variable_snapshot_after(&self, block: Ptr<Block>) {
        // DCHECK(table.is_sealed());
        // DCHECK(block_to_snapshot_mapping[block->index()].has_value());
        self.table.start_new_snapshot_snapshot_table_snapshot(
            *(*self.block_to_snapshot_mapping.index(block.index())).deref_mut_2(),
        );
        self.m().is_temporary = true;
    }

    #[inline]
    pub unsafe fn close_temporary_variable_snapshot(&self) {
        // DCHECK(is_temporary);
        self.table.seal();
        self.m().is_temporary = false;
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> {
        let result = V::<None_>::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().output_graph().replace(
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
            .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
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
    pub unsafe fn set_variable_reducer_base(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_reducer_base(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_reducer_base(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_reducer_base(&self, frame_states_indices: Vector<OpIndex>) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(),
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
                let merged_parent_frame_state =
                    self.merge_frame_state_reducer_base(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().phase_zone(),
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
                let new_input =
                    self.merge_op_indices_reducer_base(vector_of(indices_to_merge.p()).to_vector(), rep.base);
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

pub type VariableReducerBranchEliminationReducer = VariableReducer<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

impl VariableReducerBranchEliminationReducer {
    #[inline]
    pub unsafe fn construct_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(&self) {
        RequiredOptimizationReducerBranchEliminationReducer::construct(self);
        self.table.construct(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BranchEliminationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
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
                    .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
                predecessors,
                var.data().rep,
            )
        };
        <ChangeTrackingSnapshotTable<VariableTableBranchEliminationReducer, OpIndex>>::start_new_snapshot_with_merge_fun(&self.table, vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = self.table.active_loop_variables.begin();
            let active_loop_variables_end = self.table.active_loop_variables.end();
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
                        var,
                        pending_loop_phi.base,
                    );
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
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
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
                    (*self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().output_graph().replace(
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
            .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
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
    pub unsafe fn set_variable_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().generating_unreachable_operations()
        {
            return;
        }
        <ChangeTrackingSnapshotTable<VariableTableBranchEliminationReducer, OpIndex>>::set(&self.table, var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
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
                    .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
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
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(),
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
                    .merge_frame_state_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().phase_zone(),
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
                let new_input = self
                    .merge_op_indices_graph_emitter_machine_optimization_reducer_branch_elimination_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                        rep.base,
                    );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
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
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_stack_bottom_machine_optimization_reducer(&self) {
        RequiredOptimizationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_machine_optimization_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_15::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_15::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_15::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_15::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_stack_bottom_machine_optimization_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().output_graph().replace(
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
            .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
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
    pub unsafe fn set_variable_stack_bottom_machine_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_machine_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_machine_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_machine_optimization_reducer(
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
                (*self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_machine_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_stack_bottom_machine_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

pub type VariableReducerMemoryOptimizationReducer = VariableReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

impl VariableReducerMemoryOptimizationReducer {
    #[inline]
    pub unsafe fn construct_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(&self) {
        RequiredOptimizationReducerMemoryOptimizationReducer::construct(self);
        self.table.construct(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                predecessors,
                var.data().rep,
            )
        };
        <ChangeTrackingSnapshotTable<VariableTableMemoryOptimizationReducer, OpIndex>>::start_new_snapshot_with_merge_fun(&self.table, vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = self.table.active_loop_variables.begin();
            let active_loop_variables_end = self.table.active_loop_variables.end();
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                        var,
                        pending_loop_phi.base,
                    );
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
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().output_graph().replace(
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
            .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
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
    pub unsafe fn set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
        &self,
        var: Variable,
        new_index: OpIndex,
    ) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        <ChangeTrackingSnapshotTable<VariableTableMemoryOptimizationReducer, OpIndex>>::set(
            &self.table,
            var,
            new_index,
        );
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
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
                    .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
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
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(),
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
                    .merge_frame_state_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                    );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().phase_zone(),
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
                let new_input = self
                    .merge_op_indices_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                        vector_of(indices_to_merge.p()).to_vector(),
                        rep.base,
                    );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<MaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn construct_duplication_optimization_reducer(&self) {
        RequiredOptimizationReducer::<MaglevAssertTypesReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceMaglevAssertTypesReducer>::bind(self, new_block);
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
                    .asm::<AssemblerMaglevAssertTypesReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_duplication_optimization_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_duplication_optimization_reducer(var, pending_loop_phi.base);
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
            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
        >::reduce_goto_block::<
            ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
        >(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerMaglevAssertTypesReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerMaglevAssertTypesReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_duplication_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerMaglevAssertTypesReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_duplication_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerMaglevAssertTypesReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_duplication_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_duplication_optimization_reducer(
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
                (*self.asm::<AssemblerMaglevAssertTypesReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone());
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
                    .merge_frame_state_duplication_optimization_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_duplication_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerMaglevAssertTypesReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMaglevAssertTypesReducer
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
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_stack_bottom_required_optimization_reducer(&self) {
        RequiredOptimizationReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>::bind(self, new_block);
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
                    .asm::<AssemblerTurbolevEarlyLoweringReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_required_optimization_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_16::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_16::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_16::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_16::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_stack_bottom_required_optimization_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self.asm::<AssemblerTurbolevEarlyLoweringReducer>().get(pending_phi_idx))
                    .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerTurbolevEarlyLoweringReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn set_variable_stack_bottom_required_optimization_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerTurbolevEarlyLoweringReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_required_optimization_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerTurbolevEarlyLoweringReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_required_optimization_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_required_optimization_reducer(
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
                (*self.asm::<AssemblerTurbolevEarlyLoweringReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_required_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerTurbolevEarlyLoweringReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_stack_bottom_required_optimization_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

pub type VariableReducerMachineOptimizationReducerSelectLoweringReducer = VariableReducer<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

impl<AfterNext: Copy> VariableReducer<AfterNext> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        RequiredOptimizationReducer<AfterNext>: Construct,
    {
        <RequiredOptimizationReducer<AfterNext> as Construct>::construct(self);
        self.table.construct(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        RequiredOptimizationReducer<AfterNext>: Destroy,
    {
        if self.too_many_variables_bailouts_count != 0 && V8_FLAGS.trace_turbo_bailouts.to_value() {
            print_str(
                print_str(
                    print_str(
                        print_str(cout.p(), c"Bailing out from block cloning ".p())
                            .shl_u32(self.too_many_variables_bailouts_count),
                        c" time".p(),
                    ),
                    if self.too_many_variables_bailouts_count > 1 { c"s".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                ),
                c"\n".p(),
            );
        }
        self.loop_pending_phis.destroy();
        self.table.destroy();
        <RequiredOptimizationReducer<AfterNext> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn get_variable(&self, var: Variable) -> OpIndex { *self.table.get(var) }

    #[inline]
    pub unsafe fn get_predecessor_value(&self, var: Variable, predecessor_index: i32) -> OpIndex {
        *self.table.get_predecessor_value(var, predecessor_index)
    }

    #[inline]
    pub unsafe fn set_variable(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn new_loop_invariant_variable(&self, rep: MaybeRegisterRepresentation) -> Variable {
        // DCHECK(!is_temporary);
        self.m().variable_count = self.variable_count.wrapping_add(1);
        self.table.new_key::<16>(
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    #[inline]
    pub unsafe fn new_variable(&self, rep: MaybeRegisterRepresentation) -> Variable {
        // DCHECK(!is_temporary);
        self.m().variable_count = self.variable_count.wrapping_add(1);
        self.table.new_key::<16>(
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    /// seal_and_save_variable_snapshot seals the current snapshot, and stores it in
    /// {block_to_snapshot_mapping}, so that it can be used for later merging.
    #[inline]
    pub unsafe fn seal_and_save_variable_snapshot(&self) {
        if self.table.is_sealed() {
            // DCHECK_EQ(current_block, nullptr);
            return;
        }
        // DCHECK_NOT_NULL(current_block);
        let a = self.table.seal();
        self.block_to_snapshot_mapping.index(self.current_block.index()).assign_value(a);
        self.m().current_block = Ptr::null();
    }

    #[inline]
    pub unsafe fn merge_op_indices(&self, inputs: Vector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state(&self, frame_states_indices: Vector<OpIndex>) -> OpIndex {
        rt::object!(
            SmallVector<Ptr<FrameStateOp>, 32>,
            frame_states = <SmallVector<Ptr<FrameStateOp>, 32>>::construct()
        );
        frame_states.reserve(frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            frame_states.push_back(
                (*self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices(vector_of(indices_to_merge.p()).to_vector(), rep.base);
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn construct_stack_bottom_typed_optimizations_reducer(&self) {
        RequiredOptimizationReducer::<TypedOptimizationsReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerTypedOptimizationsReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerTypedOptimizationsReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerTypedOptimizationsReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTypedOptimizationsReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_typed_optimizations_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerTypedOptimizationsReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTypedOptimizationsReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_stack_bottom_typed_optimizations_reducer(var, pending_loop_phi.base);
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
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_goto_typed_optimizations_reducer(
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
                let pending_phi =
                    (*self.asm::<AssemblerTypedOptimizationsReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerTypedOptimizationsReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerTypedOptimizationsReducer>().input_graph().max_merge_pred_count()
            as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_stack_bottom_typed_optimizations_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerTypedOptimizationsReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_typed_optimizations_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerTypedOptimizationsReducer>(),
                AssemblerData,
                AssemblerOpInterfaceTypedOptimizationsReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerTypedOptimizationsReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_typed_optimizations_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_typed_optimizations_reducer(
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
                (*self.asm::<AssemblerTypedOptimizationsReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_typed_optimizations_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerTypedOptimizationsReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_stack_bottom_typed_optimizations_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerTypedOptimizationsReducer>(),
            AssemblerData,
            AssemblerOpInterfaceTypedOptimizationsReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<WasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn construct_graph_emitter_wasm_in_js_inlining_reducer(&self) {
        RequiredOptimizationReducer::<WasmInJSInliningReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmInJSInliningReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceWasmInJSInliningReducer>::bind(self, new_block);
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
                    .asm::<AssemblerWasmInJSInliningReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmInJSInliningReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmInJSInliningReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_graph_emitter_wasm_in_js_inlining_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmInJSInliningReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmInJSInliningReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_graph_emitter_wasm_in_js_inlining_reducer(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerWasmInJSInliningReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmInJSInliningReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerWasmInJSInliningReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_graph_emitter_wasm_in_js_inlining_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmInJSInliningReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_graph_emitter_wasm_in_js_inlining_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmInJSInliningReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmInJSInliningReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmInJSInliningReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_graph_emitter_wasm_in_js_inlining_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_wasm_in_js_inlining_reducer(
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
                (*self.asm::<AssemblerWasmInJSInliningReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone());
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(frame_states.begin_mut(), frame_states.end_mut()) {
                indices_to_merge.push_back(Ptr::to(&mut frame_state.parent_frame_state().base));
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && first_frame.parent_frame_state().eq(frame_state.parent_frame_state().base);
            }
            if all_parent_frame_states_are_the_same {
                new_inputs.push_back(first_frame.parent_frame_state().base);
            } else {
                let merged_parent_frame_state = self.merge_frame_state_graph_emitter_wasm_in_js_inlining_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmInJSInliningReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_graph_emitter_wasm_in_js_inlining_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmInJSInliningReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmInJSInliningReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
    #[inline]
    pub unsafe fn construct_stack_bottom_wasm_load_elimination_reducer(&self) {
        RequiredOptimizationReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::construct(self);
        self.table
            .construct(self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().input_graph().block_count()
                as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(), 0);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        WasmGCTypedOptimizationReducer::bind(self, new_block);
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
                    .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_wasm_load_elimination_reducer(predecessors, var.data().rep)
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
                    self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_stack_bottom_wasm_load_elimination_reducer(var, pending_loop_phi.base);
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
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                let pending_phi = (*self
                    .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
                    .get(pending_phi_idx))
                .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().output_graph().replace(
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
            .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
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
    pub unsafe fn set_variable_stack_bottom_wasm_load_elimination_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self
            .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
            .generating_unreachable_operations()
        {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_wasm_load_elimination_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_wasm_load_elimination_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_wasm_load_elimination_reducer(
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
                    .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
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
                self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(),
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
                let merged_parent_frame_state = self.merge_frame_state_stack_bottom_wasm_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                );
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_stack_bottom_wasm_load_elimination_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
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
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_stack_bottom_wasm_lowering_reducer(&self) {
        RequiredOptimizationReducer::<
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        >::construct(self);
        self.table.construct(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(),
        );
        self.loop_pending_phis
            .construct(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_stack_bottom_wasm_lowering_reducer(predecessors, var.data().rep)
        };
        self.table.start_new_snapshot_with_merge_fun(vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSetVariable_20::begin(&self.table.active_loop_variables);
            let active_loop_variables_end = IntrusiveSetVariable_20::end(&self.table.active_loop_variables);
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(),
                );
                let begin_2 = IntrusiveSetVariable_20::begin(&self.table.active_loop_variables);
                let end_2 = IntrusiveSetVariable_20::end(&self.table.active_loop_variables);
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable_stack_bottom_wasm_lowering_reducer(var, pending_loop_phi.base);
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
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().output_graph().replace(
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
        let can_create =
            (self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().input_graph().max_merge_pred_count()
                as usize)
                .wrapping_mul((self.variable_count as usize).wrapping_add(n))
                < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_stack_bottom_wasm_lowering_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_wasm_lowering_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_stack_bottom_wasm_lowering_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_wasm_lowering_reducer(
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
                (*self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().output_graph().get_mut(idx))
                    .cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(),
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
                    .merge_frame_state_stack_bottom_wasm_lowering_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().phase_zone(),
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
                let new_input = self.merge_op_indices_stack_bottom_wasm_lowering_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

impl VariableReducer<WasmRevecReducer> {
    #[inline]
    pub unsafe fn construct_assembler_wasm_revec_reducer(&self) {
        RequiredOptimizationReducer::<WasmRevecReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerWasmRevecReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmRevecReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmRevecReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmRevecReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerWasmRevecReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerWasmRevecReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmRevecReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmRevecReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_wasm_revec_reducer(predecessors, var.data().rep)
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
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerWasmRevecReducer>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmRevecReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmRevecReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler_wasm_revec_reducer(var, pending_loop_phi.base);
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
            EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
        >::reduce_goto_block::<AssemblerOpInterfaceWasmRevecReducer>(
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
                let pending_phi =
                    (*self.asm::<AssemblerWasmRevecReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmRevecReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerWasmRevecReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_wasm_revec_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmRevecReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_wasm_revec_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmRevecReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmRevecReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmRevecReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_wasm_revec_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_wasm_revec_reducer(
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
                (*self.asm::<AssemblerWasmRevecReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmRevecReducer>().phase_zone());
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
                    self.merge_frame_state_assembler_wasm_revec_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmRevecReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_wasm_revec_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(self.asm::<AssemblerWasmRevecReducer>(), AssemblerData, AssemblerOpInterfaceWasmRevecReducer)
            .frame_state(
                vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
                first_frame.inlined,
                first_frame.data,
            )
            .base
    }
}

impl VariableReducer<WasmShuffleReducer> {
    #[inline]
    pub unsafe fn construct_assembler_wasm_shuffle_reducer(&self) {
        RequiredOptimizationReducer::<WasmShuffleReducer>::construct(self);
        self.table.construct(self.asm::<AssemblerWasmShuffleReducer>().phase_zone());
        self.m().current_block = Ptr::null();
        self.m().block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            self.asm::<AssemblerWasmShuffleReducer>().input_graph().block_count() as usize,
            optional_3::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
            self.asm::<AssemblerWasmShuffleReducer>().phase_zone(),
        );
        self.m().is_temporary = false;
        self.m().variable_count = 0;
        self.m().too_many_variables_bailouts_count = 0;
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            self.asm::<AssemblerWasmShuffleReducer>().phase_zone(),
        );
        self.loop_pending_phis.construct(self.asm::<AssemblerWasmShuffleReducer>().phase_zone(), 0);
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
                    .asm::<AssemblerWasmShuffleReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmShuffleReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmShuffleReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices_assembler_wasm_shuffle_reducer(predecessors, var.data().rep)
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
                    ZoneVector::<pair<Variable, OpIndex>>::new(self.asm::<AssemblerWasmShuffleReducer>().phase_zone());
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmShuffleReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmShuffleReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable_assembler_wasm_shuffle_reducer(var, pending_loop_phi.base);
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
        let result =
            V::<None_>::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_goto(
                self,
                destination,
                is_backedge,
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
                let pending_phi =
                    (*self.asm::<AssemblerWasmShuffleReducer>().get(pending_phi_idx)).cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmShuffleReducer>().output_graph().replace(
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
        let can_create = (self.asm::<AssemblerWasmShuffleReducer>().input_graph().max_merge_pred_count() as usize)
            .wrapping_mul((self.variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable_assembler_wasm_shuffle_reducer(&self, var: Variable, new_index: OpIndex) {
        // DCHECK(!is_temporary);
        if self.asm::<AssemblerWasmShuffleReducer>().generating_unreachable_operations() {
            return;
        }
        self.table.set(var, new_index);
    }

    #[inline]
    pub unsafe fn merge_op_indices_assembler_wasm_shuffle_reducer(
        &self,
        inputs: Vector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if representations::ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            rt::base_after!(
                self.asm::<AssemblerWasmShuffleReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmShuffleReducer
            )
            .phi_op_index(vector_of_vector(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if self
            .asm::<AssemblerWasmShuffleReducer>()
            .output_graph()
            .get_mut(*inputs.index(0))
            .is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>()
        {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            self.merge_frame_state_assembler_wasm_shuffle_reducer(inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_wasm_shuffle_reducer(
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
                (*self.asm::<AssemblerWasmShuffleReducer>().output_graph().get_mut(idx)).cast_mut::<FrameStateOp>(),
            );
        }
        let first_frame = *frame_states.index_mut(0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct());
        // Merging the parent frame states.
        if first_frame.inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmShuffleReducer>().phase_zone());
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
                    self.merge_frame_state_assembler_wasm_shuffle_reducer(vector_of(indices_to_merge.p()).to_vector());
                new_inputs.push_back(merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < first_frame.state_values_count() as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(self.asm::<AssemblerWasmShuffleReducer>().phase_zone());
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
                let new_input = self.merge_op_indices_assembler_wasm_shuffle_reducer(
                    vector_of(indices_to_merge.p()).to_vector(),
                    rep.base,
                );
                new_inputs.push_back(new_input);
            }
            i += 1;
        }
        rt::base_after!(
            self.asm::<AssemblerWasmShuffleReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmShuffleReducer
        )
        .frame_state(
            vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(new_inputs).to_vector(),
            first_frame.inlined,
            first_frame.data,
        )
        .base
    }
}

rt::forward!(VariableReducer<AssertTypesReducer> as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_assert_types_reducer);
rt::forward!(VariableReducer<BlockInstrumentationReducer> as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_block_instrumentation_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_branch_elimination_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_branch_elimination_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_dead_code_elimination_reducer);
rt::forward!(VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_emit_projection_reducer_instruction_selection_normalization_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_duplication_optimization_reducer);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as copying_phase::Construct: construct(&self) = Self::construct_assembler);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as copying_phase::Construct: construct(&self) = Self::construct_assembler);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> as copying_phase::Construct: construct(&self) = Self::construct_assembler);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_emit_projection_reducer);
rt::forward!(VariableReducer<IfElseCascadeToSwitchReducer> as copying_phase::Construct: construct(&self) = Self::construct_assembler_op_interface_machine_optimization_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_instruction_selection_normalization_reducer);
rt::forward!(VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_late_escape_analysis_reducer);
rt::forward!(VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer> as copying_phase::Construct: construct(&self) = Self::construct_emit_projection_reducer_wasm_code_coverage_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_late_load_elimination_reducer);
rt::forward!(VariableReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_late_load_elimination_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_load_store_simplification_reducer);
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_load_store_simplification_reducer);
rt::forward!(VariableReducer<LoopOptimizationReducer> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_loop_optimization_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoopPeelingReducerAssembler> as copying_phase::Construct: construct(&self) = Self::construct_assembler_loop_peeling_reducer);
rt::forward!(VariableReducer<LoopPeelingReducerStackBottom> as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_loop_peeling_reducer);
rt::forward!(VariableReducer<LoopStackCheckElisionReducerReducerBase> as copying_phase::Construct: construct(&self) = Self::construct_assembler_op_interface_branch_elimination_reducer);
rt::forward!(VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> as copying_phase::Construct: construct(&self) = Self::construct_reducer_base);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_machine_lowering_reducer);
rt::forward!(VariableReducerBranchEliminationReducer as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_machine_optimization_reducer_branch_elimination_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_machine_optimization_reducer);
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_machine_optimization_reducer);
rt::forward!(VariableReducerMemoryOptimizationReducer as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_machine_optimization_reducer_memory_optimization_reducer);
rt::forward!(VariableReducer<MaglevAssertTypesReducer> as copying_phase::Construct: construct(&self) = Self::construct_duplication_optimization_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_select_lowering_reducer);
rt::forward!(VariableReducerMachineOptimizationReducerSelectLoweringReducer as copying_phase::Construct: construct(&self) = Self::construct);
rt::forward!(VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as copying_phase::Construct: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_store_store_elimination_reducer);
rt::forward!(VariableReducer<TypedOptimizationsReducer> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_typed_optimizations_reducer);
rt::forward!(VariableReducer<WasmInJSInliningReducer> as copying_phase::Construct: construct(&self) = Self::construct_graph_emitter_wasm_in_js_inlining_reducer);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>> as copying_phase::Construct: construct(&self) = Self::construct_assembler_wasm_load_elimination_reducer);
rt::forward!(VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_wasm_load_elimination_reducer);
rt::forward!(VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as copying_phase::Construct: construct(&self) = Self::construct_stack_bottom_wasm_lowering_reducer);
rt::forward!(VariableReducer<WasmRevecReducer> as copying_phase::Construct: construct(&self) = Self::construct_assembler_wasm_revec_reducer);
rt::forward!(VariableReducer<WasmShuffleReducer> as copying_phase::Construct: construct(&self) = Self::construct_assembler_wasm_shuffle_reducer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetActiveLoopVariablesIndex<AfterNext> {
    pub _empty: u8,
    pub _of: PhantomData<AfterNext>,
}

impl<AfterNext: Copy> GetActiveLoopVariablesIndex<AfterNext> {
    #[inline]
    pub unsafe fn call(self, var: Variable) -> Ptr<IntrusiveSetIndex> { var.data().active_loop_variables_index.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTable<AfterNext> {
    pub base: ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>,
    pub active_loop_variables: ZoneIntrusiveSet<Variable, GetActiveLoopVariablesIndex<AfterNext>>,
    pub _of: PhantomData<AfterNext>,
}

rt::derives!([AfterNext: Copy] VariableTable<AfterNext>, base: ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>);

impl<AfterNext: Copy> VariableTable<AfterNext> {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::construct(self, zone);
        self.active_loop_variables
            .construct(zone, GetActiveLoopVariablesIndex::<AfterNext> { _empty: 0, _of: PhantomData });
    }

    #[inline]
    pub unsafe fn on_value_change(&self, var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if var.data().loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            self.active_loop_variables.remove(var);
        } else if !old_value.valid() && new_value.valid() {
            self.active_loop_variables.add(var);
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::destroy::<16, 16>(self);
    }
}

impl VariableReducerMachineOptimizationReducerSelectLoweringReducer {
    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>::bind(
            self, new_block,
        );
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
                    .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices(predecessors, var.data().rep)
        };
        <ChangeTrackingSnapshotTable<VariableTableMachineOptimizationReducerSelectLoweringReducer, OpIndex>>::start_new_snapshot_with_merge_fun(&self.table, vector_of(self.predecessors.p()).to_vector(), merge_variables);
        self.m().current_block = new_block;
        if new_block.is_loop() {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = self.table.active_loop_variables.begin();
            let active_loop_variables_end = self.table.active_loop_variables.end();
            if active_loop_variables_begin.ne(active_loop_variables_end) {
                let mut pending_phis = ZoneVector::<pair<Variable, OpIndex>>::new(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .pending_loop_phi_op_index(
                            *SnapshotTableOpIndexVariableData::get(&self.table, var),
                            RegisterRepresentation::with_rep(rep),
                        ),
                    );
                    self.set_variable(var, pending_loop_phi.base);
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
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_goto(self, destination, is_backedge));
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
                    (*self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().output_graph().replace(
                    pending_phi_idx,
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.get_variable(var)])),
                    pending_phi.rep,
                );
            }
        }
        result
    }
}

impl VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> {
    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        VariableReducerMachineOptimizationReducerSelectLoweringReducer::bind(self, new_block);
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
                    .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                    .output_graph()
                    .get_mut(idx)
                    .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
                {
                    // Variables that once contain the root register never contain another
                    // value.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_root_register();
                }
            }
            self.merge_op_indices(predecessors, var.data().rep)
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
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().phase_zone(),
                );
                let begin_2 = self.table.active_loop_variables.begin();
                let end_2 = self.table.active_loop_variables.end();
                while begin_2.ne(end_2) {
                    let var = begin_2.deref();
                    let rep = var.data().rep;
                    // DCHECK_NE(rep, MaybeRegisterRepresentation::None());
                    let pending_loop_phi = V::<Any>::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .pending_loop_phi_op_index(*self.table.get(var), RegisterRepresentation::with_rep(rep)),
                    );
                    self.set_variable(var, pending_loop_phi.base);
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
        let result =
            VariableReducerMachineOptimizationReducerSelectLoweringReducer::reduce_goto(self, destination, is_backedge);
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
                    (*self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().get(pending_phi_idx))
                        .cast::<PendingLoopPhiOp>();
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().output_graph().replace(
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
        let can_create =
            (self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().input_graph().max_merge_pred_count()
                as usize)
                .wrapping_mul((self.variable_count as usize).wrapping_add(n))
                < max_allowed_merge_state_size as usize;
        if !can_create {
            self.m().too_many_variables_bailouts_count = self.too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }
}

pub type GetActiveLoopVariablesIndexMachineOptimizationReducerLateEscapeAnalysisReducer = GetActiveLoopVariablesIndex<
    LateEscapeAnalysisReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type GetActiveLoopVariablesIndexBranchEliminationReducer = GetActiveLoopVariablesIndex<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

pub type GetActiveLoopVariablesIndexMemoryOptimizationReducer = GetActiveLoopVariablesIndex<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

pub type GetActiveLoopVariablesIndexMachineOptimizationReducerSelectLoweringReducer = GetActiveLoopVariablesIndex<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

pub type VariableTableMachineOptimizationReducerLateEscapeAnalysisReducer = VariableTable<
    LateEscapeAnalysisReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type VariableTableBranchEliminationReducer = VariableTable<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

pub type VariableTableMemoryOptimizationReducer = VariableTable<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

pub type VariableTableMachineOptimizationReducerSelectLoweringReducer = VariableTable<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

rt::forward!(VariableReducer<AssertTypesReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<BlockInstrumentationReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<IfElseCascadeToSwitchReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LoopOptimizationReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoopPeelingReducerAssembler> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LoopPeelingReducerStackBottom> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LoopStackCheckElisionReducerReducerBase> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducerBranchEliminationReducer as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducerMemoryOptimizationReducer as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<MaglevAssertTypesReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<TypedOptimizationsReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmInJSInliningReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmRevecReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<WasmShuffleReducer> as Bind: bind(&self, new_block: Ptr<Block>) = Self::bind);
rt::forward!(VariableReducer<AssertTypesReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<BlockInstrumentationReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<IfElseCascadeToSwitchReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LoopOptimizationReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<LoopPeelingReducerAssembler> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LoopPeelingReducerStackBottom> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LoopStackCheckElisionReducerReducerBase> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducerBranchEliminationReducer as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducerMemoryOptimizationReducer as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<MaglevAssertTypesReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<TypedOptimizationsReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmInJSInliningReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmRevecReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
rt::forward!(VariableReducer<WasmShuffleReducer> as ReduceGoto: reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> = Self::reduce_goto);
#[cfg(feature = "builtins")]
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler);
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler);
rt::forward!(VariableReducer<IfElseCascadeToSwitchReducer> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler_op_interface_machine_optimization_reducer);
rt::forward!(VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_late_escape_analysis_reducer);
rt::forward!(VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_emit_projection_reducer_wasm_code_coverage_reducer);
rt::forward!(VariableReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_late_load_elimination_reducer);
rt::forward!(VariableReducer<LoopPeelingReducerStackBottom> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_loop_peeling_reducer);
rt::forward!(VariableReducer<LoopStackCheckElisionReducerReducerBase> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler_op_interface_branch_elimination_reducer);
rt::forward!(VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_reducer_base);
#[cfg(feature = "unittests")]
rt::forward!(VariableReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_assembler_machine_lowering_reducer);
rt::forward!(VariableReducerBranchEliminationReducer as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_machine_optimization_reducer_branch_elimination_reducer);
rt::forward!(VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_stack_bottom_machine_optimization_reducer);
rt::forward!(VariableReducerMemoryOptimizationReducer as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer);
rt::forward!(VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_stack_bottom_required_optimization_reducer);
rt::forward!(VariableReducerMachineOptimizationReducerSelectLoweringReducer as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable);
rt::forward!(VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable);
rt::forward!(VariableReducer<WasmInJSInliningReducer> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_graph_emitter_wasm_in_js_inlining_reducer);
rt::forward!(VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as SetVariable: set_variable(&self, var: Variable, new_index: OpIndex) = Self::set_variable_stack_bottom_wasm_lowering_reducer);
