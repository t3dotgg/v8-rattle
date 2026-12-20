// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::imports::cout;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::intrusive_set::IntrusiveSetIndex;
use crate::src::base::small_vector::{SmallVector_OpIndex_32, SmallVector_const_FrameStateOp_ptr_32};
use crate::src::base::vector::{
    VectorOf_OpIndex, VectorOf_SmallVector_OpIndex_32_ref, VectorOf_Vector_const_OpIndex_ref, Vector_const_OpIndex,
    base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_d6605,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_6db1a,
};
use crate::src::builtins::copies::src::base::intrusive_set::{
    IntrusiveSet_Variable_fc91, IntrusiveSet_Variable_fc91_iterator,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{AssemblerOpInterface_4a7d, Assembler_e670};
use crate::src::builtins::copies::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer_6e09;
use crate::src::builtins::copies::src::compiler::turboshaft::snapshot_table::ChangeTrackingSnapshotTable_VariableTable_54a4;
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::builtins::copies::src::zone::zone_containers::ZoneIntrusiveSet_Variable_3d75;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{OpIndex, V_Any, V_None_};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, PendingLoopPhiOp, VariableData};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda,
    turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e,
};
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTable_OpIndex_VariableData, Variable};
use crate::src::copies::lib::__algorithm::reverse::__Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_eac9a;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Snapshot_1e592, optional_ZoneVector_pair_Variable_OpIndex,
};
use crate::src::copies::lib::__utility::pair::{get_0_Variable_OpIndex, get_1_Variable_OpIndex, pair_Variable_OpIndex};
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_b5e4;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_3c684, raw_hash_set_567d, raw_hash_set_567d_iterator,
};
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_BlockIndex_780c, ZoneVector_OpIndex, ZoneVector_pair_Variable_OpIndex,
    internal_ZoneVector_Snapshot_9a288,
};

// VariableReducer always adds a RequiredOptimizationReducer, because phis
// with constant inputs introduced by `VariableReducer` need to be eliminated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9797 {
    pub base: RequiredOptimizationReducer_6e09,
    pub table_: VariableReducer_9797_VariableTable,
    pub current_block_: *const Block,
    pub block_to_snapshot_mapping_: turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e,
    pub is_temporary_: bool,
    // Tracks the number of variables that have been created.
    pub variable_count_: u32,
    pub too_many_variables_bailouts_count_: u32,
    // {predecessors_} is used during merging, but we use an instance variable for
    // it, in order to save memory and not reallocate it for each merge.
    pub predecessors_: internal_ZoneVector_Snapshot_9a288,
    // Map from loop headers to the pending loop phis in these headers which have
    // to be patched on backedges.
    pub loop_pending_phis_: ZoneAbslFlatHashMap_BlockIndex_780c,
}

impl VariableReducer_9797 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_6e09::ctor(this as *mut RequiredOptimizationReducer_6e09);
        VariableReducer_9797_VariableTable::ctor(&raw mut (*this).table_, Assembler_e670::phase_zone(Self::Asm(this)));
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_e670::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_e670::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(Assembler_e670::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_e670::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9797_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

impl VariableReducer_9797_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9797_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_54a4,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_3d75,
}

impl VariableReducer_9797_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_54a4::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_54a4,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_54a4::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_54a4,
            zone,
        );
        ZoneIntrusiveSet_Variable_3d75::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_9797_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_fc91::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_fc91::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_9797 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).too_many_variables_bailouts_count_ != 0 && (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"Bailing out from block cloning ".as_ptr()),
                            (*this).too_many_variables_bailouts_count_,
                        ),
                        c" time".as_ptr(),
                    ),
                    if (*this).too_many_variables_bailouts_count_ > 1 { c"s".as_ptr() } else { rt::EMPTY.as_ptr() },
                ),
                c"\n".as_ptr(),
            );
        }
        ZoneAbslFlatHashMap_BlockIndex_780c::dtor(&raw mut (*this).loop_pending_phis_);
        VariableReducer_9797_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_6e09::dtor(this as *mut RequiredOptimizationReducer_6e09);
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        Self::SealAndSaveVariableSnapshot(this);
        internal_ZoneVector_Snapshot_9a288::clear(&raw mut (*this).predecessors_);
        internal_ZoneVector_Snapshot_9a288::reserve(
            &raw mut (*this).predecessors_,
            Block::PredecessorCount(new_block) as usize,
        );
        let range_1 = Block::PredecessorsIterable(new_block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let pred: *const Block = begin_1.op_deref();
            let mut pred_snapshot = *detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(pred),
            );
            internal_ZoneVector_Snapshot_9a288::push_back(
                &raw mut (*this).predecessors_,
                __Cr_optional_Snapshot_1e592::value(&raw mut pred_snapshot),
            );
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_eac9a(
            internal_ZoneVector_Snapshot_9a288::begin(&raw mut (*this).predecessors_),
            internal_ZoneVector_Snapshot_9a288::end(&raw mut (*this).predecessors_),
        );
        let merge_variables = VariableReducer_9797_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_54a4::StartNewSnapshot_Lambda(
            &raw mut (*this).table_.base,
            base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_6db1a(&raw mut (*this).predecessors_)
                .to_Vector_const_Snapshot_Snapshot(),
            &raw const merge_variables,
        );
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
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_e670::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_fc91::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fc91::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fc91_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fc91_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_4a7d::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fc91_iterator::op_inc(&raw mut begin_2);
                }
                optional_ZoneVector_pair_Variable_OpIndex::emplace_efc5(
                    raw_hash_map_b5e4::op_index_BlockIndex_44fc(
                        &raw mut (*this).loop_pending_phis_.base.base,
                        &mut Block::index(new_block),
                    ),
                    &raw mut pending_phis,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9797_Bind_Lambda {
    pub this_: *mut VariableReducer_9797,
}

impl VariableReducer_9797_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_e670::output_graph(VariableReducer_9797::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_4a7d::LoadRootRegister(
                    &raw mut (*VariableReducer_9797::Asm((*this).this_))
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
        VariableReducer_9797::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_9797 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_7556::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_7556,
            destination,
            is_backedge,
        ));
        if !Block::IsBound(destination) {
            return result;
        }
        let it = raw_hash_set_567d::find_BlockIndex(
            &raw mut (*this).loop_pending_phis_.base.base.base,
            &Block::index(destination),
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_3c684(
            &raw const it,
            &raw_hash_set_567d::end(&raw mut (*this).loop_pending_phis_.base.base.base),
        ) {
            let range_1: *mut ZoneVector_pair_Variable_OpIndex = optional_ZoneVector_pair_Variable_OpIndex::value(
                &raw mut (*raw_hash_set_567d_iterator::op_arrow(&raw const it)).second,
            );
            for at_1 in rt::each(
                ZoneVector_pair_Variable_OpIndex::begin(range_1),
                ZoneVector_pair_Variable_OpIndex::end(range_1),
            ) {
                let mut parts = *at_1;
                let var: *mut Variable = get_0_Variable_OpIndex(&raw mut parts);
                let pending_phi_idx: *mut OpIndex = get_1_Variable_OpIndex(&raw mut parts);
                let pending_phi: *const PendingLoopPhiOp =
                    Operation::Cast_PendingLoopPhiOp_const(Assembler_e670::Get(Self::Asm(this), *pending_phi_idx));
                Graph::Replace_PhiOp_9800(
                    Assembler_e670::output_graph(Self::Asm(this)),
                    *pending_phi_idx,
                    VectorOf_OpIndex(initializer_list_OpIndex {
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
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }

    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_54a4::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_54a4::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }

    // SealAndSaveVariableSnapshot seals the current snapshot, and stores it in
    // {block_to_snapshot_mapping_}, so that it can be used for later merging.
    #[inline]
    pub unsafe fn SealAndSaveVariableSnapshot(this: *mut Self) {
        if SnapshotTable_OpIndex_VariableData::IsSealed(&raw mut (*this).table_.base.base) {
            return;
        }
        let a_1 = SnapshotTable_OpIndex_VariableData::Seal(&raw mut (*this).table_.base.base);
        __Cr_optional_Snapshot_1e592::op_assign_Snapshot_0(
            detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda::op_index(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index((*this).current_block_),
            ),
            a_1,
        );
        (*this).current_block_ = std::ptr::null::<Block>();
    }

    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_4a7d::Phi(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_e670::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_e670::phase_zone(Self::Asm(this)));
            let mut all_parent_frame_states_are_the_same: bool = true;
            for frame_state in rt::values(
                SmallVector_const_FrameStateOp_ptr_32::begin(frame_states),
                SmallVector_const_FrameStateOp_ptr_32::end(frame_states),
            ) {
                ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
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
                let merged_parent_frame_state = Self::MergeFrameState(
                    this,
                    base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_d6605(&raw mut indices_to_merge)
                        .to_Vector_const_OpIndex_OpIndex(),
                );
                SmallVector_OpIndex_32::push_back(new_inputs, merged_parent_frame_state);
            }
        }
        // Merging the state values.
        let mut i: i32 = 0;
        while i < FrameStateOp::state_values_count(first_frame) as i32 {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_e670::phase_zone(Self::Asm(this)));
            let mut all_inputs_are_the_same: bool = true;
            for frame_state in rt::values(
                SmallVector_const_FrameStateOp_ptr_32::begin(frame_states),
                SmallVector_const_FrameStateOp_ptr_32::end(frame_states),
            ) {
                ZoneVector_OpIndex::internal_push_back_OpIndex_ref_57b10(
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
                let new_input = Self::MergeOpIndices(
                    this,
                    base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_d6605(&raw mut indices_to_merge)
                        .to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface_4a7d::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}
