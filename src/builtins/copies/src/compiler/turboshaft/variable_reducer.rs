// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __Cr_optional_Snapshot_1e592, __optional_move_base_4c2e};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_Variable_OpIndex, pair_const_BlockIndex_035c,
};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::intrusive_set::{IntrusiveSet_Variable_fc91, IntrusiveSet_Variable_fc91_iterator};
use crate::src::base::small_vector::{
    SmallVector_OpIndex_32, SmallVector_const_FrameStateOp_ptr_32, base_kInlineSize_ac348,
};
use crate::src::base::vector::{
    VectorOf_265, VectorOf_Vector_const_OpIndex_ref, base_VectorOf_T_256_5c07f, base_VectorOf_T_256_de741,
    base_Vector_d161b,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_5904, GraphEmitter_b11c, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_VariableTable_54a4, SnapshotTableKey, SnapshotTable_OpIndex_VariableData,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducer_Bind_Lambda, VariableReducer_VariableTable,
};
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_BlockIndex_780c, ZoneVector, internal_ZoneVector_Snapshot_9a288,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_BlockIndex_6995;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_BlockIndex_f6c8;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_b5e4;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_567d, raw_hash_set_567d_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl VariableReducer<EmitProjectionReducer_5904> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5510a(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_5904>::turboshaft_ctor_bd660(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_5904>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_5904>::ctor(
            &raw mut (*this).table_,
            Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_e670::input_graph(Self::Asm::<Assembler_e670>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_096ad(this: *mut Self, new_block: *mut Block) {
        Self::SealAndSaveVariableSnapshot(this);
        internal_ZoneVector_Snapshot_9a288::internal_clear_b4641(&raw mut (*this).predecessors_);
        internal_ZoneVector_Snapshot_9a288::internal_reserve_usize_5e1d3(
            &raw mut (*this).predecessors_,
            Block::PredecessorCount(new_block) as usize,
        );
        let range_1 = Block::PredecessorsIterable(new_block);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred = begin_1.op_deref();
            let mut pred_snapshot =
                *GrowingSidetable::<__Cr_optional_Snapshot_1e592, BlockIndex>::detail_op_index_BlockIndex_8a14b(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(pred),
                );
            internal_ZoneVector_Snapshot_9a288::internal_push_back_T_8c5cf(
                &raw mut (*this).predecessors_,
                __Cr_optional_Snapshot_1e592::__Cr_value_f7c19(&raw mut pred_snapshot),
            );
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_T_T_54_e3b37::<SnapshotTable_Snapshot<OpIndex, VariableData>>(
            internal_ZoneVector_Snapshot_9a288::begin(&raw mut (*this).predecessors_),
            internal_ZoneVector_Snapshot_9a288::end(&raw mut (*this).predecessors_),
        );
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_5904> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_54a4::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_57362(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_fc91::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_fc91::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_fc91_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector::<pair_Variable_OpIndex>::new(Assembler_e670::phase_zone(
                    Self::Asm::<Assembler_e670>(this),
                ));
                let mut begin_2 =
                    IntrusiveSet_Variable_fc91::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fc91::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fc91_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fc91_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_ee344(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_ac55c(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fc91_iterator::base_op_inc_f5863(&raw mut begin_2);
                }
                __Cr_optional_695cf::<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>::emplace_efc5(
                    raw_hash_map_b5e4::op_index_BlockIndex_44fc(
                        &raw mut (*this).loop_pending_phis_.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_3e1c5(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_7556::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_2f54b(
                this as *mut UniformReducerAdapter_7556,
                destination,
                is_backedge,
            ),
        );
        if !Block::IsBound(destination) {
            return result;
        }
        // For loops, we have to "fix" the PendingLoopPhis (= replace them with
        // regular loop phis).
        let it = raw_hash_set_567d::find_BlockIndex(
            &raw mut (*this).loop_pending_phis_.base.base.base,
            &Block::index(destination),
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_BlockIndex_6995,
            Hash<BlockIndex>,
            __Cr_equal_to_7c429<BlockIndex>,
            pair_const_BlockIndex_035c,
            map_slot_type_BlockIndex_f6c8,
        >(
            &raw const it,
            &raw_hash_set_567d::end::<map_slot_type_BlockIndex_f6c8>(
                &raw mut (*this).loop_pending_phis_.base.base.base,
            ),
        ) {
            let range_1 =
                __Cr_optional_695cf::<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>::__Cr_value_cdb01(
                    &raw mut (*raw_hash_set_567d_iterator::op_arrow(&raw const it)).second,
                );
            for at_1 in rt::each(
                ZoneVector::<pair_Variable_OpIndex>::begin(range_1),
                ZoneVector::<pair_Variable_OpIndex>::end(range_1),
            ) {
                let mut parts = *at_1;
                let var = __Cr_get_T_610_8d36b::<
                    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
                    OpIndex,
                >(&raw mut parts);
                let pending_phi_idx = __Cr_get_T_610_04e97::<
                    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
                    OpIndex,
                >(&raw mut parts);
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_e670::Get(
                    Self::Asm::<Assembler_e670>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)),
                    *pending_phi_idx,
                    VectorOf_265::<OpIndex>(initializer_list::<OpIndex> {
                        __begin_: &[PendingLoopPhiOp::first(pending_phi), Self::GetVariable(this, *var)]
                            as *const [OpIndex; 2] as *const OpIndex,
                        __size_: 2,
                    }),
                    (*pending_phi).rep,
                );
            }
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_ac55c(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_e670::generating_unreachable_operations(Self::Asm::<Assembler_e670>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_54a4::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_12ad0(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), *inputs.op_index(0)),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_98e59(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_98e59(
        this: *mut Self,
        frame_states_indices: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        rt::local!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor::<{ base_kInlineSize_ac348 }>(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::base_reserve_usize_1a041(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast::<FrameStateOp>(Graph::Get(
                    Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::local!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor::<{ base_kInlineSize_ac348 }>(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)));
            let mut all_parent_frame_states_are_the_same = true;
            for frame_state in rt::values(
                SmallVector_const_FrameStateOp_ptr_32::begin(frame_states),
                SmallVector_const_FrameStateOp_ptr_32::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                    &raw mut indices_to_merge,
                    &mut FrameStateOp::parent_frame_state(frame_state).base,
                );
                all_parent_frame_states_are_the_same = all_parent_frame_states_are_the_same
                    && FrameStateOp::parent_frame_state(first_frame)
                        .base
                        .op_eq(FrameStateOp::parent_frame_state(frame_state).base);
            }
            if all_parent_frame_states_are_the_same {
                SmallVector_OpIndex_32::push_back(new_inputs, FrameStateOp::parent_frame_state(first_frame).base);
            } else {
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_98e59(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                );
                SmallVector_OpIndex_32::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge =
                ZoneVector::<OpIndex>::new(Assembler_e670::phase_zone(Self::Asm::<Assembler_e670>(this)));
            let mut all_inputs_are_the_same = true;
            for frame_state in rt::values(
                SmallVector_const_FrameStateOp_ptr_32::begin(frame_states),
                SmallVector_const_FrameStateOp_ptr_32::end(frame_states),
            ) {
                ZoneVector::<OpIndex>::internal_push_back_T_8c5cf(
                    &raw mut indices_to_merge,
                    &FrameStateOp::state_value(frame_state, i as usize),
                );
                all_inputs_are_the_same = all_inputs_are_the_same
                    && FrameStateOp::state_value(first_frame, i as usize)
                        .op_eq(FrameStateOp::state_value(frame_state, i as usize));
            }
            if all_inputs_are_the_same {
                // This input does not need to be merged, since its identical for all of
                // the frame states.
                SmallVector_OpIndex_32::push_back(new_inputs, FrameStateOp::state_value(first_frame, i as usize));
            } else {
                let rep = FrameStateOp::state_value_rep(first_frame, i as usize);
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_12ad0(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_e9331(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_5904> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_2cf40(
        this: *const Self,
        mut var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        predecessors: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<
                { OperationT::<LoadRootRegisterOp>::turboshaft_opcode_35b16 },
            >(Graph::Get(
                Assembler_e670::output_graph(VariableReducer::<EmitProjectionReducer_5904>::Asm::<Assembler_e670>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadRootRegister_297a1(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_5904>::Asm::<Assembler_e670>((*this).this_))
                        .base_NumberBuiltinsReducer_5626
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
            }
        }
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_12ad0((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}
