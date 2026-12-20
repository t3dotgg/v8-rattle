// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __Cr_optional_Snapshot_1e592, __optional_move_base_4c2e};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_Variable_OpIndex, pair_const_BlockIndex_035c,
};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::intrusive_set::{
    IntrusiveSet_Variable_14fb, IntrusiveSet_Variable_14fb_iterator, IntrusiveSet_Variable_229d,
    IntrusiveSet_Variable_229d_iterator, IntrusiveSet_Variable_3c00, IntrusiveSet_Variable_3c00_iterator,
    IntrusiveSet_Variable_43bc, IntrusiveSet_Variable_43bc_iterator, IntrusiveSet_Variable_4429,
    IntrusiveSet_Variable_4429_iterator, IntrusiveSet_Variable_53cb, IntrusiveSet_Variable_53cb_iterator,
    IntrusiveSet_Variable_5e5a, IntrusiveSet_Variable_5e5a_iterator, IntrusiveSet_Variable_92ed,
    IntrusiveSet_Variable_92ed_iterator, IntrusiveSet_Variable_94b6, IntrusiveSet_Variable_94b6_iterator,
    IntrusiveSet_Variable_989c, IntrusiveSet_Variable_989c_iterator, IntrusiveSet_Variable_999d,
    IntrusiveSet_Variable_999d_iterator, IntrusiveSet_Variable_bb63, IntrusiveSet_Variable_bb63_iterator,
    IntrusiveSet_Variable_c882, IntrusiveSet_Variable_c882_iterator, IntrusiveSet_Variable_ca20,
    IntrusiveSet_Variable_ca20_iterator, IntrusiveSet_Variable_f279, IntrusiveSet_Variable_f279_iterator,
};
use crate::src::base::small_vector::{
    SmallVector_OpIndex_32, SmallVector_const_FrameStateOp_ptr_32, base_kInlineSize_ac348,
};
use crate::src::base::vector::{
    VectorOf_265, VectorOf_Vector_const_OpIndex_ref, base_VectorOf_T_256_5c07f, base_VectorOf_T_256_de741,
    base_Vector_d161b,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer, EmitProjectionReducer_1d92, EmitProjectionReducer_2ea3,
    EmitProjectionReducer_31bb, EmitProjectionReducer_3397, EmitProjectionReducer_4497, EmitProjectionReducer_5868,
    EmitProjectionReducer_6235, EmitProjectionReducer_6aec, EmitProjectionReducer_89b7, EmitProjectionReducer_a2c5,
    EmitProjectionReducer_a72d, EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2, GraphEmitter_2364,
    GraphEmitter_4d23, GraphEmitter_5b2e, GraphEmitter_6c60, GraphEmitter_9147, GraphEmitter_95e7, GraphEmitter_a5d8,
    GraphEmitter_a94d, GraphEmitter_b0cf, GraphEmitter_b1b8, GraphEmitter_ba5e, GraphEmitter_c6a5, GraphEmitter_d201,
    GraphEmitter_d273, GraphEmitter_dc67, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer, RequiredOptimizationReducer_475a,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_VariableTable_02e0, ChangeTrackingSnapshotTable_VariableTable_140a,
    ChangeTrackingSnapshotTable_VariableTable_1d70, ChangeTrackingSnapshotTable_VariableTable_22e3,
    ChangeTrackingSnapshotTable_VariableTable_5dca, ChangeTrackingSnapshotTable_VariableTable_80a0,
    ChangeTrackingSnapshotTable_VariableTable_8625, ChangeTrackingSnapshotTable_VariableTable_913f,
    ChangeTrackingSnapshotTable_VariableTable_a73b, ChangeTrackingSnapshotTable_VariableTable_b9b5,
    ChangeTrackingSnapshotTable_VariableTable_bcb9, ChangeTrackingSnapshotTable_VariableTable_dede,
    ChangeTrackingSnapshotTable_VariableTable_e49d, ChangeTrackingSnapshotTable_VariableTable_ee6a,
    ChangeTrackingSnapshotTable_VariableTable_f1da, SnapshotTableKey, SnapshotTable_OpIndex_VariableData,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_0981, UniformReducerAdapter_09ef, UniformReducerAdapter_1313,
    UniformReducerAdapter_1add, UniformReducerAdapter_1d3d, UniformReducerAdapter_81df, UniformReducerAdapter_898c,
    UniformReducerAdapter_8c77, UniformReducerAdapter_97a1, UniformReducerAdapter_c8d0, UniformReducerAdapter_ef05,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducer_2c3b, VariableReducer_2c3b_Bind_Lambda, VariableReducer_2c3b_VariableTable,
    VariableReducer_Bind_Lambda, VariableReducer_VariableTable,
};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_BlockIndex_780c, ZoneVector, internal_ZoneVector_Snapshot_9a288,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, Assembler_VariableReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_BlockIndex_6995;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_BlockIndex_f6c8;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_b5e4;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_567d, raw_hash_set_567d_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl VariableReducer<BranchEliminationReducer<EmitProjectionReducer_a72d>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_b8eb6(this: *mut Self) {
        RequiredOptimizationReducer::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_ctor_19afc(
            this as *mut RequiredOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
        );
        VariableReducer_VariableTable::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_d67f,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_83a05(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_dtor_fae7e(
            this as *mut RequiredOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_7dd6a(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<EmitProjectionReducer_a72d>::turboshaft_Bind_Block_ptr_ffa3d(
            this as *mut BranchEliminationReducer<EmitProjectionReducer_a72d>,
            new_block,
        );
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<BranchEliminationReducer<EmitProjectionReducer_a72d>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_f1da::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_298fa(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_999d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_999d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_999d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_d67f,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_999d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_999d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_999d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_999d_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_3f10c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_ed958(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_999d_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_5c364(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = BranchEliminationReducer::<EmitProjectionReducer_a72d>::turboshaft_ReduceGoto_Block_ptr_bool_9f35e(
            this as *mut BranchEliminationReducer<EmitProjectionReducer_a72d>,
            destination,
            is_backedge,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_d67f::Get(
                    Self::Asm::<Assembler_GraphVisitor_d67f>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_01afb(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_d67f::input_graph(Self::Asm::<
            Assembler_GraphVisitor_d67f,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_ed958(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_d67f::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_d67f>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_f1da::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3aa3f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_30004(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f55aa(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_f55aa(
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
                    Assembler_GraphVisitor_d67f::output_graph(Self::Asm::<Assembler_GraphVisitor_d67f>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_d67f,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f55aa(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_d67f,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3aa3f(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_1e9f7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn turboshaft_ctor_d6c30(this: *mut Self) {
        RequiredOptimizationReducer_475a::turboshaft_ctor_ee6e3(this as *mut RequiredOptimizationReducer_475a);
        VariableReducer_2c3b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_edd0,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_7bb0c(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_2c3b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_475a::turboshaft_dtor_f25a7(this as *mut RequiredOptimizationReducer_475a);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_b66af(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_Bind_Block_ptr_d129a(this as *mut BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>, new_block);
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
        let merge_variables = VariableReducer_2c3b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_140a::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_985e0(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_f279::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_f279::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_f279_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_edd0,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_f279::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_f279::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_f279_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_f279_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_025bd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_5dfbb(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_f279_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_3591a(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_ReduceGoto_Block_ptr_bool_4a7c3(this as *mut BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>, destination, is_backedge);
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_edd0::Get(
                    Self::Asm::<Assembler_GraphVisitor_edd0>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_0b60d(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_edd0::input_graph(Self::Asm::<
            Assembler_GraphVisitor_edd0,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_5dfbb(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_edd0::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_edd0>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_140a::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7e514(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_b8393(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_ea9d9(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_ea9d9(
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
                    Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_edd0,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_ea9d9(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_edd0,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7e514(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5bf14(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_4b15d(this: *mut Self) {
        RequiredOptimizationReducer::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::turboshaft_ctor_f6e85(
            this as *mut RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
        );
        VariableReducer_VariableTable::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_1320::input_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_1320,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_e4e48(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::turboshaft_dtor_791de(
            this as *mut RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_fc009(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_22e3::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_5b389(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_229d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_229d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_229d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_1320,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_229d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_229d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_229d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_229d_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_a5d8>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_85d94(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_916ed(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_229d_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_2fca6(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<EmitProjectionReducer_6aec>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_7faec(this as *mut UniformReducerAdapter<EmitProjectionReducer_6aec>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_1320::Get(
                    Self::Asm::<Assembler_GraphVisitor_1320>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_1320::output_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_7d26a(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_1320::input_graph(Self::Asm::<
            Assembler_GraphVisitor_1320,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_916ed(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_1320::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_1320>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_22e3::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_bf9de(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_a5d8>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_37749(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_1320::output_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_256d2(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_256d2(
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
                    Assembler_GraphVisitor_1320::output_graph(Self::Asm::<Assembler_GraphVisitor_1320>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_1320,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_256d2(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_1320,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_bf9de(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a5d8>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_2955d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_19bf1(this: *mut Self) {
        RequiredOptimizationReducer::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_ctor_25d9e(this as *mut RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>);
        VariableReducer_VariableTable::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_7f3a,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_9aacd(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_dtor_3638e(this as *mut RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_bf272(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bcb9::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_5b6d3(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_94b6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_94b6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_94b6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_7f3a,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_94b6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_94b6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_94b6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_94b6_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_00bf6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_11fd0(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_94b6_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_18565(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_ef05::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_f5799(
                this as *mut UniformReducerAdapter_ef05,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_7f3a::Get(
                    Self::Asm::<Assembler_GraphVisitor_7f3a>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_7f3a::output_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_6aee8(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_7f3a::input_graph(Self::Asm::<
            Assembler_GraphVisitor_7f3a,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_11fd0(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_7f3a::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_7f3a>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_bcb9::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2dcd7(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_c7fe7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_7f3a::output_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_e4aed(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_e4aed(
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
                    Assembler_GraphVisitor_7f3a::output_graph(Self::Asm::<Assembler_GraphVisitor_7f3a>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_7f3a,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_e4aed(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_7f3a,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2dcd7(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_89384(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer_dbf2> {
    #[inline]
    pub unsafe fn turboshaft_ctor_79b8d(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_dbf2>::turboshaft_ctor_0a2de(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_dbf2>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_dbf2>::ctor(
            &raw mut (*this).table_,
            Assembler_VariableReducer::phase_zone(Self::Asm::<Assembler_VariableReducer>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_VariableReducer::input_graph(Self::Asm::<Assembler_VariableReducer>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_VariableReducer::phase_zone(Self::Asm::<Assembler_VariableReducer>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_VariableReducer::phase_zone(Self::Asm::<
                Assembler_VariableReducer,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_VariableReducer::phase_zone(Self::Asm::<Assembler_VariableReducer>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_a8018(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_dbf2> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_913f::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7da7c(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_5e5a::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5e5a::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5e5a_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_VariableReducer::phase_zone(Self::Asm::<
                        Assembler_VariableReducer,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_5e5a::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5e5a::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5e5a_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5e5a_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_68956(&raw mut (*Self::Asm::<Assembler_VariableReducer>(this)).base_VariableReducer_c677.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_667c2(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5e5a_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_ac27c(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_0981::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_c1fbb(
                this as *mut UniformReducerAdapter_0981,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_VariableReducer::Get(
                    Self::Asm::<Assembler_VariableReducer>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_VariableReducer::output_graph(Self::Asm::<Assembler_VariableReducer>(this)),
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
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_667c2(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_VariableReducer::generating_unreachable_operations(Self::Asm::<Assembler_VariableReducer>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_913f::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_eb07a(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_6165a(&raw mut (*Self::Asm::<Assembler_VariableReducer>(this)).base_VariableReducer_c677.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_VariableReducer::output_graph(Self::Asm::<Assembler_VariableReducer>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_d3c68(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_d3c68(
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
                    Assembler_VariableReducer::output_graph(Self::Asm::<Assembler_VariableReducer>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_VariableReducer::phase_zone(
                    Self::Asm::<Assembler_VariableReducer>(this),
                ));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_d3c68(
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
                ZoneVector::<OpIndex>::new(Assembler_VariableReducer::phase_zone(
                    Self::Asm::<Assembler_VariableReducer>(this),
                ));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_eb07a(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_10b81(&raw mut (*Self::Asm::<Assembler_VariableReducer>(this)).base_VariableReducer_c677.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducer_c194>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_4f060(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_c194>>::turboshaft_ctor_32c0d(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_c194>>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer<ValueNumberingReducer_c194>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_f4d1,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_e9bcb(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_c194::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_c194, new_block);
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<EmitProjectionReducer<ValueNumberingReducer_c194>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_1d70::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_53a3b(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_989c::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_989c::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_989c_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_989c::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_989c::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_989c_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_989c_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc67>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_69b0f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f4d1>(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_2788b(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_989c_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_9bda8(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_c194>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_92ba4(this as *mut UniformReducerAdapter<ValueNumberingReducer_c194>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_f4d1::Get(
                    Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_d021a(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_2788b(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_f4d1::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_f4d1>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_1d70::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_528b1(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc67>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_ee26c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f4d1>(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_6b740(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_6b740(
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
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_f4d1,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_6b740(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_f4d1,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_528b1(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc67>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_201b0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f4d1>(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_8f1b6(this: *mut Self) {
        RequiredOptimizationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::turboshaft_ctor_71471(this as *mut RequiredOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>);
        VariableReducer_VariableTable::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_f472::input_graph(Self::Asm::<Assembler_GraphVisitor_f472>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_f472,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_87478(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::turboshaft_dtor_d010e(this as *mut RequiredOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_7805e(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>> {
                this_: this,
            };
        ChangeTrackingSnapshotTable_VariableTable_02e0::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_4b496(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_92ed::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_92ed::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_92ed_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_f472,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_92ed::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_92ed::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_92ed_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_92ed_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_144a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_32978(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_92ed_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_e2bd5(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_898c::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_66db3(
                this as *mut UniformReducerAdapter_898c,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_f472::Get(
                    Self::Asm::<Assembler_GraphVisitor_f472>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_f472::output_graph(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_d90f8(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_f472::input_graph(Self::Asm::<
            Assembler_GraphVisitor_f472,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_32978(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_f472::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_f472>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_02e0::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a92ea(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_98df8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_f472::output_graph(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_9b320(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_9b320(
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
                    Assembler_GraphVisitor_f472::output_graph(Self::Asm::<Assembler_GraphVisitor_f472>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_f472,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_9b320(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_f472,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a92ea(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_7ec62(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_9ec36(this: *mut Self) {
        RequiredOptimizationReducer::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_ctor_11571(this as *mut RequiredOptimizationReducer<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>);
        VariableReducer_VariableTable::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_accf::input_graph(Self::Asm::<Assembler_GraphVisitor_accf>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_accf,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_164aa(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_dtor_980d3(this as *mut RequiredOptimizationReducer<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_4989f(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>> {
                this_: this,
            };
        ChangeTrackingSnapshotTable_VariableTable_b9b5::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_50535(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_3c00::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_3c00::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_3c00_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_accf,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_3c00::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_3c00::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_3c00_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_3c00_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b1b8>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_b0f4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_46ada(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_3c00_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_b3ac0(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_c8d0::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_090b5(
                this as *mut UniformReducerAdapter_c8d0,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_accf::Get(
                    Self::Asm::<Assembler_GraphVisitor_accf>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_accf::output_graph(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_8bd30(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_accf::input_graph(Self::Asm::<
            Assembler_GraphVisitor_accf,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_46ada(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_accf::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_accf>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_b9b5::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_6c37a(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b1b8>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_3b95e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_accf::output_graph(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_2de1a(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_2de1a(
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
                    Assembler_GraphVisitor_accf::output_graph(Self::Asm::<Assembler_GraphVisitor_accf>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_accf,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_2de1a(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_accf,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_6c37a(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b1b8>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_00d39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_6bc02(this: *mut Self) {
        RequiredOptimizationReducer::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::turboshaft_ctor_51d5c(this as *mut RequiredOptimizationReducer<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>);
        VariableReducer_VariableTable::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_fe30::input_graph(Self::Asm::<Assembler_GraphVisitor_fe30>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_fe30,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_20d1e(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::turboshaft_dtor_526e5(this as *mut RequiredOptimizationReducer<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_7cb5c(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_dede::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_54e9f(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_4429::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_4429::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_4429_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_fe30,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_4429::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_4429::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_4429_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_4429_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_9f653(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_39e1c(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_4429_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_edfe0(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_1313::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_8c4cd(
                this as *mut UniformReducerAdapter_1313,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_fe30::Get(
                    Self::Asm::<Assembler_GraphVisitor_fe30>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_fe30::output_graph(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_5868f(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_fe30::input_graph(Self::Asm::<
            Assembler_GraphVisitor_fe30,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_39e1c(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_fe30::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_fe30>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_dede::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_66157(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_91294(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_fe30::output_graph(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_386dd(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_386dd(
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
                    Assembler_GraphVisitor_fe30::output_graph(Self::Asm::<Assembler_GraphVisitor_fe30>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_fe30,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_386dd(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_fe30,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_66157(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_ecb25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopPeelingReducer_ec23> {
    #[inline]
    pub unsafe fn turboshaft_ctor_6f65f(this: *mut Self) {
        RequiredOptimizationReducer::<LoopPeelingReducer_ec23>::turboshaft_ctor_1094d(
            this as *mut RequiredOptimizationReducer<LoopPeelingReducer_ec23>,
        );
        VariableReducer_VariableTable::<LoopPeelingReducer_ec23>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
            ),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_LoopPeelingReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_LoopPeelingReducer,
            >(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
            ),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
            ));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
            ),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_01ea4(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<LoopPeelingReducer_ec23>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<LoopPeelingReducer_ec23>::turboshaft_dtor_a521b(
            this as *mut RequiredOptimizationReducer<LoopPeelingReducer_ec23>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_b4288(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<LoopPeelingReducer_ec23> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_8625::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_998f1(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_ca20::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ca20::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ca20_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(
                        Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
                    ));
                let mut begin_2 =
                    IntrusiveSet_Variable_ca20::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ca20::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ca20_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ca20_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9147>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_a2f97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_cbe2d(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ca20_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_3cec0(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_1add::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_d63ae(
                this as *mut UniformReducerAdapter_1add,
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
                let pending_phi =
                    Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_LoopPeelingReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
                        *pending_phi_idx,
                    ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_LoopPeelingReducer,
                    >(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_d94e5(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create =
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_LoopPeelingReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_LoopPeelingReducer,
            >(this))) as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_cbe2d(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_LoopPeelingReducer::generating_unreachable_operations(Self::Asm::<
            Assembler_GraphVisitor_LoopPeelingReducer,
        >(this))
        {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_8625::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_e5eb1(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_9147>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_a4bc0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm::<
                    Assembler_GraphVisitor_LoopPeelingReducer,
                >(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_fc91f(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_fc91f(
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
                    Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_LoopPeelingReducer,
                    >(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_LoopPeelingReducer,
                >(
                    this
                )));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_fc91f(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_LoopPeelingReducer,
                >(
                    this
                )));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_e5eb1(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_9147>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_8976d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MachineLoweringReducer<EmitProjectionReducer_4497>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_d99d1(this: *mut Self) {
        RequiredOptimizationReducer::<MachineLoweringReducer<EmitProjectionReducer_4497>>::turboshaft_ctor_c9169(
            this as *mut RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducer_4497>>,
        );
        VariableReducer_VariableTable::<MachineLoweringReducer<EmitProjectionReducer_4497>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_04bb::input_graph(Self::Asm::<Assembler_GraphVisitor_04bb>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_04bb,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_05e83(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<MachineLoweringReducer<EmitProjectionReducer_4497>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<MachineLoweringReducer<EmitProjectionReducer_4497>>::turboshaft_dtor_18960(
            this as *mut RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducer_4497>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_e855c(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<MachineLoweringReducer<EmitProjectionReducer_4497>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_5dca::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7b485(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_bb63::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_bb63::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_bb63_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_04bb,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_bb63::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_bb63::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_bb63_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_bb63_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_496a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_2f590(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_bb63_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_288b0(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_97a1::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_dc30a(
                this as *mut UniformReducerAdapter_97a1,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_04bb::Get(
                    Self::Asm::<Assembler_GraphVisitor_04bb>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_04bb::output_graph(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_877a1(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_04bb::input_graph(Self::Asm::<
            Assembler_GraphVisitor_04bb,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_2f590(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_04bb::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_04bb>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_5dca::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3d522(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8395a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_04bb::output_graph(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_6aac0(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_6aac0(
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
                    Assembler_GraphVisitor_04bb::output_graph(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_04bb,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_6aac0(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_04bb,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3d522(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_f4dfc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MachineOptimizationReducer<EmitProjectionReducer_c39a>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_63a82(this: *mut Self) {
        RequiredOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_ctor_d991e(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
        );
        VariableReducer_VariableTable::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_01e4::input_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_01e4,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_439fb(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_dtor_cafe3(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_99a8a(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<MachineOptimizationReducer<EmitProjectionReducer_c39a>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a73b::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_8e895(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_14fb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_14fb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_14fb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_01e4,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_14fb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_14fb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_14fb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_14fb_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_53363(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_5ddc5(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_14fb_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_bebe8(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_8c77::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_3347e(
                this as *mut UniformReducerAdapter_8c77,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_01e4::Get(
                    Self::Asm::<Assembler_GraphVisitor_01e4>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_01e4::output_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_5eba4(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_01e4::input_graph(Self::Asm::<
            Assembler_GraphVisitor_01e4,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_5ddc5(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_01e4::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_01e4>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a73b::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_53d67(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_3f28a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_01e4::output_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c4333(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_c4333(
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
                    Assembler_GraphVisitor_01e4::output_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_01e4,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c4333(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_01e4,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_53d67(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_575dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<SelectLoweringReducer<EmitProjectionReducer_31bb>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e876b(this: *mut Self) {
        RequiredOptimizationReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_ctor_f2cdb(
            this as *mut RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
        );
        VariableReducer_VariableTable::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_4f84::input_graph(Self::Asm::<Assembler_GraphVisitor_4f84>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_4f84,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_fa46e(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_dtor_94da8(
            this as *mut RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_bc57f(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<SelectLoweringReducer<EmitProjectionReducer_31bb>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ee6a::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_9e11d(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_c882::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c882::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c882_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_4f84,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_c882::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c882::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c882_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c882_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_d79ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_cd3c2(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c882_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_4dd86(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_1d3d::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_c8278(
                this as *mut UniformReducerAdapter_1d3d,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_4f84::Get(
                    Self::Asm::<Assembler_GraphVisitor_4f84>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_4f84::output_graph(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_a6b0a(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_4f84::input_graph(Self::Asm::<
            Assembler_GraphVisitor_4f84,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_cd3c2(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_4f84::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_4f84>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ee6a::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_0326c(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_26312(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_4f84::output_graph(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_bf10c(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_bf10c(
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
                    Assembler_GraphVisitor_4f84::output_graph(Self::Asm::<Assembler_GraphVisitor_4f84>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_4f84,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_bf10c(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_4f84,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_0326c(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_99377(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_046ba(this: *mut Self) {
        RequiredOptimizationReducer::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_ctor_0a77e(
            this as *mut RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
        );
        VariableReducer_VariableTable::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_79d5::input_graph(Self::Asm::<Assembler_GraphVisitor_79d5>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_79d5,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_89d88(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_dtor_affa0(
            this as *mut RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_7e83b(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_80a0::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d59e5(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_43bc::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_43bc::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_43bc_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_79d5,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_43bc::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_43bc::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_43bc_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_43bc_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_1081d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_916f4(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_43bc_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_958a4(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_81df::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_2d1bb(
                this as *mut UniformReducerAdapter_81df,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_79d5::Get(
                    Self::Asm::<Assembler_GraphVisitor_79d5>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_79d5::output_graph(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_4d6be(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_79d5::input_graph(Self::Asm::<
            Assembler_GraphVisitor_79d5,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_916f4(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_79d5::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_79d5>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_80a0::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_61de6(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_5ddfc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_79d5::output_graph(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_43d37(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_43d37(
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
                    Assembler_GraphVisitor_79d5::output_graph(Self::Asm::<Assembler_GraphVisitor_79d5>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_79d5,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_43d37(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_79d5,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_61de6(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_ac15e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_7db7f(this: *mut Self) {
        RequiredOptimizationReducer::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_ctor_2f511(
            this as *mut RequiredOptimizationReducer<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
        );
        VariableReducer_VariableTable::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_d259::input_graph(Self::Asm::<Assembler_GraphVisitor_d259>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_d259,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_bb1af(this: *mut Self) {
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
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_dtor_2716a(&raw mut (*this).loop_pending_phis_);
        VariableReducer_VariableTable::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_dtor_e41cf(
            this as *mut RequiredOptimizationReducer<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_51755(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables =
            VariableReducer_Bind_Lambda::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_e49d::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d34ef(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_53cb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_53cb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_53cb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_d259,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_53cb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_53cb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_53cb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_53cb_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_4d23>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_b5166(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_e1a3d(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_53cb_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_e8566(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_09ef::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_e6dc5(
                this as *mut UniformReducerAdapter_09ef,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_d259::Get(
                    Self::Asm::<Assembler_GraphVisitor_d259>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_d259::output_graph(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_abec2(this: *mut Self, n: usize) -> bool {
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
        let kMaxAllowedMergeStateSize: u32 = 100_000;
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_d259::input_graph(Self::Asm::<
            Assembler_GraphVisitor_d259,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_e1a3d(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_d259::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_d259>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_e49d::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a7f86(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_4d23>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8544c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_d259::output_graph(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_ce9ee(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_ce9ee(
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
                    Assembler_GraphVisitor_d259::output_graph(Self::Asm::<Assembler_GraphVisitor_d259>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_d259,
                >(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_ce9ee(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_d259,
                >(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a7f86(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_4d23>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_a437c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer_Bind_Lambda<BranchEliminationReducer<EmitProjectionReducer_a72d>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_eda91(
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
                Assembler_GraphVisitor_d67f::output_graph(VariableReducer::<
                    BranchEliminationReducer<EmitProjectionReducer_a72d>,
                >::Asm::<Assembler_GraphVisitor_d67f>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_ba5e>>::turboshaft_LoadRootRegister_b509f(
                    &raw mut (*VariableReducer::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::Asm::<
                        Assembler_GraphVisitor_d67f,
                    >((*this).this_))
                    .base_GraphVisitor_cea6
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
        VariableReducer::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3aa3f((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2c3b_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_24cfd(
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
                Assembler_GraphVisitor_edd0::output_graph(VariableReducer_2c3b::Asm::<Assembler_GraphVisitor_edd0>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_LoadRootRegister_46985(
                    &raw mut (*VariableReducer_2c3b::Asm::<Assembler_GraphVisitor_edd0>((*this).this_))
                        .base_GraphVisitor_e067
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
        VariableReducer_2c3b::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7e514((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_f0f6c(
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
                Assembler_GraphVisitor_1320::output_graph(VariableReducer::<
                    DeadCodeEliminationReducer<EmitProjectionReducer_6aec>,
                >::Asm::<Assembler_GraphVisitor_1320>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_a5d8>>::turboshaft_LoadRootRegister_293cd(
                    &raw mut (*VariableReducer::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::Asm::<
                        Assembler_GraphVisitor_1320,
                    >((*this).this_))
                    .base_GraphVisitor_a699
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
        VariableReducer::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_bf9de((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_c5da2(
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
                Assembler_GraphVisitor_7f3a::output_graph(VariableReducer::<
                    DuplicationOptimizationReducer<EmitProjectionReducer_1d92>,
                >::Asm::<Assembler_GraphVisitor_7f3a>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_a94d>>::turboshaft_LoadRootRegister_6ec00(
                    &raw mut (*VariableReducer::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::Asm::<
                        Assembler_GraphVisitor_7f3a,
                    >((*this).this_))
                    .base_GraphVisitor_2609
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
        VariableReducer::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2dcd7((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_dbf2> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_d7a2d(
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
                Assembler_VariableReducer::output_graph(VariableReducer::<EmitProjectionReducer_dbf2>::Asm::<
                    Assembler_VariableReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_LoadRootRegister_48bf3(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_dbf2>::Asm::<Assembler_VariableReducer>(
                        (*this).this_,
                    ))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                );
            }
        }
        VariableReducer::<EmitProjectionReducer_dbf2>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_eb07a((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_c194>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_2a295(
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
                Assembler_GraphVisitor_f4d1::output_graph(VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducer_c194>,
                >::Asm::<Assembler_GraphVisitor_f4d1>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc67>>::turboshaft_LoadRootRegister_c91f9(
                    &raw mut (*VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_c194>>::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >((*this).this_))
                    .base_GraphVisitor_4e79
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
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_c194>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_528b1((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_a5799(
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
                Assembler_GraphVisitor_f472::output_graph(VariableReducer::<
                    InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
                >::Asm::<Assembler_GraphVisitor_f472>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::turboshaft_LoadRootRegister_39932(&raw mut (*VariableReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::Asm::<Assembler_GraphVisitor_f472>((*this).this_)).base_GraphVisitor_2a23.base.base.base.base.base.base.base);
            }
        }
        VariableReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a92ea((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_e7851(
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
                Assembler_GraphVisitor_accf::output_graph(VariableReducer::<
                    turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
                >::Asm::<Assembler_GraphVisitor_accf>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b1b8>>::turboshaft_LoadRootRegister_9a895(
                    &raw mut (*VariableReducer::<
                        turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
                    >::Asm::<Assembler_GraphVisitor_accf>((*this).this_))
                    .base_GraphVisitor_a230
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
        VariableReducer::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_6c37a((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_33ebb(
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
                Assembler_GraphVisitor_fe30::output_graph(VariableReducer::<
                    LoadStoreSimplificationReducer<EmitProjectionReducer_5868>,
                >::Asm::<Assembler_GraphVisitor_fe30>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_LoadRootRegister_d9354(
                    &raw mut (*VariableReducer::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::Asm::<
                        Assembler_GraphVisitor_fe30,
                    >((*this).this_))
                    .base_GraphVisitor_3294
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
        VariableReducer::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_66157((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoopPeelingReducer_ec23> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_8fe4d(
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
                Assembler_GraphVisitor_LoopPeelingReducer::output_graph(
                    VariableReducer::<LoopPeelingReducer_ec23>::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_9147>>::turboshaft_LoadRootRegister_eeba8(
                    &raw mut (*VariableReducer::<LoopPeelingReducer_ec23>::Asm::<
                        Assembler_GraphVisitor_LoopPeelingReducer,
                    >((*this).this_))
                    .base_GraphVisitor_d639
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
        VariableReducer::<LoopPeelingReducer_ec23>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_e5eb1((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<MachineLoweringReducer<EmitProjectionReducer_4497>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_2c688(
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
                Assembler_GraphVisitor_04bb::output_graph(VariableReducer::<
                    MachineLoweringReducer<EmitProjectionReducer_4497>,
                >::Asm::<Assembler_GraphVisitor_04bb>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadRootRegister_5876c(
                    &raw mut (*VariableReducer::<MachineLoweringReducer<EmitProjectionReducer_4497>>::Asm::<
                        Assembler_GraphVisitor_04bb,
                    >((*this).this_))
                    .base_GraphVisitor_24f2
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
        VariableReducer::<MachineLoweringReducer<EmitProjectionReducer_4497>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_3d522((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer_c39a>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_90514(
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
                Assembler_GraphVisitor_01e4::output_graph(VariableReducer::<
                    MachineOptimizationReducer<EmitProjectionReducer_c39a>,
                >::Asm::<Assembler_GraphVisitor_01e4>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_LoadRootRegister_43093(
                    &raw mut (*VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::Asm::<
                        Assembler_GraphVisitor_01e4,
                    >((*this).this_))
                    .base_GraphVisitor_161e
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
        VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_53d67((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<SelectLoweringReducer<EmitProjectionReducer_31bb>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_8655d(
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
                Assembler_GraphVisitor_4f84::output_graph(VariableReducer::<
                    SelectLoweringReducer<EmitProjectionReducer_31bb>,
                >::Asm::<Assembler_GraphVisitor_4f84>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_LoadRootRegister_bf511(
                    &raw mut (*VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::Asm::<
                        Assembler_GraphVisitor_4f84,
                    >((*this).this_))
                    .base_GraphVisitor_f4f1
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
        VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_0326c((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_db98f(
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
                Assembler_GraphVisitor_79d5::output_graph(VariableReducer::<
                    StoreStoreEliminationReducer<EmitProjectionReducer_89b7>,
                >::Asm::<Assembler_GraphVisitor_79d5>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_95e7>>::turboshaft_LoadRootRegister_37002(
                    &raw mut (*VariableReducer::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::Asm::<
                        Assembler_GraphVisitor_79d5,
                    >((*this).this_))
                    .base_GraphVisitor_eef9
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
        VariableReducer::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_61de6((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_01147(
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
                Assembler_GraphVisitor_d259::output_graph(VariableReducer::<
                    WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>,
                >::Asm::<Assembler_GraphVisitor_d259>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_4d23>>::turboshaft_LoadRootRegister_e8aaa(
                    &raw mut (*VariableReducer::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::Asm::<
                        Assembler_GraphVisitor_d259,
                    >((*this).this_))
                    .base_GraphVisitor_4c4c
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
        VariableReducer::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a7f86((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}
