// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::imports::cout;
use crate::lib::algorithm::reverse;
use crate::lib::functional::equal_to;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalVariable, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::pair;
use crate::src::base::intrusive_set::{IntrusiveSet, IntrusiveSetIndex, IntrusiveSetIterator};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list, vector_of_op_index};
use crate::src::compiler::turboshaft::{index, uniform_reducer_adapter};
use crate::src::compiler::turboshaft::assembler::{
    Asm_2, AssemblerData, AssemblerOpInterface, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer, CurrentOperationOrigin, EmitProjectionReducer,
    FinalizeBlock, GeneratingUnreachableOperations, GraphEmitter, InputGraph, LoadRootRegister, OutputGraph,
    PendingLoopPhiOpIndex, PhiOpIndex, ReducerBase, StackBottom, WrapInTupleIfNeeded_2,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, Construct, Destroy, PhaseZone,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, AnyFrameState, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{Bind, LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, ne};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetableSnapshotTableSnapshot};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, OnValueChange, SnapshotTableOpIndexVariableData, SnapshotTableSnapshot, Variable,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapVariable, ZoneIntrusiveSet, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceGotoContinuation, ReduceOperationWith2ArgsBlock};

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
    pub current_block: *const Block,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional<SnapshotTableSnapshot<OpIndex, VariableData>>>,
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

impl<AfterNext: Copy> VariableReducer<AfterNext> {
    #[inline]
    pub unsafe fn construct<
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
    >(
        this: *mut Self,
    ) where
        AfterNext: Construct<W, X, Z, T2, T2_2, T2_3, (), (), (), ()>,
        T: PhaseZone + InputGraph,
    {
        RequiredOptimizationReducer::<AfterNext>::construct::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this as *mut RequiredOptimizationReducer<AfterNext>,
        );
        VariableTable::<AfterNext>::construct(
            &raw mut (*this).table,
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
        (*this).current_block = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping =
            GrowingBlockSidetable::<optional<SnapshotTableSnapshot<OpIndex, VariableData>>>::with_size(
                Graph::block_count(<T as InputGraph>::input_graph(Self::asm::<T>(this))) as usize,
                optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::from_nullopt_t(NULLOPT),
                <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            );
        (*this).is_temporary = false;
        (*this).variable_count = 0;
        (*this).too_many_variables_bailouts_count = 0;
        (*this).predecessors = ZoneVector::<SnapshotTableSnapshot<OpIndex, VariableData>>::new(
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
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
        if (*this).too_many_variables_bailouts_count != 0 && V8_FLAGS.trace_turbo_bailouts.to_bool() {
            print_str(
                print_str(
                    print_str(
                        ostream::shl_u32(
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
        VariableTable::<AfterNext>::destroy(&raw mut (*this).table);
        RequiredOptimizationReducer::<AfterNext>::destroy(this as *mut RequiredOptimizationReducer<AfterNext>);
    }

    #[cfg(not(feature = "libv8.so"))]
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
    >(
        this: *mut Self,
        new_block: *mut Block,
    ) where
        T: Bind<W, Z, T2, (), (), (), (), (), (), (), ()>,
        U: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            LoadRootRegister + PhiOpIndex<T2_2, T2_3, T2_4> + FrameState<AnyFrameState> + PendingLoopPhiOpIndex,
    {
        <T as Bind<W, Z, T2, (), (), (), (), (), (), (), ()>>::bind(this as *mut T, new_block);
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
            Self::merge_op_indices::<U, V, T2_2, T2_3, T2_4>(this, predecessors, (*Variable::data(&raw mut var)).rep)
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn bind<T: Copy, U: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            LoadRootRegister + PhiOpIndex<(), (), ()> + FrameState<AnyFrameState> + PendingLoopPhiOpIndex,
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
            Self::merge_op_indices::<T, U, (), (), ()>(this, predecessors, (*Variable::data(&raw mut var)).rep)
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
                    let pending_loop_phi = V::<Any>::from_op_index(<AssemblerOpInterface<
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_goto_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        V: Get + OutputGraph,
        W: ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<U>, X, Y>,
    {
        let result = index::V::<None_>::from_op_index(UniformReducerAdapter::<T>::reduce_goto_2::<U, W, X, Y>(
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
                    Operation::cast::<PendingLoopPhiOp>(<V as Get>::get(Self::asm::<V>(this), pending_phi_idx));
                Graph::replace::<RegisterRepresentation>(
                    <V as OutputGraph>::output_graph(Self::asm::<V>(this)),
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_goto<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        U: Get + OutputGraph,
        V: ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<T>, W, X>,
    {
        let result = index::V::<None_>::from_op_index(UniformReducerAdapter::<T>::reduce_goto::<V, W, X>(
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_goto_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> index::V<None_>
    where
        T: uniform_reducer_adapter::ReduceGoto<V, W, X, Y, W>,
        U: Get + OutputGraph,
    {
        let result = <T as uniform_reducer_adapter::ReduceGoto<V, W, X, Y, W>>::reduce_goto(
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
    pub unsafe fn get_variable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTableOpIndexVariableData::get(&raw const (*this).table.base.base, var)
    }

    #[inline]
    pub unsafe fn get_predecessor_value(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTableOpIndexVariableData::get_predecessor_value(
            &raw mut (*this).table.base.base,
            var,
            predecessor_index,
        )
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
    pub unsafe fn set_variable<T: Copy>(this: *mut Self, var: Variable, new_index: OpIndex)
    where
        T: GeneratingUnreachableOperations,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm::<T>(this)) {
            return;
        }
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::set(
            &raw mut (*this).table.base,
            var,
            new_index,
        );
    }

    #[inline]
    pub unsafe fn new_loop_invariant_variable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count = (*this).variable_count.wrapping_add(1);
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::new_key::<16>(
            &raw mut (*this).table.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    #[inline]
    pub unsafe fn new_variable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count = (*this).variable_count.wrapping_add(1);
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::new_key::<16>(
            &raw mut (*this).table.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::invalid(),
        )
    }

    /// seal_and_save_variable_snapshot seals the current snapshot, and stores it in
    /// {block_to_snapshot_mapping}, so that it can be used for later merging.
    #[inline]
    pub unsafe fn seal_and_save_variable_snapshot(this: *mut Self) {
        if SnapshotTableOpIndexVariableData::is_sealed(&raw mut (*this).table.base.base) {
            return;
        }
        let a = SnapshotTableOpIndexVariableData::seal(&raw mut (*this).table.base.base);
        optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::assign_v(
            GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index((*this).current_block),
            ),
            a,
        );
        (*this).current_block = std::ptr::null::<Block>();
    }

    #[inline]
    pub unsafe fn merge_op_indices<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            PhiOpIndex<V, W, X> + FrameState<AnyFrameState>,
        T: OutputGraph + PhaseZone,
    {
        if ne(maybe_rep, MaybeRegisterRepresentation::none()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as PhiOpIndex<V, W, X>>::phi(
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
            Self::merge_frame_state::<T, U, V, W, X>(this, inputs)
        } else {
            OpIndex::invalid()
        }
    }

    #[inline]
    pub unsafe fn merge_frame_state<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        frame_states_indices: ConstVector<OpIndex>,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            FrameState<AnyFrameState> + PhiOpIndex<V, W, X>,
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
                let merged_parent_frame_state = Self::merge_frame_state::<T, U, V, W, X>(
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
                let new_input = Self::merge_op_indices::<T, U, V, W, X>(
                    this,
                    vector_of::<ZoneVector<OpIndex>, OpIndex>(&raw mut indices_to_merge).to_op_index_vector(),
                    rep.base,
                );
                <SmallVector<OpIndex, 32>>::push_back(new_inputs, new_input);
            }
            i += 1;
        }
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as FrameState<AnyFrameState>>::frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            vector_of::<SmallVector<OpIndex, 32>, OpIndex>(new_inputs).to_op_index_vector(),
            (*first_frame).inlined,
            (*first_frame).data,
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

pub type VariableReducerBranchEliminationReducer = VariableReducer<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

pub type VariableReducerMemoryOptimizationReducer = VariableReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

pub type VariableReducerMachineOptimizationReducerSelectLoweringReducer = VariableReducer<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

impl<AfterNext: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    Construct<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for VariableReducer<AfterNext>
where
    AfterNext: Construct<W, X, Z, T2, T2_2, T2_3, (), (), (), ()>,
    T: PhaseZone + InputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        VariableReducer::<AfterNext>::construct::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetActiveLoopVariablesIndex<AfterNext> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<AfterNext>,
}

impl<AfterNext: Copy> GetActiveLoopVariablesIndex<AfterNext> {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTable<AfterNext> {
    pub base: ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>,
    pub active_loop_variables: ZoneIntrusiveSet<Variable, GetActiveLoopVariablesIndex<AfterNext>>,
    pub _of: std::marker::PhantomData<AfterNext>,
}

impl<AfterNext: Copy> VariableTable<AfterNext> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::construct(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex>,
            zone,
        );
        ZoneIntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::construct(
            &raw mut (*this).active_loop_variables,
            zone,
            GetActiveLoopVariablesIndex::<AfterNext> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn on_value_change(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::remove(
                &raw mut (*this).active_loop_variables.base,
                var,
            );
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<AfterNext>>::add(
                &raw mut (*this).active_loop_variables.base,
                var,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <ChangeTrackingSnapshotTable<VariableTable<AfterNext>, OpIndex>>::destroy::<16, 16>(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex>,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> VariableReducer<BranchEliminationReducer<T>> {
    #[inline]
    pub unsafe fn bind_3<U: Copy, V: Copy>(this: *mut Self, new_block: *mut Block)
    where
        U: OutputGraph
            + GeneratingUnreachableOperations
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone,
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>:
            Asm_2<U> + WrapInTupleIfNeeded_2<LoadRootRegisterOp> + WrapInTupleIfNeeded_2<PendingLoopPhiOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            PhiOpIndex<(), (), ()> + FrameState<AnyFrameState>,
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
            Self::merge_op_indices::<U, V, (), (), ()>(this, predecessors, (*Variable::data(&raw mut var)).rep)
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

impl VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline]
    pub unsafe fn restore_temporary_variable_snapshot_after(this: *mut Self, block: *const Block) {
        <ChangeTrackingSnapshotTable<VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>, OpIndex>>::start_new_snapshot_snapshot_table_snapshot(&raw mut (*this).table.base, *optional::<SnapshotTableSnapshot<OpIndex, VariableData>>::deref_mut(GrowingSidetableSnapshotTableSnapshot::index(&raw mut (*this).block_to_snapshot_mapping.base, Block::index(block))));
        (*this).is_temporary = true;
    }

    #[inline]
    pub unsafe fn close_temporary_variable_snapshot(this: *mut Self) {
        SnapshotTableOpIndexVariableData::seal(&raw mut (*this).table.base.base);
        (*this).is_temporary = false;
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

impl<AfterNext: Copy> OnValueChange<OpIndex, VariableData> for VariableTable<AfterNext> {
    #[inline(always)]
    unsafe fn on_value_change(this: *mut Self, var: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableTable::<AfterNext>::on_value_change(this, var, old_value, new_value)
    }
}

impl<AfterNext: Copy> Destroy for VariableReducer<AfterNext>
where
    AfterNext: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariableReducer::<AfterNext>::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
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
> Bind<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4> for VariableReducer<AfterNext>
where
    T: Bind<W, Z, T2, (), (), (), (), (), (), (), ()>,
    U: OutputGraph + PhaseZone + GeneratingUnreachableOperations,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        LoadRootRegister + PhiOpIndex<T2_2, T2_3, T2_4> + FrameState<AnyFrameState> + PendingLoopPhiOpIndex,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<AfterNext>::bind_2::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(this, new_block)
    }
}

pub trait ReduceGoto: Sized {
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex;
}

#[cfg(not(feature = "libv8.so"))]
impl<AfterNext: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> uniform_reducer_adapter::ReduceGoto<T, U, V, W, X>
    for VariableReducer<AfterNext>
where
    U: Get + OutputGraph,
    V: ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<T>, W, X>,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> index::V<None_> {
        VariableReducer::<AfterNext>::reduce_goto::<T, U, V, W, X>(this, destination, is_backedge)
    }
}

pub trait FrameState<FrameStateType>: Sized {
    unsafe fn frame_state(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V<FrameStateType>;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/variable_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
