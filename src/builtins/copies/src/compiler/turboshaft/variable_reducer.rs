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
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterfaceBytecodeHandlerReducer, EmitProjectionReducer};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{Operation, PendingLoopPhiOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorBlockIndex, RawHashSetVariable, ne_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>> {
    #[inline]
    pub unsafe fn reduce_goto_5(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        let result = V::<None_>::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_goto_4(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>,
                destination,
                is_backedge,
            ),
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
                let pending_phi = Operation::cast::<PendingLoopPhiOp>(AssemblerBytecodeHandlerReducer::get(
                    Self::asm::<AssemblerBytecodeHandlerReducer>(this),
                    pending_phi_idx,
                ));
                Graph::replace::<RegisterRepresentation>(
                    AssemblerBytecodeHandlerReducer::output_graph(Self::asm::<AssemblerBytecodeHandlerReducer>(this)),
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
