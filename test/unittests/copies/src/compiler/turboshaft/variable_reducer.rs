// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::functional::equal_to;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::OptionalVariable;
use crate::lib::utility::pair;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{Operation, PendingLoopPhiOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl
    VariableReducer<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_goto_assembler(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        let result = BranchEliminationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
        >::reduce_goto(
            this as *mut BranchEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>,
            >,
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
                let pending_phi = Operation::cast::<PendingLoopPhiOp>(AssemblerBranchEliminationReducer::get(
                    Self::asm::<AssemblerBranchEliminationReducer>(this),
                    pending_phi_idx,
                ));
                Graph::replace::<RegisterRepresentation>(
                    AssemblerBranchEliminationReducer::output_graph(Self::asm::<AssemblerBranchEliminationReducer>(
                        this,
                    )),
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
    pub unsafe fn reduce_goto_stack_bottom(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        let result = BranchEliminationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >::reduce_goto(
            this as *mut BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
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
                let pending_phi = Operation::cast::<PendingLoopPhiOp>(
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::get(
                        Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this),
                        pending_phi_idx,
                    ),
                );
                Graph::replace::<RegisterRepresentation>(
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(
                        this
                    )),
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
}
