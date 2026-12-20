// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::imports::cout;
use crate::lib::algorithm::reverse;
use crate::lib::functional::equal_to;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseVariablePairZoneVector, OptionalSnapshotTableSnapshot, optional_2};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::utility::{PairBlockIndex, pair};
use crate::src::base::intrusive_set::{
    IntrusiveSet, IntrusiveSetIndex, IntrusiveSetIterator, IntrusiveSetIteratorVariable,
    IntrusiveSetIteratorVariable_10, IntrusiveSetIteratorVariable_12, IntrusiveSetIteratorVariable_14,
    IntrusiveSetIteratorVariable_16, IntrusiveSetIteratorVariable_19, IntrusiveSetIteratorVariable_2,
    IntrusiveSetIteratorVariable_21, IntrusiveSetIteratorVariable_22, IntrusiveSetIteratorVariable_23,
    IntrusiveSetIteratorVariable_25, IntrusiveSetIteratorVariable_27, IntrusiveSetIteratorVariable_28,
    IntrusiveSetIteratorVariable_32, IntrusiveSetIteratorVariable_33, IntrusiveSetIteratorVariable_35,
    IntrusiveSetIteratorVariable_37, IntrusiveSetIteratorVariable_38, IntrusiveSetIteratorVariable_7,
    IntrusiveSetIteratorVariable_8, IntrusiveSetIteratorVariable_9, IntrusiveSetVariable, IntrusiveSetVariable_10,
    IntrusiveSetVariable_12, IntrusiveSetVariable_14, IntrusiveSetVariable_16, IntrusiveSetVariable_19,
    IntrusiveSetVariable_2, IntrusiveSetVariable_21, IntrusiveSetVariable_22, IntrusiveSetVariable_23,
    IntrusiveSetVariable_25, IntrusiveSetVariable_27, IntrusiveSetVariable_28, IntrusiveSetVariable_32,
    IntrusiveSetVariable_33, IntrusiveSetVariable_35, IntrusiveSetVariable_37, IntrusiveSetVariable_38,
    IntrusiveSetVariable_7, IntrusiveSetVariable_8, IntrusiveSetVariable_9,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::{List1AssemblerOpInterface, List1GraphVisitor, list1_2};
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list, vector_of_op_index};
use crate::src::compiler::turboshaft::{assembler, branch_elimination_reducer, index};
use crate::src::compiler::turboshaft::assembler::{
    Assembler, AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerGraphVisitor, AssemblerGraphVisitor_2, AssemblerIfElseCascadeToSwitchReducer,
    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface,
    AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, AssemblerTypedOptimizationsReducer,
    AssemblerWasmInJSInliningReducer, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, Construct, Destroy, EmitProjectionReducer,
    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerGraphVisitorReschedulingReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    EmitProjectionReducerTypedOptimizationsReducer, EmitProjectionReducerWasmLoweringReducer,
    GeneratingUnreachableOperations, Get, Get_3, GraphEmitter, GraphEmitterAssertTypesReducer,
    GraphEmitterBlockInstrumentationReducer, GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
    GraphEmitterDataViewLoweringReducerVariableReducer, GraphEmitterGraphVisitorGraphVisitor,
    GraphEmitterGraphVisitorReschedulingReducer, GraphEmitterIfElseCascadeToSwitchReducer,
    GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer,
    GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer,
    GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    GraphEmitterLoopOptimizationReducer, GraphEmitterLoopPeelingReducerMachineOptimizationReducer,
    GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer,
    GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer,
    GraphEmitterMachineOptimizationReducerBranchEliminationReducer,
    GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer,
    GraphEmitterMachineOptimizationReducerValueNumberingReducer, GraphEmitterMaglevAssertTypesReducer,
    GraphEmitterSimplifiedOptimizationReducer, GraphEmitterTurbolevEarlyLoweringReducer,
    GraphEmitterTypedOptimizationsReducer, GraphEmitterWasmInJSInliningReducer,
    GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    GraphEmitterWasmLoweringReducerMachineOptimizationReducer,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitterWasmRevecReducer,
    GraphEmitterWasmShuffleReducer, InputGraph, OutputGraph, PhaseZone, Phi_2, ReduceIfReachableFrameState,
    ReduceIfReachableLoadRootRegister, ReduceIfReachablePendingLoopPhi, ReduceOperation_2, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Bind, BranchEliminationReducer};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducerStackBottom,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    Call, LateLoadEliminationReducer, LateLoadEliminationReducerGraphEmitter, LateLoadEliminationReducer_2,
    OnValueChange,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerBranchEliminationReducer,
    MachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducerReducerBase;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, ne};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::{
    SelectLoweringReducer,
    SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, ChangeTrackingSnapshotTableVariableTable, ChangeTrackingSnapshotTableVariableTable_10,
    ChangeTrackingSnapshotTableVariableTable_12, ChangeTrackingSnapshotTableVariableTable_14,
    ChangeTrackingSnapshotTableVariableTable_16, ChangeTrackingSnapshotTableVariableTable_19,
    ChangeTrackingSnapshotTableVariableTable_2, ChangeTrackingSnapshotTableVariableTable_21,
    ChangeTrackingSnapshotTableVariableTable_22, ChangeTrackingSnapshotTableVariableTable_23,
    ChangeTrackingSnapshotTableVariableTable_25, ChangeTrackingSnapshotTableVariableTable_27,
    ChangeTrackingSnapshotTableVariableTable_28, ChangeTrackingSnapshotTableVariableTable_32,
    ChangeTrackingSnapshotTableVariableTable_33, ChangeTrackingSnapshotTableVariableTable_35,
    ChangeTrackingSnapshotTableVariableTable_37, ChangeTrackingSnapshotTableVariableTable_38,
    ChangeTrackingSnapshotTableVariableTable_7, ChangeTrackingSnapshotTableVariableTable_8,
    ChangeTrackingSnapshotTableVariableTable_9, SnapshotTableKeyVariableData, SnapshotTableSnapshot,
    SnapshotTableVariableData,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::{TypeInferenceReducer, TypeInferenceReducerAssembler};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceGoto, UniformReducerAdapter, UniformReducerAdapterReduceGotoContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducerDeadCodeEliminationReducer,
    ValueNumberingReducerIfElseCascadeToSwitchReducer,
    ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer,
    ValueNumberingReducerLateLoadEliminationReducer, ValueNumberingReducerLoopOptimizationReducer,
    ValueNumberingReducerLoopPeelingReducer,
    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer,
    ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer,
    ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
    ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer,
    ValueNumberingReducerMaglevAssertTypesReducer, ValueNumberingReducerSimplifiedOptimizationReducer,
    ValueNumberingReducerTurbolevEarlyLoweringReducer, ValueNumberingReducerWasmInJSInliningReducer,
    ValueNumberingReducerWasmLoweringReducer,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapVariable, ZoneIntrusiveSet, ZoneVector, ZoneVectorSnapshotTableSnapshot_2, ZoneVectorVariable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyBase, FlatHashMapPolicyVariable};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeVariable;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapBlockIndex;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBlockIndex, RawHashSetIteratorBlockIndex, ne_4,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerBranchEliminationReducerGraphVisitor,
    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
    EmitProjectionReducerDeadCodeEliminationReducer, EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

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
    pub table: VariableReducerVariableTable<AfterNext>,
    pub current_block: *const Block,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<OptionalSnapshotTableSnapshot>,
    pub is_temporary: bool,
    /// Tracks the number of variables that have been created.
    pub variable_count: u32,
    pub too_many_variables_bailouts_count: u32,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVectorSnapshotTableSnapshot_2,
    /// Map from loop headers to the pending loop phis in these headers which have
    /// to be patched on backedges.
    pub loop_pending_phis: ZoneAbslFlatHashMapVariable,
}

impl<AfterNext: Copy> VariableReducer<AfterNext> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self)
    where
        AfterNext: Construct<W, X, Y, (), (), ()>,
        T: PhaseZone + InputGraph,
    {
        RequiredOptimizationReducer::<AfterNext>::construct::<U, V, W, X, Y>(
            this as *mut RequiredOptimizationReducer<AfterNext>,
        );
        VariableReducerVariableTable::<AfterNext>::construct(
            &raw mut (*this).table,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        (*this).current_block = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping = GrowingBlockSidetable::<OptionalSnapshotTableSnapshot>::with_size(
            Graph::block_count(<T as InputGraph>::input_graph(Self::asm::<T>(this))) as usize,
            OptionalSnapshotTableSnapshot::from_nullopt_t(NULLOPT),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        (*this).is_temporary = false;
        (*this).variable_count = 0;
        (*this).too_many_variables_bailouts_count = 0;
        (*this).predecessors =
            ZoneVectorSnapshotTableSnapshot_2::new(<T as PhaseZone>::phase_zone(Self::asm::<T>(this)));
        ZoneAbslFlatHashMapVariable::construct(
            &raw mut (*this).loop_pending_phis,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        AfterNext: Destroy,
    {
        if (*this).too_many_variables_bailouts_count != 0 && (*V8_FLAGS.p()).trace_turbo_bailouts.to_bool() {
            print_str(
                print_str(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(cout.p(), c"Bailing out from block cloning ".as_ptr()),
                            (*this).too_many_variables_bailouts_count,
                        ),
                        c" time".as_ptr(),
                    ),
                    if (*this).too_many_variables_bailouts_count > 1 { c"s".as_ptr() } else { rt::EMPTY.as_ptr() },
                ),
                c"\n".as_ptr(),
            );
        }
        ZoneAbslFlatHashMapVariable::destroy(&raw mut (*this).loop_pending_phis);
        VariableReducerVariableTable::<AfterNext>::destroy(&raw mut (*this).table);
        RequiredOptimizationReducer::<AfterNext>::destroy(this as *mut RequiredOptimizationReducer<AfterNext>);
    }

    #[inline]
    pub unsafe fn bind<T: Copy, U: Copy, V: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: Bind<U, V>,
        VariableReducerBindClosure<AfterNext>: Call<OpIndex, VariableData>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>:
            ReduceIfReachablePendingLoopPhi,
    {
        <T as Bind<U, V>>::bind(this as *mut T, new_block);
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
        let merge_variables = VariableReducerBindClosure::<AfterNext> { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosure<AfterNext>>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndex<AfterNext>,
            >::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndex<AfterNext>,
            >::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(Assembler::<AfterNext>::phase_zone(Self::asm::<Assembler<AfterNext>>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = index::V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<Assembler<AfterNext>>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<Assembler<AfterNext>>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn bind_block<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: Bind<(), ()>,
        VariableReducerBindClosure<AfterNext>: Call<OpIndex, VariableData>,
    {
        <T as Bind<(), ()>>::bind(this as *mut T, new_block);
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
        let merge_variables = VariableReducerBindClosure::<AfterNext> { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosure<AfterNext>>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndex<AfterNext>,
            >::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndex<AfterNext>,
            >::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_goto_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        V: ReduceOperation_2<UniformReducerAdapterReduceGotoContinuation<U>, W>,
        X: Get + OutputGraph,
    {
        let result = index::V::<None_>::from_op_index(UniformReducerAdapter::<T>::reduce_goto_2::<U, V, W>(
            this as *mut UniformReducerAdapter<T>,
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
                let pending_phi =
                    Operation::cast_const::<PendingLoopPhiOp>(<X as Get>::get(Self::asm::<X>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <X as OutputGraph>::output_graph(Self::asm::<X>(this)),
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
    pub unsafe fn reduce_goto<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        U: ReduceOperation_2<UniformReducerAdapterReduceGotoContinuation<T>, V>,
        W: Get + OutputGraph,
    {
        let result = index::V::<None_>::from_op_index(UniformReducerAdapter::<T>::reduce_goto::<U, V>(
            this as *mut UniformReducerAdapter<T>,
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
                let pending_phi =
                    Operation::cast_const::<PendingLoopPhiOp>(<W as Get>::get(Self::asm::<W>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <W as OutputGraph>::output_graph(Self::asm::<W>(this)),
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
    pub unsafe fn reduce_goto_4<T: Copy, U: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_>
    where
        UniformReducerAdapter<T>: ReduceGoto,
        U: Get + OutputGraph,
    {
        let result = V::<None_>::from_op_index(<UniformReducerAdapter<T> as ReduceGoto>::reduce_goto(
            this as *mut UniformReducerAdapter<T>,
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
                let pending_phi =
                    Operation::cast_const::<PendingLoopPhiOp>(<U as Get>::get(Self::asm::<U>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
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
    pub unsafe fn reduce_goto_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        T: assembler::ReduceGoto<U, V, W, W>,
        X: Get + OutputGraph,
    {
        let result = <T as assembler::ReduceGoto<U, V, W, W>>::reduce_goto(this as *mut T, destination, is_backedge);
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
                let pending_phi =
                    Operation::cast_const::<PendingLoopPhiOp>(<X as Get>::get(Self::asm::<X>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <X as OutputGraph>::output_graph(Self::asm::<X>(this)),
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
    pub unsafe fn get_variable(this: *mut Self, var: SnapshotTableKeyVariableData) -> OpIndex {
        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var)
    }

    #[inline]
    pub unsafe fn get_predecessor_value(
        this: *mut Self,
        var: SnapshotTableKeyVariableData,
        predecessor_index: i32,
    ) -> OpIndex {
        *SnapshotTableVariableData::get_predecessor_value_2(&raw mut (*this).table.base.base, var, predecessor_index)
    }

    #[inline]
    pub unsafe fn can_create_n_variables<T: Copy>(this: *mut Self, n: usize) -> bool
    where
        T: InputGraph,
    {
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
        let can_create = (Graph::max_merge_pred_count(<T as InputGraph>::input_graph(Self::asm::<T>(this))) as usize)
            .wrapping_mul(((*this).variable_count as usize).wrapping_add(n))
            < max_allowed_merge_state_size as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count = (*this).too_many_variables_bailouts_count.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn set_variable<T: Copy>(this: *mut Self, var: SnapshotTableKeyVariableData, new_index: OpIndex)
    where
        T: GeneratingUnreachableOperations,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm::<T>(this)) {
            return;
        }
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::set(
            &raw mut (*this).table.base,
            var,
            new_index,
        );
    }

    #[inline]
    pub unsafe fn new_loop_invariant_variable(
        this: *mut Self,
        rep: MaybeRegisterRepresentation,
    ) -> SnapshotTableKeyVariableData {
        (*this).variable_count = (*this).variable_count.wrapping_add(1);
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::new_key::<16>(
            &raw mut (*this).table.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    #[inline]
    pub unsafe fn new_variable(this: *mut Self, rep: MaybeRegisterRepresentation) -> SnapshotTableKeyVariableData {
        (*this).variable_count = (*this).variable_count.wrapping_add(1);
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::new_key::<16>(
            &raw mut (*this).table.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    /// seal_and_save_variable_snapshot seals the current snapshot, and stores it in
    /// {block_to_snapshot_mapping}, so that it can be used for later merging.
    #[inline]
    pub unsafe fn seal_and_save_variable_snapshot(this: *mut Self) {
        if SnapshotTableVariableData::is_sealed(&raw mut (*this).table.base.base) {
            return;
        }
        let a = SnapshotTableVariableData::seal_2(&raw mut (*this).table.base.base);
        OptionalSnapshotTableSnapshot::assign_v(
            GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index((*this).current_block),
            ),
            a,
        );
        (*this).current_block = std::ptr::null::<Block>();
    }

    #[inline]
    pub unsafe fn merge_op_indices(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>:
            Phi_2 + ReduceIfReachableFrameState,
    {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>> as Phi_2>::phi(&raw mut (*Self::asm::<Assembler<AfterNext>>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            Assembler::<AfterNext>::output_graph(Self::asm::<Assembler<AfterNext>>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_op_index(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::output_graph(Self::asm::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_op_index(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>:
            ReduceIfReachableFrameState + Phi_2,
    {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    Assembler::<AfterNext>::output_graph(Self::asm::<Assembler<AfterNext>>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(Assembler::<AfterNext>::phase_zone(Self::asm::<Assembler<AfterNext>>(this)));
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
                let merged_parent_frame_state = Self::merge_frame_state(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(Assembler::<AfterNext>::phase_zone(Self::asm::<Assembler<AfterNext>>(this)));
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
                let new_input = Self::merge_op_indices(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>::frame_state(&raw mut (*Self::asm::<Assembler<AfterNext>>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }

    #[inline]
    pub unsafe fn merge_frame_state_op_index(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(
            SmallVector<*const FrameStateOp, 32>,
            frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6()
        );
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(
                frame_states,
                Operation::cast::<FrameStateOp>(Graph::get_mut(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::output_graph(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(
                    Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_op_index(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(
                    Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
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
                let new_input = Self::merge_op_indices_op_index(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

#[cfg(feature = "unittests")]
pub type VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer =
    VariableReducer<
        BranchEliminationReducer<
            MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >;

pub type VariableReducerEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer =
    VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>;

pub type VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer =
    VariableReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>>;

pub type VariableReducerGraphEmitter =
    VariableReducer<LateLoadEliminationReducer<EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>>>;

pub type VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer =
    VariableReducer<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >;

pub type VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    VariableReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>,
        >,
    >;

pub type VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer =
    VariableReducer<
        RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>,
    >;

pub type VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer =
    VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>>;

impl<AfterNext: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> Construct<T, U, V, W, X, Y>
    for VariableReducer<AfterNext>
where
    AfterNext: Construct<W, X, Y, (), (), ()>,
    T: PhaseZone + InputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { VariableReducer::<AfterNext>::construct::<T, U, V, W, X, Y>(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducerGetActiveLoopVariablesIndex<AfterNext> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<AfterNext>,
}

impl<AfterNext: Copy> VariableReducerGetActiveLoopVariablesIndex<AfterNext> {
    #[inline]
    pub unsafe fn call(self, mut var: SnapshotTableKeyVariableData) -> *mut IntrusiveSetIndex {
        &raw mut (*SnapshotTableKeyVariableData::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducerVariableTable<AfterNext> {
    pub base: ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>,
    pub active_loop_variables:
        ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>,
    pub _of: std::marker::PhantomData<AfterNext>,
}

impl<AfterNext: Copy> VariableReducerVariableTable<AfterNext> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::construct(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex>,
            zone,
        );
        ZoneIntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::construct(&raw mut (*this).active_loop_variables, zone, VariableReducerGetActiveLoopVariablesIndex::<AfterNext> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn on_value_change(
        this: *mut Self,
        mut var: SnapshotTableKeyVariableData,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if (*SnapshotTableKeyVariableData::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::remove(
                &raw mut (*this).active_loop_variables.base,
                var,
            );
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AfterNext>>::add(
                &raw mut (*this).active_loop_variables.base,
                var,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <ChangeTrackingSnapshotTable<VariableReducerVariableTable<AfterNext>, OpIndex>>::destroy::<16, 16>(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex>,
        );
    }
}

impl VariableReducer<AssertTypesReducer> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducer::<TypeInferenceReducerAssembler>::bind_assembler(
            this as *mut ValueNumberingReducer<TypeInferenceReducerAssembler>,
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
        let merge_variables = VariableReducerBindClosure::<AssertTypesReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<AssertTypesReducer>,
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
                IntrusiveSetVariable::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerAssertTypesReducer::phase_zone(Self::asm::<
                        AssemblerAssertTypesReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterAssertTypesReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerAssertTypesReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerAssertTypesReducer::output_graph(Self::asm::<AssemblerAssertTypesReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(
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
                    AssemblerAssertTypesReducer::output_graph(Self::asm::<AssemblerAssertTypesReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerAssertTypesReducer::phase_zone(Self::asm::<
                    AssemblerAssertTypesReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerAssertTypesReducer::phase_zone(Self::asm::<
                    AssemblerAssertTypesReducer,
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<BlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        BlockInstrumentationReducer::bind(this as *mut BlockInstrumentationReducer, new_block);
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
        let merge_variables = VariableReducerBindClosure::<BlockInstrumentationReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_2::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<BlockInstrumentationReducer>,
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
                IntrusiveSetVariable_2::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_2::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_2::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerBlockInstrumentationReducer::phase_zone(Self::asm::<
                        AssemblerBlockInstrumentationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_2::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_2::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_2::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_2::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBlockInstrumentationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerBlockInstrumentationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_2::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerBlockInstrumentationReducer::output_graph(Self::asm::<AssemblerBlockInstrumentationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(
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
                    AssemblerBlockInstrumentationReducer::output_graph(
                        Self::asm::<AssemblerBlockInstrumentationReducer>(this),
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
                ZoneVector::<OpIndex>::new(AssemblerBlockInstrumentationReducer::phase_zone(Self::asm::<
                    AssemblerBlockInstrumentationReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerBlockInstrumentationReducer::phase_zone(Self::asm::<
                    AssemblerBlockInstrumentationReducer,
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducerGraphVisitorGraphVisitor> {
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
        let merge_variables =
            VariableReducerBindClosure::<EmitProjectionReducerGraphVisitorGraphVisitor> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_7::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerGraphVisitorGraphVisitor>,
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
                IntrusiveSetVariable_7::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_7::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_7::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerGraphVisitor::phase_zone(Self::asm::<AssemblerGraphVisitor>(
                        this,
                    )));
                let mut begin_2 = IntrusiveSetVariable_7::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_7::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_7::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_7::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterGraphVisitorGraphVisitor>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerGraphVisitor>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerGraphVisitor>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_7::inc(&raw mut begin_2);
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerGraphVisitor>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerGraphVisitor::output_graph(Self::asm::<AssemblerGraphVisitor>(this)),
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
                    AssemblerGraphVisitor::output_graph(Self::asm::<AssemblerGraphVisitor>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerGraphVisitor::phase_zone(Self::asm::<AssemblerGraphVisitor>(this)));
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
                ZoneVector::<OpIndex>::new(AssemblerGraphVisitor::phase_zone(Self::asm::<AssemblerGraphVisitor>(this)));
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>::frame_state(
            &raw mut (*Self::asm::<AssemblerGraphVisitor>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducerGraphVisitorReschedulingReducer> {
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
        let merge_variables =
            VariableReducerBindClosure::<EmitProjectionReducerGraphVisitorReschedulingReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_8::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerGraphVisitorReschedulingReducer>,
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
                IntrusiveSetVariable_8::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_8::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_8::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerGraphVisitor_2::phase_zone(Self::asm::<AssemblerGraphVisitor_2>(
                        this,
                    )));
                let mut begin_2 = IntrusiveSetVariable_8::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_8::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_8::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_8::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerGraphVisitor_2>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerGraphVisitor_2>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_8::inc(&raw mut begin_2);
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerGraphVisitor_2>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerGraphVisitor_2::output_graph(Self::asm::<AssemblerGraphVisitor_2>(this)),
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
                    AssemblerGraphVisitor_2::output_graph(Self::asm::<AssemblerGraphVisitor_2>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerGraphVisitor_2::phase_zone(Self::asm::<AssemblerGraphVisitor_2>(
                    this,
                )));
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
                ZoneVector::<OpIndex>::new(AssemblerGraphVisitor_2::phase_zone(Self::asm::<AssemblerGraphVisitor_2>(
                    this,
                )));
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerGraphVisitor_2>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer> {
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
        let merge_variables =
            VariableReducerBindClosure::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_9::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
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
                IntrusiveSetVariable_9::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_9::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_9::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                        Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_9::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_9::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_9::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_9::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_9::inc(&raw mut begin_2);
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::output_graph(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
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
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::output_graph(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                    Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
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
                ZoneVector::<OpIndex>::new(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                    Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer> {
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
        let merge_variables =
            VariableReducerBindClosure::<EmitProjectionReducerDataViewLoweringReducerVariableReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_10::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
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
                IntrusiveSetVariable_10::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_10::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_10::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerDataViewLoweringReducerVariableReducer::phase_zone(Self::asm::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_10::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_10::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_10::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_10::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_10::inc(&raw mut begin_2);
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerDataViewLoweringReducerVariableReducer::output_graph(Self::asm::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >(this)),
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
                    AssemblerDataViewLoweringReducerVariableReducer::output_graph(Self::asm::<
                        AssemblerDataViewLoweringReducerVariableReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerDataViewLoweringReducerVariableReducer::phase_zone(Self::asm::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >(
                    this
                )));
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
                ZoneVector::<OpIndex>::new(AssemblerDataViewLoweringReducerVariableReducer::phase_zone(Self::asm::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >(
                    this
                )));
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerSimplifiedOptimizationReducer::bind(
            this as *mut ValueNumberingReducerSimplifiedOptimizationReducer,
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
            VariableReducerBindClosure::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_12::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>,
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
                IntrusiveSetVariable_12::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_12::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_12::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm::<
                        AssemblerSimplifiedOptimizationReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_12::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_12::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_12::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_12::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerSimplifiedOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_12::inc(&raw mut begin_2);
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
            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm::<AssemblerSimplifiedOptimizationReducer>(
                this,
            )),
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
                    AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm::<
                        AssemblerSimplifiedOptimizationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerSimplifiedOptimizationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerSimplifiedOptimizationReducer,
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<IfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn bind_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerIfElseCascadeToSwitchReducer::bind(
            this as *mut ValueNumberingReducerIfElseCascadeToSwitchReducer,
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
        let merge_variables = VariableReducerBindClosure::<IfElseCascadeToSwitchReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_14::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<IfElseCascadeToSwitchReducer>,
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
                IntrusiveSetVariable_14::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_14::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_14::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerIfElseCascadeToSwitchReducer::phase_zone(Self::asm::<
                        AssemblerIfElseCascadeToSwitchReducer,
                    >(
                        this
                    )));
                let mut begin_2 = IntrusiveSetVariable_14::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_14::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_14::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_14::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_14::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerIfElseCascadeToSwitchReducer::output_graph(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                this,
            )),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(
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
                    AssemblerIfElseCascadeToSwitchReducer::output_graph(Self::asm::<
                        AssemblerIfElseCascadeToSwitchReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerIfElseCascadeToSwitchReducer::phase_zone(Self::asm::<
                    AssemblerIfElseCascadeToSwitchReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerIfElseCascadeToSwitchReducer::phase_zone(Self::asm::<
                    AssemblerIfElseCascadeToSwitchReducer,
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
                let new_input = Self::merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<LateEscapeAnalysisReducerStackBottom> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer::bind(
            this as *mut ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer,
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
        let merge_variables = VariableReducerBindClosure::<LateEscapeAnalysisReducerStackBottom> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_16::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LateEscapeAnalysisReducerStackBottom>,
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
                IntrusiveSetVariable_16::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_16::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_16::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLateEscapeAnalysisReducerValueNumberingReducer::phase_zone(
                        Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_16::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_16::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_16::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_16::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_16::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer::output_graph(Self::asm::<
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(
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
                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer::output_graph(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerLateEscapeAnalysisReducerValueNumberingReducer::phase_zone(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLateEscapeAnalysisReducerValueNumberingReducer::phase_zone(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducerGraphEmitter {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerLateLoadEliminationReducer::bind(
            this as *mut ValueNumberingReducerLateLoadEliminationReducer,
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
        let merge_variables = VariableReducerBindClosureGraphEmitter { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableGraphEmitter, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureGraphEmitter>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
            >::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
            >::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<
                SnapshotTableKeyVariableData,
                VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
            >::ne(&raw const active_loop_variables_begin, active_loop_variables_end)
            {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLateLoadEliminationReducerMachineOptimizationReducer::phase_zone(
                        Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSet::<
                    SnapshotTableKeyVariableData,
                    VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
                >::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<
                    SnapshotTableKeyVariableData,
                    VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
                >::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<
                    SnapshotTableKeyVariableData,
                    VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
                >::ne(&raw const begin_2, end_2)
                {
                    let mut var = IntrusiveSetIterator::<
                        SnapshotTableKeyVariableData,
                        VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
                    >::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIterator::<
                        SnapshotTableKeyVariableData,
                        VariableReducerGetActiveLoopVariablesIndexGraphEmitter,
                    >::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(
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
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerLateLoadEliminationReducerMachineOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLateLoadEliminationReducerMachineOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::phase_zone(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::output_graph(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), *inputs.index(0))) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this, inputs)
        } else { OpIndex::invalid() }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(SmallVector<*const FrameStateOp, 32>, frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6());
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(frame_states, Operation::cast::<FrameStateOp>(Graph::get_mut(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::output_graph(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), idx)));
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::phase_zone(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back_move(&raw mut indices_to_merge, &mut FrameStateOp::parent_frame_state(frame_state).base);
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same && FrameStateOp::parent_frame_state(first_frame).base.eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::phase_zone(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)));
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopOptimizationReducer> {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerLoopOptimizationReducer::bind(
            this as *mut ValueNumberingReducerLoopOptimizationReducer,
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
        let merge_variables = VariableReducerBindClosure::<LoopOptimizationReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_19::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LoopOptimizationReducer>,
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
                IntrusiveSetVariable_19::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_19::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_19::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLoopOptimizationReducer::phase_zone(Self::asm::<
                        AssemblerLoopOptimizationReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_19::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_19::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_19::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_19::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoopOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoopOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopOptimizationReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoopOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_19::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoopOptimizationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerLoopOptimizationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopOptimizationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoopOptimizationReducer::output_graph(Self::asm::<AssemblerLoopOptimizationReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(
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
                    AssemblerLoopOptimizationReducer::output_graph(Self::asm::<AssemblerLoopOptimizationReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerLoopOptimizationReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerLoopOptimizationReducer,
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopOptimizationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLoopOptimizationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopOptimizationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<LoopPeelingReducerStackBottom> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerLoopPeelingReducer::bind(this as *mut ValueNumberingReducerLoopPeelingReducer, new_block);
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
        let merge_variables = VariableReducerBindClosure::<LoopPeelingReducerStackBottom> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_21::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LoopPeelingReducerStackBottom>,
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
                IntrusiveSetVariable_21::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_21::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_21::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLoopPeelingReducerMachineOptimizationReducer::phase_zone(
                        Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_21::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_21::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_21::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_21::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_21::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoopPeelingReducerMachineOptimizationReducer::output_graph(Self::asm::<
                AssemblerLoopPeelingReducerMachineOptimizationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(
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
                    AssemblerLoopPeelingReducerMachineOptimizationReducer::output_graph(Self::asm::<
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerLoopPeelingReducerMachineOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopPeelingReducerMachineOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>> {
    #[inline]
    pub unsafe fn bind_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        LoopStackCheckElisionReducer::<LateLoadEliminationReducerGraphEmitter>::bind::<
            BranchEliminationReducer<
                EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            list1_2,
        >(this as *mut LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>, new_block);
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
            VariableReducerBindClosure::<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>> {
                this_: this,
            };
        ChangeTrackingSnapshotTableVariableTable_22::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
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
                IntrusiveSetVariable_22::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_22::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_22::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::phase_zone(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(
                        this
                    )),
                );
                let mut begin_2 = IntrusiveSetVariable_22::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_22::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_22::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_22::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_22::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::output_graph(Self::asm::<
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(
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
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::output_graph(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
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
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(this)),
            );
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::phase_zone(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(this)),
            );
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
                let new_input = Self::merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline]
    pub unsafe fn bind_reducer_base(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer::<LoopUnrollingReducer>::bind::<
            ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer,
            (),
            (),
        >(this as *mut LoopStackCheckElisionReducer<LoopUnrollingReducer>, new_block);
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
            VariableReducerBindClosure::<LoopStackCheckElisionReducer<LoopUnrollingReducer>> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_23::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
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
                IntrusiveSetVariable_23::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_23::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_23::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::phase_zone(
                        Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_23::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_23::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_23::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_23::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_23::inc(&raw mut begin_2);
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
    pub unsafe fn restore_temporary_variable_snapshot_after(this: *mut Self, block: *const Block) {
        ChangeTrackingSnapshotTableVariableTable_23::start_new_snapshot_snapshot_table_snapshot(
            &raw mut (*this).table.base,
            *OptionalSnapshotTableSnapshot::deref_mut(
                GrowingSidetable::<OptionalSnapshotTableSnapshot, BlockIndex>::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index(block),
                ),
            ),
        );
        (*this).is_temporary = true;
    }

    #[inline]
    pub unsafe fn close_temporary_variable_snapshot(this: *mut Self) {
        SnapshotTableVariableData::seal_2(&raw mut (*this).table.base.base);
        (*this).is_temporary = false;
    }

    #[inline]
    pub unsafe fn merge_op_indices_reducer_base(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::output_graph(Self::asm::<
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_reducer_base(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_reducer_base(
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
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::output_graph(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::phase_zone(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_reducer_base(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::phase_zone(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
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
                let new_input = Self::merge_op_indices_reducer_base(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<MachineOptimizationReducerBranchEliminationReducer> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        BranchEliminationReducer::<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>,
        >::bind::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(
            this as *mut BranchEliminationReducer<
                EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>,
            >,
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
            VariableReducerBindClosure::<MachineOptimizationReducerBranchEliminationReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_25::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<MachineOptimizationReducerBranchEliminationReducer>,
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
                IntrusiveSetVariable_25::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_25::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_25::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerMachineOptimizationReducerBranchEliminationReducer::phase_zone(
                        Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_25::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_25::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_25::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_25::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_25::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerMachineOptimizationReducerBranchEliminationReducer::output_graph(Self::asm::<
                AssemblerMachineOptimizationReducerBranchEliminationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(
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
                    AssemblerMachineOptimizationReducerBranchEliminationReducer::output_graph(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerBranchEliminationReducer::phase_zone(
                    Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerBranchEliminationReducer::phase_zone(
                    Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer::bind(this as *mut ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer, new_block);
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
        let merge_variables = VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerMachineOptimizationReducerValueNumberingReducer::phase_zone(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerMachineOptimizationReducerValueNumberingReducer::output_graph(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), *inputs.index(0))) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this, inputs)
        } else { OpIndex::invalid() }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(SmallVector<*const FrameStateOp, 32>, frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6());
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(frame_states, Operation::cast::<FrameStateOp>(Graph::get_mut(AssemblerMachineOptimizationReducerValueNumberingReducer::output_graph(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), idx)));
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerValueNumberingReducer::phase_zone(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back_move(&raw mut indices_to_merge, &mut FrameStateOp::parent_frame_state(frame_state).base);
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same && FrameStateOp::parent_frame_state(first_frame).base.eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerValueNumberingReducer::phase_zone(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)));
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer::bind(
            this as *mut ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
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
            VariableReducerBindClosure::<MachineOptimizationReducerMemoryOptimizationReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_27::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<MachineOptimizationReducerMemoryOptimizationReducer>,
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
                IntrusiveSetVariable_27::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_27::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_27::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerMachineOptimizationReducerMemoryOptimizationReducer::phase_zone(
                        Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                    ));
                let mut begin_2 = IntrusiveSetVariable_27::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_27::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_27::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_27::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_27::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::output_graph(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(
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
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer::output_graph(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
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
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerMemoryOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMachineOptimizationReducerMemoryOptimizationReducer::phase_zone(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn bind_duplication_optimization_reducer(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducerMaglevAssertTypesReducer::bind(
            this as *mut ValueNumberingReducerMaglevAssertTypesReducer,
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
        let merge_variables = VariableReducerBindClosure::<MaglevAssertTypesReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_28::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<MaglevAssertTypesReducer>,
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
                IntrusiveSetVariable_28::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_28::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_28::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerMaglevAssertTypesReducer::phase_zone(Self::asm::<
                        AssemblerMaglevAssertTypesReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_28::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_28::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_28::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_28::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerMaglevAssertTypesReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_28::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_duplication_optimization_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerMaglevAssertTypesReducer::output_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_duplication_optimization_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_duplication_optimization_reducer(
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
                    AssemblerMaglevAssertTypesReducer::output_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(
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
                ZoneVector::<OpIndex>::new(AssemblerMaglevAssertTypesReducer::phase_zone(Self::asm::<
                    AssemblerMaglevAssertTypesReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_duplication_optimization_reducer(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerMaglevAssertTypesReducer::phase_zone(Self::asm::<
                    AssemblerMaglevAssertTypesReducer,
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
                let new_input = Self::merge_op_indices_duplication_optimization_reducer(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducerTurbolevEarlyLoweringReducer::bind(this as *mut ValueNumberingReducerTurbolevEarlyLoweringReducer, new_block);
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
        let merge_variables = VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerTurbolevEarlyLoweringReducer::phase_zone(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerTurbolevEarlyLoweringReducer::output_graph(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), *inputs.index(0))) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this, inputs)
        } else { OpIndex::invalid() }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(SmallVector<*const FrameStateOp, 32>, frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6());
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(frame_states, Operation::cast::<FrameStateOp>(Graph::get_mut(AssemblerTurbolevEarlyLoweringReducer::output_graph(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), idx)));
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerTurbolevEarlyLoweringReducer::phase_zone(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back_move(&raw mut indices_to_merge, &mut FrameStateOp::parent_frame_state(frame_state).base);
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same && FrameStateOp::parent_frame_state(first_frame).base.eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerTurbolevEarlyLoweringReducer::phase_zone(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)));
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::bind::<
            AssemblerTypedOptimizationsReducer,
        >(this as *mut TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>, new_block);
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
        let merge_variables = VariableReducerBindClosure::<TypedOptimizationsReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_32::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<TypedOptimizationsReducer>,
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
                IntrusiveSetVariable_32::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_32::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_32::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerTypedOptimizationsReducer::phase_zone(Self::asm::<
                        AssemblerTypedOptimizationsReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_32::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_32::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_32::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_32::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterTypedOptimizationsReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerTypedOptimizationsReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerTypedOptimizationsReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_32::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerTypedOptimizationsReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerTypedOptimizationsReducer::output_graph(Self::asm::<AssemblerTypedOptimizationsReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(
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
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm::<AssemblerTypedOptimizationsReducer>(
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
                ZoneVector::<OpIndex>::new(AssemblerTypedOptimizationsReducer::phase_zone(Self::asm::<
                    AssemblerTypedOptimizationsReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerTypedOptimizationsReducer::phase_zone(Self::asm::<
                    AssemblerTypedOptimizationsReducer,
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerTypedOptimizationsReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<WasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        ValueNumberingReducerWasmInJSInliningReducer::bind(
            this as *mut ValueNumberingReducerWasmInJSInliningReducer,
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
        let merge_variables = VariableReducerBindClosure::<WasmInJSInliningReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_33::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<WasmInJSInliningReducer>,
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
                IntrusiveSetVariable_33::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_33::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_33::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerWasmInJSInliningReducer::phase_zone(Self::asm::<
                        AssemblerWasmInJSInliningReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_33::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_33::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_33::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_33::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerWasmInJSInliningReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_33::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmInJSInliningReducer::output_graph(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(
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
                    AssemblerWasmInJSInliningReducer::output_graph(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmInJSInliningReducer::phase_zone(Self::asm::<
                    AssemblerWasmInJSInliningReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmInJSInliningReducer::phase_zone(Self::asm::<
                    AssemblerWasmInJSInliningReducer,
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
                let new_input = Self::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(
        this: *mut Self,
        new_block: *mut Block,
    ) {
        WasmGCTypedOptimizationReducer::bind(this as *mut WasmGCTypedOptimizationReducer, new_block);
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
            VariableReducerBindClosure::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_35::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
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
                IntrusiveSetVariable_35::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_35::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_35::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::phase_zone(Self::asm::<
                        AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    >(
                        this
                    )),
                );
                let mut begin_2 = IntrusiveSetVariable_35::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_35::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_35::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_35::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                            >,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(
                        this,
                        var,
                        pending_loop_phi.base,
                    );
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_35::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::output_graph(Self::asm::<
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            >(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(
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
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::output_graph(Self::asm::<
                        AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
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
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                >(this)),
            );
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
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::phase_zone(Self::asm::<
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                >(this)),
            );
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer {
    #[inline]
    pub unsafe fn bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer { this_: this };
        <ChangeTrackingSnapshotTable<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer, OpIndex>>::start_new_snapshot_with_merge_fun::<VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>(&raw mut (*this).table.base, vector_of::<ZoneVectorSnapshotTableSnapshot_2, SnapshotTableSnapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors).to_snapshot_table_snapshot_vector(), &raw const merge_variables);
        (*this).current_block = new_block;
        if Block::is_loop(new_block) {
            // When starting a loop, we need to create a pending_loop_phi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis = ZoneVectorVariable::new(AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)));
                let mut begin_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var), RegisterRepresentation::with_rep(rep)));
                    Self::set_variable::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(&raw mut pending_phis, &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi));
                    IntrusiveSetIterator::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>::inc(&raw mut begin_2);
                }
                optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::emplace_variable(RawHashMapBlockIndex::index(&raw mut (*this).loop_pending_phis.base.base, &mut Block::index(new_block)), &raw mut pending_phis);
            }
        }
    }

    #[inline]
    pub unsafe fn merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, maybe_rep: MaybeRegisterRepresentation) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, vector_of_op_index(inputs), RegisterRepresentation::with_rep(maybe_rep))
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerWasmLoweringReducerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), *inputs.index(0))) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this, inputs)
        } else { OpIndex::invalid() }
    }

    #[inline]
    pub unsafe fn merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this: *mut Self, frame_states_indices: ConstVector<OpIndex>) -> OpIndex {
        rt::object!(SmallVector<*const FrameStateOp, 32>, frame_states = <SmallVector<*const FrameStateOp, 32>>::construct_6());
        <SmallVector<*const FrameStateOp, 32>>::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            <SmallVector<*const FrameStateOp, 32>>::push_back(frame_states, Operation::cast::<FrameStateOp>(Graph::get_mut(AssemblerWasmLoweringReducerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), idx)));
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(<SmallVector<*const FrameStateOp, 32>>::begin(frame_states), <SmallVector<*const FrameStateOp, 32>>::end(frame_states)) {
                ZoneVector::<OpIndex>::push_back_move(&raw mut indices_to_merge, &mut FrameStateOp::parent_frame_state(frame_state).base);
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same && FrameStateOp::parent_frame_state(first_frame).base.eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::merge_frame_state_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector::<OpIndex>::new(AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)));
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
                let new_input = Self::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::frame_state(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmRevecReducer> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(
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
        let merge_variables = VariableReducerBindClosure::<WasmRevecReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_37::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<WasmRevecReducer>,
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
                IntrusiveSetVariable_37::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_37::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_37::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerWasmRevecReducer::phase_zone(Self::asm::<
                        AssemblerWasmRevecReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_37::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_37::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_37::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_37::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmRevecReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerWasmRevecReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerWasmRevecReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_37::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerWasmRevecReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmRevecReducer::output_graph(Self::asm::<AssemblerWasmRevecReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(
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
                    AssemblerWasmRevecReducer::output_graph(Self::asm::<AssemblerWasmRevecReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmRevecReducer::phase_zone(
                    Self::asm::<AssemblerWasmRevecReducer>(this),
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmRevecReducer::phase_zone(
                    Self::asm::<AssemblerWasmRevecReducer>(this),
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerWasmRevecReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer<WasmShuffleReducer> {
    #[inline]
    pub unsafe fn bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(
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
        let merge_variables = VariableReducerBindClosure::<WasmShuffleReducer> { this_: this };
        ChangeTrackingSnapshotTableVariableTable_38::start_new_snapshot_with_merge_fun::<
            VariableReducerBindClosure<WasmShuffleReducer>,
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
                IntrusiveSetVariable_38::begin(&raw const (*this).table.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSetVariable_38::end(&raw const (*this).table.active_loop_variables.base);
            if IntrusiveSetIteratorVariable_38::ne(&raw const active_loop_variables_begin, active_loop_variables_end) {
                let mut pending_phis =
                    ZoneVectorVariable::new(AssemblerWasmShuffleReducer::phase_zone(Self::asm::<
                        AssemblerWasmShuffleReducer,
                    >(this)));
                let mut begin_2 = IntrusiveSetVariable_38::begin(&raw const (*this).table.active_loop_variables.base);
                let end_2 = IntrusiveSetVariable_38::end(&raw const (*this).table.active_loop_variables.base);
                while IntrusiveSetIteratorVariable_38::ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSetIteratorVariable_38::deref(&raw mut begin_2);
                    let rep = (*SnapshotTableKeyVariableData::data(&raw mut var)).rep;
                    let pending_loop_phi = V::<Any>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmShuffleReducer>,
                    >::pending_loop_phi_op_index(
                        &raw mut (*Self::asm::<AssemblerWasmShuffleReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                        *SnapshotTableVariableData::get_2(&raw const (*this).table.base.base, var),
                        RegisterRepresentation::with_rep(rep),
                    ));
                    Self::set_variable::<AssemblerWasmShuffleReducer>(this, var, pending_loop_phi.base);
                    ZoneVectorVariable::push_back_move_3(
                        &raw mut pending_phis,
                        &mut pair::<SnapshotTableKeyVariableData, OpIndex>::with_u1_any(var, pending_loop_phi),
                    );
                    IntrusiveSetIteratorVariable_38::inc(&raw mut begin_2);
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
    pub unsafe fn merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::phi_op_index(
                &raw mut (*Self::asm::<AssemblerWasmShuffleReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                vector_of_op_index(inputs),
                RegisterRepresentation::with_rep(maybe_rep),
            )
        } else if Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get_mut(
            AssemblerWasmShuffleReducer::output_graph(Self::asm::<AssemblerWasmShuffleReducer>(this)),
            *inputs.index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(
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
                    AssemblerWasmShuffleReducer::output_graph(Self::asm::<AssemblerWasmShuffleReducer>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *<SmallVector<*const FrameStateOp, 32>>::index(frame_states, 0);
        rt::object!(SmallVector<OpIndex, 32>, new_inputs = <SmallVector<OpIndex, 32>>::construct_6());
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmShuffleReducer::phase_zone(Self::asm::<
                    AssemblerWasmShuffleReducer,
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
                let merged_parent_frame_state = Self::merge_frame_state_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector());
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(AssemblerWasmShuffleReducer::phase_zone(Self::asm::<
                    AssemblerWasmShuffleReducer,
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
                let new_input = Self::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(this, vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(), rep.base);
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::frame_state(
            &raw mut (*Self::asm::<AssemblerWasmShuffleReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducerBindClosure<AfterNext> {
    pub this_: *mut VariableReducer<AfterNext>,
}

impl VariableReducerBindClosure<AssertTypesReducer> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(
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
                AssemblerAssertTypesReducer::output_graph(VariableReducer::<AssertTypesReducer>::asm::<
                    AssemblerAssertTypesReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<AssertTypesReducer>::asm::<AssemblerAssertTypesReducer>((*this).this_))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                );
            }
        }
        VariableReducer::<AssertTypesReducer>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<BlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(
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
                AssemblerBlockInstrumentationReducer::output_graph(
                    VariableReducer::<BlockInstrumentationReducer>::asm::<AssemblerBlockInstrumentationReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::load_root_register(&raw mut (*VariableReducer::<BlockInstrumentationReducer>::asm::<AssemblerBlockInstrumentationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>);
            }
        }
        VariableReducer::<BlockInstrumentationReducer>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl<AfterNext: Copy> VariableReducerBindClosure<AfterNext> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>>:
            ReduceIfReachableLoadRootRegister + Phi_2 + ReduceIfReachableFrameState,
    {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(
                Assembler::<AfterNext>::output_graph(VariableReducer::<AfterNext>::asm::<Assembler<AfterNext>>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>,
                >::load_root_register(
                    &raw mut (*VariableReducer::<AfterNext>::asm::<Assembler<AfterNext>>((*this).this_))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<Assembler<AfterNext>, List1GraphVisitor>>>,
                        >,
                );
            }
        }
        VariableReducer::<AfterNext>::merge_op_indices(
            (*this).this_,
            predecessors,
            (*SnapshotTableKeyVariableData::data(&raw mut var)).rep,
        )
    }

    #[inline]
    pub unsafe fn call_variable(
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
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::output_graph(
                    VariableReducer::<AfterNext>::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root_register(&raw mut (*VariableReducer::<AfterNext>::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>);
            }
        }
        VariableReducer::<AfterNext>::merge_op_indices_op_index(
            (*this).this_,
            predecessors,
            (*SnapshotTableKeyVariableData::data(&raw mut var)).rep,
        )
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerGraphVisitorGraphVisitor> {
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
                AssemblerGraphVisitor::output_graph(
                    VariableReducer::<EmitProjectionReducerGraphVisitorGraphVisitor>::asm::<AssemblerGraphVisitor>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>::load_root_register(
                    &raw mut (*VariableReducer::<EmitProjectionReducerGraphVisitorGraphVisitor>::asm::<
                        AssemblerGraphVisitor,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorGraphVisitor>>,
                );
            }
        }
        VariableReducer::<EmitProjectionReducerGraphVisitorGraphVisitor>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerGraphVisitorReschedulingReducer> {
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
                AssemblerGraphVisitor_2::output_graph(VariableReducer::<
                    EmitProjectionReducerGraphVisitorReschedulingReducer,
                >::asm::<AssemblerGraphVisitor_2>((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>::load_root_register(&raw mut (*VariableReducer::<EmitProjectionReducerGraphVisitorReschedulingReducer>::asm::<AssemblerGraphVisitor_2>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterGraphVisitorReschedulingReducer>>);
            }
        }
        VariableReducer::<EmitProjectionReducerGraphVisitorReschedulingReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer> {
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
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::output_graph(VariableReducer::<
                    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root_register(&raw mut (*VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
            }
        }
        VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerVariableReducer> {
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
                AssemblerDataViewLoweringReducerVariableReducer::output_graph(VariableReducer::<
                    EmitProjectionReducerDataViewLoweringReducerVariableReducer,
                >::asm::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::load_root_register(&raw mut (*VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::asm::<AssemblerDataViewLoweringReducerVariableReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>);
            }
        }
        VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>> {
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
                AssemblerSimplifiedOptimizationReducer::output_graph(VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                >::asm::<AssemblerSimplifiedOptimizationReducer>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_root_register(&raw mut (*VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::asm::<AssemblerSimplifiedOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
            }
        }
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<IfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn call_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(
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
                AssemblerIfElseCascadeToSwitchReducer::output_graph(
                    VariableReducer::<IfElseCascadeToSwitchReducer>::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::load_root_register(&raw mut (*VariableReducer::<IfElseCascadeToSwitchReducer>::asm::<AssemblerIfElseCascadeToSwitchReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>);
            }
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LateEscapeAnalysisReducerStackBottom> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(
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
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer::output_graph(VariableReducer::<
                    LateEscapeAnalysisReducerStackBottom,
                >::asm::<
                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>::load_root_register(&raw mut (*VariableReducer::<LateEscapeAnalysisReducerStackBottom>::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>);
            }
        }
        VariableReducer::<LateEscapeAnalysisReducerStackBottom>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosureGraphEmitter {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(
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
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer::output_graph(
                    VariableReducerGraphEmitter::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
                >::load_root_register(
                    &raw mut (*VariableReducerGraphEmitter::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
                        >,
                );
            }
        }
        VariableReducerGraphEmitter::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this: *const Self, mut var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::output_graph(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>((*this).this_)), idx)) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::load_root_register(&raw mut (*VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>);
            }
        }
        VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LoopOptimizationReducer> {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(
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
                AssemblerLoopOptimizationReducer::output_graph(VariableReducer::<LoopOptimizationReducer>::asm::<
                    AssemblerLoopOptimizationReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoopOptimizationReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<LoopOptimizationReducer>::asm::<AssemblerLoopOptimizationReducer>(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopOptimizationReducer>>,
                );
            }
        }
        VariableReducer::<LoopOptimizationReducer>::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LoopPeelingReducerStackBottom> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(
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
                AssemblerLoopPeelingReducerMachineOptimizationReducer::output_graph(VariableReducer::<
                    LoopPeelingReducerStackBottom,
                >::asm::<
                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>::load_root_register(&raw mut (*VariableReducer::<LoopPeelingReducerStackBottom>::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>>);
            }
        }
        VariableReducer::<LoopPeelingReducerStackBottom>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>> {
    #[inline]
    pub unsafe fn call_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(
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
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::output_graph(VariableReducer::<
                    LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>,
                >::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>::load_root_register(&raw mut (*VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>>);
            }
        }
        VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>::merge_op_indices_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline]
    pub unsafe fn call_reducer_base(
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
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::output_graph(VariableReducer::<
                    LoopStackCheckElisionReducer<LoopUnrollingReducer>,
                >::asm::<
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>::load_root_register(&raw mut (*VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>);
            }
        }
        VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::merge_op_indices_reducer_base(
            (*this).this_,
            predecessors,
            (*SnapshotTableKeyVariableData::data(&raw mut var)).rep,
        )
    }
}

impl VariableReducerBindClosure<MachineOptimizationReducerBranchEliminationReducer> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(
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
                AssemblerMachineOptimizationReducerBranchEliminationReducer::output_graph(VariableReducer::<
                    MachineOptimizationReducerBranchEliminationReducer,
                >::asm::<
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>,
                >::load_root_register(
                    &raw mut (*VariableReducer::<MachineOptimizationReducerBranchEliminationReducer>::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>,
                        >,
                );
            }
        }
        VariableReducer::<MachineOptimizationReducerBranchEliminationReducer>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this: *const Self, mut var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerMachineOptimizationReducerValueNumberingReducer::output_graph(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>((*this).this_)), idx)) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>::load_root_register(&raw mut (*VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>);
            }
        }
        VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<MachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(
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
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer::output_graph(VariableReducer::<
                    MachineOptimizationReducerMemoryOptimizationReducer,
                >::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                >::load_root_register(
                    &raw mut (*VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                        >,
                );
            }
        }
        VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<MaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn call_duplication_optimization_reducer(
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
                AssemblerMaglevAssertTypesReducer::output_graph(VariableReducer::<MaglevAssertTypesReducer>::asm::<
                    AssemblerMaglevAssertTypesReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<MaglevAssertTypesReducer>::asm::<AssemblerMaglevAssertTypesReducer>(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                );
            }
        }
        VariableReducer::<MaglevAssertTypesReducer>::merge_op_indices_duplication_optimization_reducer(
            (*this).this_,
            predecessors,
            (*SnapshotTableKeyVariableData::data(&raw mut var)).rep,
        )
    }
}

impl VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this: *const Self, mut var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerTurbolevEarlyLoweringReducer::output_graph(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer::asm::<AssemblerTurbolevEarlyLoweringReducer>((*this).this_)), idx)) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_root_register(&raw mut (*VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer::asm::<AssemblerTurbolevEarlyLoweringReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
            }
        }
        VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(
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
                AssemblerTypedOptimizationsReducer::output_graph(VariableReducer::<TypedOptimizationsReducer>::asm::<
                    AssemblerTypedOptimizationsReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<TypedOptimizationsReducer>::asm::<AssemblerTypedOptimizationsReducer>(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
                );
            }
        }
        VariableReducer::<TypedOptimizationsReducer>::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<WasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(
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
                AssemblerWasmInJSInliningReducer::output_graph(VariableReducer::<WasmInJSInliningReducer>::asm::<
                    AssemblerWasmInJSInliningReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<WasmInJSInliningReducer>::asm::<AssemblerWasmInJSInliningReducer>(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                );
            }
        }
        VariableReducer::<WasmInJSInliningReducer>::merge_op_indices_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(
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
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::output_graph(VariableReducer::<
                    WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
                >::asm::<
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                >(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::load_root_register(
                    &raw mut (*VariableReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::asm::<
                        AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    >((*this).this_))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                );
            }
        }
        VariableReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer {
    #[inline]
    pub unsafe fn call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this: *const Self, mut var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::invalid();
            } else if Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerWasmLoweringReducerMachineOptimizationReducer::output_graph(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>((*this).this_)), idx)) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_root_register(&raw mut (*VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>);
            }
        }
        VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::merge_op_indices_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<WasmRevecReducer> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(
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
                AssemblerWasmRevecReducer::output_graph(VariableReducer::<WasmRevecReducer>::asm::<
                    AssemblerWasmRevecReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<WasmRevecReducer>::asm::<AssemblerWasmRevecReducer>((*this).this_))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                );
            }
        }
        VariableReducer::<WasmRevecReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl VariableReducerBindClosure<WasmShuffleReducer> {
    #[inline]
    pub unsafe fn call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(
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
                AssemblerWasmShuffleReducer::output_graph(VariableReducer::<WasmShuffleReducer>::asm::<
                    AssemblerWasmShuffleReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::load_root_register(
                    &raw mut (*VariableReducer::<WasmShuffleReducer>::asm::<AssemblerWasmShuffleReducer>((*this).this_))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                );
            }
        }
        VariableReducer::<WasmShuffleReducer>::merge_op_indices_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer((*this).this_, predecessors, (*SnapshotTableKeyVariableData::data(&raw mut var)).rep)
    }
}

impl<T: Copy> VariableReducer<BranchEliminationReducer<T>> {
    #[inline]
    pub unsafe fn reduce_goto_5<U: Copy>(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_>
    where
        BranchEliminationReducer<T>: branch_elimination_reducer::ReduceGoto,
        U: Get_3 + OutputGraph,
    {
        let result = <BranchEliminationReducer<T> as branch_elimination_reducer::ReduceGoto>::reduce_goto(
            this as *mut BranchEliminationReducer<T>,
            destination,
            is_backedge,
        );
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
                let pending_phi =
                    Operation::cast_const::<PendingLoopPhiOp>(<U as Get_3>::get(Self::asm::<U>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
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
}

#[cfg(feature = "unittests")]
pub type VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        BranchEliminationReducer<
            MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexGraphEmitter = VariableReducerGetActiveLoopVariablesIndex<
    LateLoadEliminationReducer<EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>>,
>;

pub type VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>,
        >,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>,
    >;

pub type VariableReducerGetActiveLoopVariablesIndexStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer =
    VariableReducerGetActiveLoopVariablesIndex<
        WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    >;

#[cfg(feature = "unittests")]
pub type VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer =
    VariableReducerVariableTable<
        BranchEliminationReducer<
            MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >;

pub type VariableReducerVariableTableEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer =
    VariableReducerVariableTable<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>;

pub type VariableReducerVariableTableEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer =
    VariableReducerVariableTable<
        LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>,
    >;

pub type VariableReducerVariableTableGraphEmitter = VariableReducerVariableTable<
    LateLoadEliminationReducer<EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>>,
>;

pub type VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer =
    VariableReducerVariableTable<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >;

pub type VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    VariableReducerVariableTable<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>,
        >,
    >;

pub type VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer =
    VariableReducerVariableTable<
        RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>,
    >;

pub type VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer =
    VariableReducerVariableTable<
        WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    >;

impl<AfterNext: Copy> OnValueChange<OpIndex, VariableData> for VariableReducerVariableTable<AfterNext> {
    #[inline(always)]
    unsafe fn on_value_change(
        this: *mut Self,
        var: SnapshotTableKeyVariableData,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        VariableReducerVariableTable::<AfterNext>::on_value_change(this, var, old_value, new_value)
    }
}

impl<AfterNext: Copy> Destroy for VariableReducer<AfterNext>
where
    AfterNext: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariableReducer::<AfterNext>::destroy(this) }
}

impl Bind<(), ()> for VariableReducer<AssertTypesReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<AssertTypesReducer>::bind_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<BlockInstrumentationReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<BlockInstrumentationReducer>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()>
    for VariableReducer<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this, new_block) }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducerEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::bind::<ValueNumberingReducerDeadCodeEliminationReducer, (), ()>(this, new_block) }
}

impl Bind<(), ()> for VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::bind::<BranchEliminationReducer<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(this, new_block) }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()>
    for VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<EmitProjectionReducerGraphVisitorGraphVisitor> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<EmitProjectionReducerGraphVisitorGraphVisitor>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<EmitProjectionReducerGraphVisitorReschedulingReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<EmitProjectionReducerGraphVisitorReschedulingReducer>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<IfElseCascadeToSwitchReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<IfElseCascadeToSwitchReducer>::bind_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()>
    for VariableReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<LateEscapeAnalysisReducerStackBottom> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LateEscapeAnalysisReducerStackBottom>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducerGraphEmitter {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducerGraphEmitter::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()>
    for VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this, new_block) }
}

impl Bind<(), ()> for VariableReducer<LoopOptimizationReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoopOptimizationReducer>::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<LoopPeelingReducerAssembler> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoopPeelingReducerAssembler>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<LoopPeelingReducerStackBottom> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoopPeelingReducerStackBottom>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>::bind_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::bind_reducer_base(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<MachineOptimizationReducerBranchEliminationReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<MachineOptimizationReducerBranchEliminationReducer>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this, new_block) }
}

impl Bind<(), ()> for VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<MaglevAssertTypesReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<MaglevAssertTypesReducer>::bind_duplication_optimization_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducer::<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::bind_block::<ValueNumberingReducerWasmLoweringReducer>(this, new_block) }
}

impl Bind<(), ()> for VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::bind_block::<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()> for VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<TypedOptimizationsReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<TypedOptimizationsReducer>::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<WasmInJSInliningReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmInJSInliningReducer>::bind_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(this, new_block)
    }
}

#[cfg(feature = "unittests")]
impl Bind<(), ()>
    for VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::bind_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this, new_block) }
}

impl Bind<(), ()> for VariableReducer<WasmRevecReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmRevecReducer>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(this, new_block)
    }
}

impl Bind<(), ()> for VariableReducer<WasmShuffleReducer> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<WasmShuffleReducer>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(this, new_block)
    }
}

pub type VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer =
    VariableReducerBindClosure<
        RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>,
    >;

pub type VariableReducerBindClosureGraphEmitter = VariableReducerBindClosure<
    LateLoadEliminationReducer<EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>>,
>;

pub type VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer =
    VariableReducerBindClosure<
        WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    >;

pub type VariableReducerBindClosureEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer =
    VariableReducerBindClosure<
        LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>,
    >;

#[cfg(feature = "unittests")]
pub type VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer =
    VariableReducerBindClosure<
        BranchEliminationReducer<
            MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >;

pub type VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    VariableReducerBindClosure<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>,
        >,
    >;

pub type VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer =
    VariableReducerBindClosure<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >;

pub type VariableReducerBindClosureEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer =
    VariableReducerBindClosure<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>;

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<AssertTypesReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<AssertTypesReducer>::call_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<BlockInstrumentationReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<BlockInstrumentationReducer>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_branch_elimination_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData> for VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_branch_elimination_reducer(this, var, predecessors) }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer::call(this, var, predecessors) }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::call(this, var, predecessors) }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_duplication_optimization_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "builtins")]
impl Call<OpIndex, VariableData> for VariableReducerBindClosure<EmitProjectionReducerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerBytecodeHandlerReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<EmitProjectionReducerGraphVisitorGraphVisitor> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerGraphVisitorGraphVisitor>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<EmitProjectionReducerGraphVisitorReschedulingReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerGraphVisitorReschedulingReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerVariableReducer>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData> for VariableReducerBindClosure<EmitProjectionReducerVariableReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducerVariableReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<IfElseCascadeToSwitchReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<IfElseCascadeToSwitchReducer>::call_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<InstructionSelectionNormalizationReducer<EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<LateEscapeAnalysisReducerStackBottom> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LateEscapeAnalysisReducerStackBottom>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureGraphEmitter {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosureGraphEmitter::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_load_store_simplification_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this, var, predecessors) }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<LoopOptimizationReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoopOptimizationReducer>::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData> for VariableReducerBindClosure<LoopPeelingReducerAssembler> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoopPeelingReducerAssembler>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_loop_peeling_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<LoopPeelingReducerStackBottom> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoopPeelingReducerStackBottom>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>::call_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::call_reducer_base(
            this,
            var,
            predecessors,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_lowering_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<MachineOptimizationReducerBranchEliminationReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<MachineOptimizationReducerBranchEliminationReducer>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this, var, predecessors) }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<MachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<MachineOptimizationReducerMemoryOptimizationReducer>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<MaglevAssertTypesReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<MaglevAssertTypesReducer>::call_duplication_optimization_reducer(
            this,
            var,
            predecessors,
        )
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this, var, predecessors) }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_select_lowering_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer> {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosure::<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::call_variable(this, var, predecessors) }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<WasmLoweringReducer<StringEscapeAnalysisReducer>> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::call_variable(
            this,
            var,
            predecessors,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<TypedOptimizationsReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<TypedOptimizationsReducer>::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<WasmInJSInliningReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmInJSInliningReducer>::call_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(this, var, predecessors)
    }
}

#[cfg(feature = "unittests")]
impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData>
    for VariableReducerBindClosure<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer {
    #[inline(always)]
    unsafe fn call(this: *const Self, var: SnapshotTableKeyVariableData, predecessors: ConstVector<OpIndex>) -> OpIndex { VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::call_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this, var, predecessors) }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<WasmRevecReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmRevecReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(this, var, predecessors)
    }
}

impl Call<OpIndex, VariableData> for VariableReducerBindClosure<WasmShuffleReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        var: SnapshotTableKeyVariableData,
        predecessors: ConstVector<OpIndex>,
    ) -> OpIndex {
        VariableReducerBindClosure::<WasmShuffleReducer>::call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(this, var, predecessors)
    }
}

impl<AfterNext: Copy, T: Copy, U: Copy, V: Copy, W: Copy> assembler::ReduceGoto<T, U, V, W>
    for VariableReducer<AfterNext>
where
    U: ReduceOperation_2<UniformReducerAdapterReduceGotoContinuation<T>, V>,
    W: Get + OutputGraph,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> index::V<None_> {
        VariableReducer::<AfterNext>::reduce_goto::<T, U, V, W>(this, destination, is_backedge)
    }
}
