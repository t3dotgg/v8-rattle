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
    IntrusiveSet, IntrusiveSetIndex, IntrusiveSet_Variable_097e, IntrusiveSet_Variable_097e_iterator,
    IntrusiveSet_Variable_1ba9, IntrusiveSet_Variable_1ba9_iterator, IntrusiveSet_Variable_1c44,
    IntrusiveSet_Variable_1c44_iterator, IntrusiveSet_Variable_24a7, IntrusiveSet_Variable_24a7_iterator,
    IntrusiveSet_Variable_2e2e, IntrusiveSet_Variable_2e2e_iterator, IntrusiveSet_Variable_2ea6,
    IntrusiveSet_Variable_2ea6_iterator, IntrusiveSet_Variable_3ad2, IntrusiveSet_Variable_3ad2_iterator,
    IntrusiveSet_Variable_51f2, IntrusiveSet_Variable_51f2_iterator, IntrusiveSet_Variable_5d99,
    IntrusiveSet_Variable_5d99_iterator, IntrusiveSet_Variable_5dc6, IntrusiveSet_Variable_5dc6_iterator,
    IntrusiveSet_Variable_5ef7, IntrusiveSet_Variable_5ef7_iterator, IntrusiveSet_Variable_67ec,
    IntrusiveSet_Variable_67ec_iterator, IntrusiveSet_Variable_84cd, IntrusiveSet_Variable_84cd_iterator,
    IntrusiveSet_Variable_8604, IntrusiveSet_Variable_8604_iterator, IntrusiveSet_Variable_89e3,
    IntrusiveSet_Variable_89e3_iterator, IntrusiveSet_Variable_9e3d, IntrusiveSet_Variable_9e3d_iterator,
    IntrusiveSet_Variable_a0e3, IntrusiveSet_Variable_a0e3_iterator, IntrusiveSet_Variable_a7bd,
    IntrusiveSet_Variable_a7bd_iterator, IntrusiveSet_Variable_c5c7, IntrusiveSet_Variable_c5c7_iterator,
    IntrusiveSet_Variable_c7a3, IntrusiveSet_Variable_c7a3_iterator, IntrusiveSet_Variable_ccff,
    IntrusiveSet_Variable_ccff_iterator, IntrusiveSet_Variable_cef3, IntrusiveSet_Variable_cef3_iterator,
    IntrusiveSet_Variable_cf3e, IntrusiveSet_Variable_cf3e_iterator, IntrusiveSet_Variable_dd68,
    IntrusiveSet_Variable_dd68_iterator, IntrusiveSet_Variable_e310, IntrusiveSet_Variable_e310_iterator,
    IntrusiveSet_Variable_e876, IntrusiveSet_Variable_e876_iterator, IntrusiveSet_Variable_e895,
    IntrusiveSet_Variable_e895_iterator, IntrusiveSet_Variable_ed50, IntrusiveSet_Variable_ed50_iterator,
    IntrusiveSet_Variable_fdac, IntrusiveSet_Variable_fdac_iterator, IntrusiveSet_Variable_fedb,
    IntrusiveSet_Variable_fedb_iterator,
};
use crate::src::base::small_vector::{
    SmallVector_OpIndex_32, SmallVector_const_FrameStateOp_ptr_32, base_kInlineSize_ac348,
};
use crate::src::base::vector::{
    VectorOf_265, VectorOf_Vector_const_OpIndex_ref, base_VectorOf_T_256_5c07f, base_VectorOf_T_256_de741,
    base_Vector_d161b,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_3cdf, Assembler_728f, Assembler_9a5c, Assembler_GraphVisitor,
    Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2,
    Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86,
    Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf,
    Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6, Assembler_GraphVisitor_WasmRevecReducer,
    Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d, Assembler_GraphVisitor_a18e,
    Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf, Assembler_GraphVisitor_c47c,
    Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor, Assembler_ee4f, EmitProjectionReducer,
    EmitProjectionReducer_06b8, EmitProjectionReducer_1d91, EmitProjectionReducer_3688, EmitProjectionReducer_511d,
    EmitProjectionReducer_a479, EmitProjectionReducer_aeb9, EmitProjectionReducer_cfa1, EmitProjectionReducer_e842,
    GraphEmitter, GraphEmitter_002e, GraphEmitter_048c, GraphEmitter_12b0, GraphEmitter_12ff, GraphEmitter_2384,
    GraphEmitter_2ebf, GraphEmitter_3092, GraphEmitter_3461, GraphEmitter_461d, GraphEmitter_4859, GraphEmitter_60e2,
    GraphEmitter_63d1, GraphEmitter_6d19, GraphEmitter_79b1, GraphEmitter_7f85, GraphEmitter_922e, GraphEmitter_924c,
    GraphEmitter_944f, GraphEmitter_94fe, GraphEmitter_9ba4, GraphEmitter_9dfd, GraphEmitter_b305, GraphEmitter_c7ef,
    GraphEmitter_dc6c, GraphEmitter_e3f4, GraphEmitter_e6c1, GraphEmitter_f57e, GraphEmitter_f757, GraphEmitter_fd6c,
    ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, EagerFrameState, LazyFrameState, None_, OpIndex, UntaggedUnion, V,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducer_fa49,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer_9dc1, turboshaft_LateLoadEliminationReducer_19d5f,
    turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer_c2d0};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_4207, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer_9a00;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadRootRegisterOp, Operation, OperationT, PendingLoopPhiOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer, RequiredOptimizationReducer_2f1f, RequiredOptimizationReducer_47bf,
    RequiredOptimizationReducer_7b4c, RequiredOptimizationReducer_a313, RequiredOptimizationReducer_bb3f,
    RequiredOptimizationReducer_c4f0, RequiredOptimizationReducer_cdde,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer_4c77;
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, ChangeTrackingSnapshotTable_VariableTable_0662,
    ChangeTrackingSnapshotTable_VariableTable_0ed4, ChangeTrackingSnapshotTable_VariableTable_23fe,
    ChangeTrackingSnapshotTable_VariableTable_2643, ChangeTrackingSnapshotTable_VariableTable_2a62,
    ChangeTrackingSnapshotTable_VariableTable_35ce, ChangeTrackingSnapshotTable_VariableTable_4206,
    ChangeTrackingSnapshotTable_VariableTable_4a28, ChangeTrackingSnapshotTable_VariableTable_688f,
    ChangeTrackingSnapshotTable_VariableTable_76bf, ChangeTrackingSnapshotTable_VariableTable_7b85,
    ChangeTrackingSnapshotTable_VariableTable_801d, ChangeTrackingSnapshotTable_VariableTable_88c8,
    ChangeTrackingSnapshotTable_VariableTable_8d08, ChangeTrackingSnapshotTable_VariableTable_937e,
    ChangeTrackingSnapshotTable_VariableTable_9f26, ChangeTrackingSnapshotTable_VariableTable_a790,
    ChangeTrackingSnapshotTable_VariableTable_a88b, ChangeTrackingSnapshotTable_VariableTable_ad6a,
    ChangeTrackingSnapshotTable_VariableTable_b62e, ChangeTrackingSnapshotTable_VariableTable_bacf,
    ChangeTrackingSnapshotTable_VariableTable_bf93, ChangeTrackingSnapshotTable_VariableTable_c906,
    ChangeTrackingSnapshotTable_VariableTable_ca29, ChangeTrackingSnapshotTable_VariableTable_cca1,
    ChangeTrackingSnapshotTable_VariableTable_d2b5, ChangeTrackingSnapshotTable_VariableTable_da33,
    ChangeTrackingSnapshotTable_VariableTable_db39, ChangeTrackingSnapshotTable_VariableTable_ec9e,
    ChangeTrackingSnapshotTable_VariableTable_f16b, SnapshotTableKey, SnapshotTable_OpIndex_VariableData,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::type_inference_reducer::{TypeInferenceReducer, TypeInferenceReducer_7c92};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_15e1, UniformReducerAdapter_1869, UniformReducerAdapter_3421,
    UniformReducerAdapter_4beb, UniformReducerAdapter_5133, UniformReducerAdapter_768b, UniformReducerAdapter_7a08,
    UniformReducerAdapter_9b64, UniformReducerAdapter_c9da, UniformReducerAdapter_eccd, UniformReducerAdapter_fa3e,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducer_0cb1, ValueNumberingReducer_0d5c, ValueNumberingReducer_22df,
    ValueNumberingReducer_490a, ValueNumberingReducer_5545, ValueNumberingReducer_584f, ValueNumberingReducer_5969,
    ValueNumberingReducer_5f26, ValueNumberingReducer_6aca, ValueNumberingReducer_6f0a, ValueNumberingReducer_8925,
    ValueNumberingReducer_d082, ValueNumberingReducer_dc90, ValueNumberingReducer_ed69, ValueNumberingReducer_ee82,
    ValueNumberingReducer_eec5,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer_77c2;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer_c6d1;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_BlockIndex_780c, ZoneIntrusiveSet, ZoneVector, internal_ZoneVector_Snapshot_9a288,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_BlockIndex_6995;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_BlockIndex_f6c8;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_b5e4;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_567d, raw_hash_set_567d_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_2ea3;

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
//      NewLoopInvariantVariable to get a fresh Variable. A loop invariant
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
    pub table_: VariableReducer_VariableTable<AfterNext>,
    pub current_block_: *const Block,
    pub block_to_snapshot_mapping_: GrowingBlockSidetable<__Cr_optional_Snapshot_1e592>,
    pub is_temporary_: bool,
    /// Tracks the number of variables that have been created.
    pub variable_count_: u32,
    pub too_many_variables_bailouts_count_: u32,
    /// {predecessors_} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors_: internal_ZoneVector_Snapshot_9a288,
    /// Map from loop headers to the pending loop phis in these headers which have
    /// to be patched on backedges.
    pub loop_pending_phis_: ZoneAbslFlatHashMap_BlockIndex_780c,
}

impl VariableReducer<AssertTypesReducer_be4f> {
    #[inline]
    pub unsafe fn turboshaft_ctor_cedc1(this: *mut Self) {
        RequiredOptimizationReducer::<AssertTypesReducer_be4f>::turboshaft_ctor_80f56(
            this as *mut RequiredOptimizationReducer<AssertTypesReducer_be4f>,
        );
        VariableReducer_VariableTable::<AssertTypesReducer_be4f>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_18f2::input_graph(Self::Asm::<Assembler_GraphVisitor_18f2>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_18f2,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_03069(this: *mut Self) {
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
        VariableReducer_VariableTable::<AssertTypesReducer_be4f>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<AssertTypesReducer_be4f>::turboshaft_dtor_9fb4d(
            this as *mut RequiredOptimizationReducer<AssertTypesReducer_be4f>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_9471c(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer::<TypeInferenceReducer_7c92>::turboshaft_Bind_Block_ptr_8698a(
            this as *mut ValueNumberingReducer<TypeInferenceReducer_7c92>,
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
        let merge_variables = VariableReducer_Bind_Lambda::<AssertTypesReducer_be4f> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_2643::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_8af18(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_2ea6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_2ea6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_2ea6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_18f2,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_2ea6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_2ea6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_2ea6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_2ea6_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_83d0b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_18f2>(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_fadb4(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_2ea6_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_6dfdc(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_fa3e::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_66c63(
                this as *mut UniformReducerAdapter_fa3e,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_18f2::Get(
                    Self::Asm::<Assembler_GraphVisitor_18f2>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_18f2::output_graph(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_736f6(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_18f2::input_graph(Self::Asm::<
            Assembler_GraphVisitor_18f2,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_fadb4(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_18f2::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_18f2>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_2643::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_39e26(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_94773(&raw mut (*Self::Asm::<Assembler_GraphVisitor_18f2>(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_18f2::output_graph(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f0315(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_f0315(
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
                    Assembler_GraphVisitor_18f2::output_graph(Self::Asm::<Assembler_GraphVisitor_18f2>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_18f2,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f0315(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_18f2,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_39e26(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_900c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_18f2>(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<BlockInstrumentationReducer_813f> {
    #[inline]
    pub unsafe fn turboshaft_ctor_9caa8(this: *mut Self) {
        RequiredOptimizationReducer::<BlockInstrumentationReducer_813f>::turboshaft_ctor_6ebfd(
            this as *mut RequiredOptimizationReducer<BlockInstrumentationReducer_813f>,
        );
        VariableReducer_VariableTable::<BlockInstrumentationReducer_813f>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_a18e::input_graph(Self::Asm::<Assembler_GraphVisitor_a18e>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_a18e,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_57749(this: *mut Self) {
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
        VariableReducer_VariableTable::<BlockInstrumentationReducer_813f>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<BlockInstrumentationReducer_813f>::turboshaft_dtor_4a6ae(
            this as *mut RequiredOptimizationReducer<BlockInstrumentationReducer_813f>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_d8a8e(this: *mut Self, new_block: *mut Block) {
        BlockInstrumentationReducer_813f::Bind(this as *mut BlockInstrumentationReducer_813f, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<BlockInstrumentationReducer_813f> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_4a28::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_87947(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_fedb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_fedb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_fedb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_a18e,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_fedb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fedb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fedb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fedb_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_a74fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_84b5f(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fedb_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_9517d(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_9b64::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_5718f(
                this as *mut UniformReducerAdapter_9b64,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_a18e::Get(
                    Self::Asm::<Assembler_GraphVisitor_a18e>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_a18e::output_graph(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_44fe1(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_a18e::input_graph(Self::Asm::<
            Assembler_GraphVisitor_a18e,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_84b5f(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_a18e::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_a18e>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_4a28::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_74d19(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_e4be9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_a18e::output_graph(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f6fdc(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_f6fdc(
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
                    Assembler_GraphVisitor_a18e::output_graph(Self::Asm::<Assembler_GraphVisitor_a18e>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_a18e,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f6fdc(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_a18e,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_74d19(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_aa93b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

#[cfg(feature = "unittests")]
pub type VariableReducer_2c3b =
    VariableReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>>;

pub type VariableReducer_17bd =
    VariableReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>>;

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn turboshaft_ctor_8f453(this: *mut Self) {
        RequiredOptimizationReducer_c4f0::turboshaft_ctor_6849d(this as *mut RequiredOptimizationReducer_c4f0);
        VariableReducer_17bd_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_81c9,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_33338(this: *mut Self) {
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
        VariableReducer_17bd_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_c4f0::turboshaft_dtor_1bffd(this as *mut RequiredOptimizationReducer_c4f0);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_176e4(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_584f::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_584f, new_block);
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
        let merge_variables = VariableReducer_17bd_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ad6a::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_709cc(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_cef3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_cef3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_cef3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_81c9,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_cef3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_cef3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_cef3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_cef3_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_306b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_24cbd(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_cef3_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_256f8(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_2f7d8(
            this as *mut UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
            destination,
            is_backedge,
        ));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_81c9::Get(
                    Self::Asm::<Assembler_GraphVisitor_81c9>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_81c9::output_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_74ce2(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<
            Assembler_GraphVisitor_81c9,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_24cbd(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_81c9::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_81c9>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ad6a::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_224c2(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_0bc5a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_81c9::output_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c4c95(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_c4c95(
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
                    Assembler_GraphVisitor_81c9::output_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_81c9,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c4c95(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_81c9,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_224c2(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_db3a8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer_cfa1> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2d1a2(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_cfa1>::turboshaft_ctor_bcbbe(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_cfa1>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_cfa1>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor::phase_zone(Self::Asm::<Assembler_GraphVisitor>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor::input_graph(Self::Asm::<Assembler_GraphVisitor>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor::phase_zone(Self::Asm::<Assembler_GraphVisitor>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor::phase_zone(Self::Asm::<
                Assembler_GraphVisitor,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor::phase_zone(Self::Asm::<Assembler_GraphVisitor>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_8a9dd(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_cfa1> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_db39::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_c23c6(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_097e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_097e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_097e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_097e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_097e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_097e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_097e_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_4859>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_3c707(&raw mut (*Self::Asm::<Assembler_GraphVisitor>(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_8381a(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_097e_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_18b41(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_768b::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_35c17(
                this as *mut UniformReducerAdapter_768b,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor::Get(
                    Self::Asm::<Assembler_GraphVisitor>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor::output_graph(Self::Asm::<Assembler_GraphVisitor>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_0a63a(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor::input_graph(Self::Asm::<
            Assembler_GraphVisitor,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_8381a(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_db39::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_9a4d0(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_4859>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8ec6b(&raw mut (*Self::Asm::<Assembler_GraphVisitor>(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor::output_graph(Self::Asm::<Assembler_GraphVisitor>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_87b63(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_87b63(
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
                    Assembler_GraphVisitor::output_graph(Self::Asm::<Assembler_GraphVisitor>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor::phase_zone(Self::Asm::<Assembler_GraphVisitor>(
                    this,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_87b63(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor::phase_zone(Self::Asm::<Assembler_GraphVisitor>(
                    this,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_9a4d0(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_4859>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_2c6a3(&raw mut (*Self::Asm::<Assembler_GraphVisitor>(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer_e842> {
    #[inline]
    pub unsafe fn turboshaft_ctor_1f6b4(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_e842>::turboshaft_ctor_0b68b(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_e842>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_e842>::ctor(
            &raw mut (*this).table_,
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm::<
                Assembler_ReschedulingReducer_GraphVisitor,
            >(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm::<
                Assembler_ReschedulingReducer_GraphVisitor,
            >(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm::<
                Assembler_ReschedulingReducer_GraphVisitor,
            >(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(
                Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
            ));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm::<
                Assembler_ReschedulingReducer_GraphVisitor,
            >(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_5a9c8(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_e842> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_cca1::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_460eb(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_fdac::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_fdac::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_fdac_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(
                        Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                    ));
                let mut begin_2 =
                    IntrusiveSet_Variable_fdac::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fdac::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fdac_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fdac_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_6d19>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_00bc7(&raw mut (*Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_05bce(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fdac_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_8400b(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_4beb::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_ee355(
                this as *mut UniformReducerAdapter_4beb,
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
                    Operation::Cast_const::<PendingLoopPhiOp>(Assembler_ReschedulingReducer_GraphVisitor::Get(
                        Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                        *pending_phi_idx,
                    ));
                Graph::Replace_PhiOp_9800(
                    Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm::<
                        Assembler_ReschedulingReducer_GraphVisitor,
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_f5463(this: *mut Self, n: usize) -> bool {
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
            (Graph::max_merge_pred_count(Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm::<
                Assembler_ReschedulingReducer_GraphVisitor,
            >(this))) as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_05bce(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_ReschedulingReducer_GraphVisitor::generating_unreachable_operations(Self::Asm::<
            Assembler_ReschedulingReducer_GraphVisitor,
        >(this))
        {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_cca1::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_636e6(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_6d19>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_c396c(&raw mut (*Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm::<
                    Assembler_ReschedulingReducer_GraphVisitor,
                >(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_670f4(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_670f4(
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
                    Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm::<
                        Assembler_ReschedulingReducer_GraphVisitor,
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
                ZoneVector::<OpIndex>::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm::<
                    Assembler_ReschedulingReducer_GraphVisitor,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_670f4(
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
                ZoneVector::<OpIndex>::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm::<
                    Assembler_ReschedulingReducer_GraphVisitor,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_636e6(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_6d19>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_62f32(&raw mut (*Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer_06b8> {
    #[inline]
    pub unsafe fn turboshaft_ctor_ffdc0(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_06b8>::turboshaft_ctor_1fb2e(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_06b8>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_06b8>::ctor(
            &raw mut (*this).table_,
            Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_3cdf::input_graph(Self::Asm::<Assembler_3cdf>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_fdc81(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_06b8> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ec9e::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_57712(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_5ef7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5ef7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5ef7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector::<pair_Variable_OpIndex>::new(Assembler_3cdf::phase_zone(
                    Self::Asm::<Assembler_3cdf>(this),
                ));
                let mut begin_2 =
                    IntrusiveSet_Variable_5ef7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5ef7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5ef7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5ef7_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_945ed(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_69c7e(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5ef7_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_f4dd7(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_eccd::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_a73d8(
                this as *mut UniformReducerAdapter_eccd,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_3cdf::Get(
                    Self::Asm::<Assembler_3cdf>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_3cdf::output_graph(Self::Asm::<Assembler_3cdf>(this)),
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
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_69c7e(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_3cdf::generating_unreachable_operations(Self::Asm::<Assembler_3cdf>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ec9e::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_be1b4(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_2ac72(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(Assembler_3cdf::output_graph(Self::Asm::<Assembler_3cdf>(this)), *inputs.op_index(0)),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_fa88e(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_fa88e(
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
                    Assembler_3cdf::output_graph(Self::Asm::<Assembler_3cdf>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_fa88e(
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
                ZoneVector::<OpIndex>::new(Assembler_3cdf::phase_zone(Self::Asm::<Assembler_3cdf>(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_be1b4(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_f0ad7(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer_a479> {
    #[inline]
    pub unsafe fn turboshaft_ctor_97a4d(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer_a479>::turboshaft_ctor_151d3(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer_a479>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer_a479>::ctor(
            &raw mut (*this).table_,
            Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_9a5c::input_graph(Self::Asm::<Assembler_9a5c>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_92c2b(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<EmitProjectionReducer_a479> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_0ed4::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_e7239(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_e895::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e895::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e895_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector::<pair_Variable_OpIndex>::new(Assembler_9a5c::phase_zone(
                    Self::Asm::<Assembler_9a5c>(this),
                ));
                let mut begin_2 =
                    IntrusiveSet_Variable_e895::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e895::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e895_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e895_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_9a686(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_b5c85(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e895_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_8a7ea(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_1869::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_3df44(
                this as *mut UniformReducerAdapter_1869,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_9a5c::Get(
                    Self::Asm::<Assembler_9a5c>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_9a5c::output_graph(Self::Asm::<Assembler_9a5c>(this)),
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
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_b5c85(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_9a5c::generating_unreachable_operations(Self::Asm::<Assembler_9a5c>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_0ed4::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2eaf2(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_e68a6(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(Assembler_9a5c::output_graph(Self::Asm::<Assembler_9a5c>(this)), *inputs.op_index(0)),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_eb986(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_eb986(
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
                    Assembler_9a5c::output_graph(Self::Asm::<Assembler_9a5c>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_eb986(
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
                ZoneVector::<OpIndex>::new(Assembler_9a5c::phase_zone(Self::Asm::<Assembler_9a5c>(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2eaf2(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_268b7::<UntaggedUnion<EagerFrameState, LazyFrameState>>(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_90e74(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_ctor_68638(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        );
        VariableReducer_VariableTable::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::ctor(
            &raw mut (*this).table_,
            Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_ee4f::input_graph(Self::Asm::<Assembler_ee4f>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_52c91(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_ed69::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_ed69, new_block);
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
            VariableReducer_Bind_Lambda::<EmitProjectionReducer<ValueNumberingReducer_ed69>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_801d::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bb5b8(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_a0e3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_a0e3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_a0e3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector::<pair_Variable_OpIndex>::new(Assembler_ee4f::phase_zone(
                    Self::Asm::<Assembler_ee4f>(this),
                ));
                let mut begin_2 =
                    IntrusiveSet_Variable_a0e3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_a0e3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_a0e3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_a0e3_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_181a5(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_dd901(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_a0e3_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_e18cd(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_ed69>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_dba5f(this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_ee4f::Get(
                    Self::Asm::<Assembler_ee4f>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_ee4f::output_graph(Self::Asm::<Assembler_ee4f>(this)),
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
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_dd901(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_ee4f::generating_unreachable_operations(Self::Asm::<Assembler_ee4f>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_801d::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_acff8(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_39c30(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(Assembler_ee4f::output_graph(Self::Asm::<Assembler_ee4f>(this)), *inputs.op_index(0)),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_a6ac2(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_a6ac2(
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
                    Assembler_ee4f::output_graph(Self::Asm::<Assembler_ee4f>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_a6ac2(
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
                ZoneVector::<OpIndex>::new(Assembler_ee4f::phase_zone(Self::Asm::<Assembler_ee4f>(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_acff8(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_a0b8d(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<IfElseCascadeToSwitchReducer_84c6> {
    #[inline]
    pub unsafe fn turboshaft_ctor_aeb51(this: *mut Self) {
        RequiredOptimizationReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_ctor_8c6af(
            this as *mut RequiredOptimizationReducer<IfElseCascadeToSwitchReducer_84c6>,
        );
        VariableReducer_VariableTable::<IfElseCascadeToSwitchReducer_84c6>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_83cf::input_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_83cf,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_b6117(this: *mut Self) {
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
        VariableReducer_VariableTable::<IfElseCascadeToSwitchReducer_84c6>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_dtor_c485d(
            this as *mut RequiredOptimizationReducer<IfElseCascadeToSwitchReducer_84c6>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_27aab(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_490a::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_490a, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<IfElseCascadeToSwitchReducer_84c6> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_8d08::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_b8718(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_c5c7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c5c7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c5c7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_83cf,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_c5c7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c5c7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c5c7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c5c7_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_9b01e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_ce2af(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c5c7_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_233e3(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_004ac(this as *mut UniformReducerAdapter<ValueNumberingReducer_490a>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_83cf::Get(
                    Self::Asm::<Assembler_GraphVisitor_83cf>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_83cf::output_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_891b4(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_83cf::input_graph(Self::Asm::<
            Assembler_GraphVisitor_83cf,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_ce2af(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_83cf::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_83cf>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_8d08::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c6a4f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_69a4f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_83cf::output_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_1e618(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_1e618(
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
                    Assembler_GraphVisitor_83cf::output_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_83cf,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_1e618(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_83cf,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c6a4f(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_14772(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LateEscapeAnalysisReducer_fa49> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2773a(this: *mut Self) {
        RequiredOptimizationReducer::<LateEscapeAnalysisReducer_fa49>::turboshaft_ctor_948c0(
            this as *mut RequiredOptimizationReducer<LateEscapeAnalysisReducer_fa49>,
        );
        VariableReducer_VariableTable::<LateEscapeAnalysisReducer_fa49>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_ba3d::input_graph(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_ba3d,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_9926f(this: *mut Self) {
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
        VariableReducer_VariableTable::<LateEscapeAnalysisReducer_fa49>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<LateEscapeAnalysisReducer_fa49>::turboshaft_dtor_e7bf8(
            this as *mut RequiredOptimizationReducer<LateEscapeAnalysisReducer_fa49>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_8ff09(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_22df::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_22df, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<LateEscapeAnalysisReducer_fa49> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a88b::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_313b1(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_ccff::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ccff::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ccff_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_ba3d,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_ccff::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ccff::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ccff_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ccff_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_63d1>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_aa29b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_ba3d>(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_7b65d(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ccff_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_8df85(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_22df>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_598b1(this as *mut UniformReducerAdapter<ValueNumberingReducer_22df>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_ba3d::Get(
                    Self::Asm::<Assembler_GraphVisitor_ba3d>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_ba3d::output_graph(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_fb78c(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_ba3d::input_graph(Self::Asm::<
            Assembler_GraphVisitor_ba3d,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_7b65d(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_ba3d::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_ba3d>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a88b::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_5b3e0(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_63d1>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_c4440(&raw mut (*Self::Asm::<Assembler_GraphVisitor_ba3d>(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_ba3d::output_graph(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_3d64b(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_3d64b(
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
                    Assembler_GraphVisitor_ba3d::output_graph(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_ba3d,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_3d64b(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_ba3d,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_5b3e0(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_63d1>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_20138(&raw mut (*Self::Asm::<Assembler_GraphVisitor_ba3d>(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_60fb =
    VariableReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>>;

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn turboshaft_ctor_c20bd(this: *mut Self) {
        RequiredOptimizationReducer_47bf::turboshaft_ctor_5dc7b(this as *mut RequiredOptimizationReducer_47bf);
        VariableReducer_60fb_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_0103,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_308b6(this: *mut Self) {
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
        VariableReducer_60fb_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_47bf::turboshaft_dtor_e876e(this as *mut RequiredOptimizationReducer_47bf);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_8c349(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>::turboshaft_Bind_Block_ptr_a77a0(this as *mut BranchEliminationReducer<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>, new_block);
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
        let merge_variables = VariableReducer_60fb_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_2a62::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a6874(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_ed50::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ed50::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ed50_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_0103,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_ed50::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ed50::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ed50_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ed50_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_7581f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_108be(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ed50_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_5b0fe(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = BranchEliminationReducer::<
            turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
        >::turboshaft_ReduceGoto_Block_ptr_bool_b7769(
            this as *mut BranchEliminationReducer<
                turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
            >,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_0103::Get(
                    Self::Asm::<Assembler_GraphVisitor_0103>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_d0302(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_0103::input_graph(Self::Asm::<
            Assembler_GraphVisitor_0103,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_108be(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_0103::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_0103>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_2a62::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_91455(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_1912e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c8454(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_c8454(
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
                    Assembler_GraphVisitor_0103::output_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_0103,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_c8454(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_0103,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_91455(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_35796(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_2da5 =
    VariableReducer<turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>>;

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn turboshaft_ctor_079d1(this: *mut Self) {
        RequiredOptimizationReducer_a313::turboshaft_ctor_1f0bd(this as *mut RequiredOptimizationReducer_a313);
        VariableReducer_2da5_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_23d7::input_graph(Self::Asm::<Assembler_GraphVisitor_23d7>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_23d7,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_5d0e8(this: *mut Self) {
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
        VariableReducer_2da5_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_a313::turboshaft_dtor_208d4(this as *mut RequiredOptimizationReducer_a313);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_c7896(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5969::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_5969, new_block);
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
        let merge_variables = VariableReducer_2da5_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_76bf::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_ae1d3(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_dd68::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_dd68::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_dd68_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_23d7,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_dd68::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_dd68::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_dd68_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_dd68_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_12b0>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_c7ee8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_4f765(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_dd68_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_5b786(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_68d1d(this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_23d7::Get(
                    Self::Asm::<Assembler_GraphVisitor_23d7>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_23d7::output_graph(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_de3c8(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_23d7::input_graph(Self::Asm::<
            Assembler_GraphVisitor_23d7,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_4f765(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_23d7::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_23d7>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_76bf::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2d3a4(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_12b0>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8fd3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_23d7::output_graph(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_1b342(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_1b342(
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
                    Assembler_GraphVisitor_23d7::output_graph(Self::Asm::<Assembler_GraphVisitor_23d7>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_23d7,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_1b342(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_23d7,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2d3a4(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_12b0>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_9e84d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_6376 = VariableReducer<
    LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
>;

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn turboshaft_ctor_cd539(this: *mut Self) {
        RequiredOptimizationReducer_2f1f::turboshaft_ctor_82f10(this as *mut RequiredOptimizationReducer_2f1f);
        VariableReducer_6376_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_e513::input_graph(Self::Asm::<Assembler_GraphVisitor_e513>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_e513,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_79ea1(this: *mut Self) {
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
        VariableReducer_6376_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_2f1f::turboshaft_dtor_28851(this as *mut RequiredOptimizationReducer_2f1f);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_3ebc6(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_6376_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_da33::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_6f936(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_e310::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e310::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e310_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_e513,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_e310::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e310::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e310_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e310_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_9e780(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_ff4cf(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e310_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_fd832(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_3421::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_6889a(
                this as *mut UniformReducerAdapter_3421,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_e513::Get(
                    Self::Asm::<Assembler_GraphVisitor_e513>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_e513::output_graph(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_6f78d(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_e513::input_graph(Self::Asm::<
            Assembler_GraphVisitor_e513,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_ff4cf(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_e513::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_e513>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_da33::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_fba82(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_5eff2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_e513::output_graph(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_0940b(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_0940b(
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
                    Assembler_GraphVisitor_e513::output_graph(Self::Asm::<Assembler_GraphVisitor_e513>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_e513,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_0940b(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_e513,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_fba82(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_a837e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopOptimizationReducer_e641> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0b127(this: *mut Self) {
        RequiredOptimizationReducer::<LoopOptimizationReducer_e641>::turboshaft_ctor_2ec3d(
            this as *mut RequiredOptimizationReducer<LoopOptimizationReducer_e641>,
        );
        VariableReducer_VariableTable::<LoopOptimizationReducer_e641>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_8128::input_graph(Self::Asm::<Assembler_GraphVisitor_8128>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_8128,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_0a22a(this: *mut Self) {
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
        VariableReducer_VariableTable::<LoopOptimizationReducer_e641>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<LoopOptimizationReducer_e641>::turboshaft_dtor_bb6e8(
            this as *mut RequiredOptimizationReducer<LoopOptimizationReducer_e641>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_70ce4(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_d082::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_d082, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<LoopOptimizationReducer_e641> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_688f::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3bae4(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_8604::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_8604::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_8604_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_8128,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_8604::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_8604::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_8604_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_8604_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_924c>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_c4967(&raw mut (*Self::Asm::<Assembler_GraphVisitor_8128>(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_918c9(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_8604_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_0e72c(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_d082>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_d1766(this as *mut UniformReducerAdapter<ValueNumberingReducer_d082>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_8128::Get(
                    Self::Asm::<Assembler_GraphVisitor_8128>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_8128::output_graph(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_66a0b(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_8128::input_graph(Self::Asm::<
            Assembler_GraphVisitor_8128,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_918c9(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_8128::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_8128>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_688f::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_b439f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_924c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_c9b14(&raw mut (*Self::Asm::<Assembler_GraphVisitor_8128>(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_8128::output_graph(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f7a5a(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_f7a5a(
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
                    Assembler_GraphVisitor_8128::output_graph(Self::Asm::<Assembler_GraphVisitor_8128>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_8128,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_f7a5a(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_8128,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_b439f(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_924c>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_0da50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_8128>(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopPeelingReducer_c5ed> {
    #[inline]
    pub unsafe fn turboshaft_ctor_13a49(this: *mut Self) {
        RequiredOptimizationReducer::<LoopPeelingReducer_c5ed>::turboshaft_ctor_449d4(
            this as *mut RequiredOptimizationReducer<LoopPeelingReducer_c5ed>,
        );
        VariableReducer_VariableTable::<LoopPeelingReducer_c5ed>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_9720::input_graph(Self::Asm::<Assembler_GraphVisitor_9720>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_9720,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_3cd25(this: *mut Self) {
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
        VariableReducer_VariableTable::<LoopPeelingReducer_c5ed>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<LoopPeelingReducer_c5ed>::turboshaft_dtor_2bead(
            this as *mut RequiredOptimizationReducer<LoopPeelingReducer_c5ed>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_fc969(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_6aca::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_6aca, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<LoopPeelingReducer_c5ed> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_0662::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_e8ab2(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_3ad2::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_3ad2::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_3ad2_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_9720,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_3ad2::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_3ad2::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_3ad2_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_3ad2_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_e3f4>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_743e4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9720>(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_d22ca(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_3ad2_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_99e7f(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6aca>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_c72d3(this as *mut UniformReducerAdapter<ValueNumberingReducer_6aca>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_9720::Get(
                    Self::Asm::<Assembler_GraphVisitor_9720>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_9720::output_graph(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_78d4a(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_9720::input_graph(Self::Asm::<
            Assembler_GraphVisitor_9720,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_d22ca(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_9720::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_9720>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_0662::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_49483(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_e3f4>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_d081e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9720>(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_9720::output_graph(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_5c78e(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_5c78e(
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
                    Assembler_GraphVisitor_9720::output_graph(Self::Asm::<Assembler_GraphVisitor_9720>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_9720,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_5c78e(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_9720,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_49483(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_e3f4>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_34c3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9720>(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_02253(this: *mut Self) {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_ctor_c7c87(this as *mut RequiredOptimizationReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>);
        VariableReducer_VariableTable::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_0a00,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_f410c(this: *mut Self) {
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
        VariableReducer_VariableTable::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_dtor_504f9(this as *mut RequiredOptimizationReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_7744d(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer::<LateLoadEliminationReducer_9dc1>::turboshaft_Bind_Block_ptr_5d4a6(
            this as *mut LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>,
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
            VariableReducer_Bind_Lambda::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>> {
                this_: this,
            };
        ChangeTrackingSnapshotTable_VariableTable_35ce::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3eeb4(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_51f2::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_51f2::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_51f2_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_0a00,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_51f2::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_51f2::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_51f2_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_51f2_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_557c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_4f637(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_51f2_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_fed67(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::turboshaft_ReduceGoto_Block_ptr_bool_e3a30(this as *mut BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_dc90>>, destination, is_backedge);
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_0a00::Get(
                    Self::Asm::<Assembler_GraphVisitor_0a00>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_3ec5f(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<
            Assembler_GraphVisitor_0a00,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_4f637(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_0a00::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_0a00>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_35ce::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a640d(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_61353(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_53efc(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_53efc(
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
                    Assembler_GraphVisitor_0a00::output_graph(Self::Asm::<Assembler_GraphVisitor_0a00>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_0a00,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_53efc(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_0a00,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a640d(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5f089(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_b02f7(this: *mut Self) {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::turboshaft_ctor_81049(
            this as *mut RequiredOptimizationReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        );
        VariableReducer_VariableTable::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_5b86::input_graph(Self::Asm::<Assembler_GraphVisitor_5b86>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_5b86,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_d621a(this: *mut Self) {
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
        VariableReducer_VariableTable::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::turboshaft_dtor_43a23(
            this as *mut RequiredOptimizationReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_75d8e(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer::<LoopUnrollingReducer_c2d0>::turboshaft_Bind_Block_ptr_6358c(
            this as *mut LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>,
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
            VariableReducer_Bind_Lambda::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bacf::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7b280(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_1c44::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_1c44::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_1c44_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_5b86,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_1c44::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_1c44::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_1c44_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_1c44_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_ff26d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_5b86>(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_df939(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_1c44_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn RestoreTemporaryVariableSnapshotAfter(this: *mut Self, block: *const Block) {
        ChangeTrackingSnapshotTable_VariableTable_bacf::turboshaft_StartNewSnapshot_Snapshot_723d0(
            &raw mut (*this).table_.base,
            *__Cr_optional_Snapshot_1e592::__Cr_op_deref_67575(GrowingSidetable::<
                __Cr_optional_Snapshot_1e592,
                BlockIndex,
            >::detail_op_index_BlockIndex_8a14b(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index(block),
            )),
        );
        (*this).is_temporary_ = true;
    }

    #[inline]
    pub unsafe fn CloseTemporaryVariableSnapshot(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::turboshaft_Seal_6d017(&raw mut (*this).table_.base.base);
        (*this).is_temporary_ = false;
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_b471c(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_77567(this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_5b86::Get(
                    Self::Asm::<Assembler_GraphVisitor_5b86>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_5b86::output_graph(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_a9b00(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_5b86::input_graph(Self::Asm::<
            Assembler_GraphVisitor_5b86,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_df939(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_5b86::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_5b86>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_bacf::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c3f8d(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_3ad00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_5b86>(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_5b86::output_graph(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_95da6(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_95da6(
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
                    Assembler_GraphVisitor_5b86::output_graph(Self::Asm::<Assembler_GraphVisitor_5b86>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_5b86,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_95da6(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_5b86,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c3f8d(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_2e5f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_5b86>(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MachineOptimizationReducer_4207> {
    #[inline]
    pub unsafe fn turboshaft_ctor_7b79c(this: *mut Self) {
        RequiredOptimizationReducer::<MachineOptimizationReducer_4207>::turboshaft_ctor_bc2fa(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer_4207>,
        );
        VariableReducer_VariableTable::<MachineOptimizationReducer_4207>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_9ab6,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_bfa7b(this: *mut Self) {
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
        VariableReducer_VariableTable::<MachineOptimizationReducer_4207>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<MachineOptimizationReducer_4207>::turboshaft_dtor_716ef(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer_4207>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_545a4(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::turboshaft_Bind_Block_ptr_55d2d(
            this as *mut BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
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
        let merge_variables = VariableReducer_Bind_Lambda::<MachineOptimizationReducer_4207> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_4206::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_0fb31(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_cf3e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_cf3e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_cf3e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_9ab6,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_cf3e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_cf3e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_cf3e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_cf3e_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_67c61(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_21a45(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_cf3e_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_a190c(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer_eec5>>::turboshaft_ReduceGoto_Block_ptr_bool_874bf(this as *mut BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_eec5>>, destination, is_backedge);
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_9ab6::Get(
                    Self::Asm::<Assembler_GraphVisitor_9ab6>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_f8463(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm::<
            Assembler_GraphVisitor_9ab6,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_21a45(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_9ab6::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_9ab6>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_4206::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_18c82(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_e99dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_cb287(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_cb287(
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
                    Assembler_GraphVisitor_9ab6::output_graph(Self::Asm::<Assembler_GraphVisitor_9ab6>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_9ab6,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_cb287(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_9ab6,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_18c82(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_1a6cc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_e806 =
    VariableReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>>;

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn turboshaft_ctor_09228(this: *mut Self) {
        RequiredOptimizationReducer_bb3f::turboshaft_ctor_e77d2(this as *mut RequiredOptimizationReducer_bb3f);
        VariableReducer_e806_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_7bc5::input_graph(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_7bc5,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_14777(this: *mut Self) {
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
        VariableReducer_e806_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_bb3f::turboshaft_dtor_73231(this as *mut RequiredOptimizationReducer_bb3f);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_5694b(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5545::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_5545, new_block);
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
        let merge_variables = VariableReducer_e806_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_937e::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a0ef9(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_24a7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_24a7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_24a7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_7bc5,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_24a7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_24a7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_24a7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_24a7_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_c7ef>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_7b6aa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7bc5>(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_9c804(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_24a7_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_58977(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5545>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_1a170(this as *mut UniformReducerAdapter<ValueNumberingReducer_5545>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_7bc5::Get(
                    Self::Asm::<Assembler_GraphVisitor_7bc5>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_7bc5::output_graph(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_51b50(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_7bc5::input_graph(Self::Asm::<
            Assembler_GraphVisitor_7bc5,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_9c804(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_7bc5::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_7bc5>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_937e::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_ace91(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c7ef>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_bd811(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7bc5>(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_7bc5::output_graph(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_0682b(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_0682b(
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
                    Assembler_GraphVisitor_7bc5::output_graph(Self::Asm::<Assembler_GraphVisitor_7bc5>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_7bc5,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_0682b(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_7bc5,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_ace91(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c7ef>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_584aa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7bc5>(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MachineOptimizationReducer_de0b> {
    #[inline]
    pub unsafe fn turboshaft_ctor_457b5(this: *mut Self) {
        RequiredOptimizationReducer::<MachineOptimizationReducer_de0b>::turboshaft_ctor_2e4ed(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer_de0b>,
        );
        VariableReducer_VariableTable::<MachineOptimizationReducer_de0b>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_1865::input_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_1865,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_2a12a(this: *mut Self) {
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
        VariableReducer_VariableTable::<MachineOptimizationReducer_de0b>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<MachineOptimizationReducer_de0b>::turboshaft_dtor_d7a76(
            this as *mut RequiredOptimizationReducer<MachineOptimizationReducer_de0b>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_326d4(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_8925::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_8925, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<MachineOptimizationReducer_de0b> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ca29::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_3e110(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_67ec::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_67ec::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_67ec_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_1865,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_67ec::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_67ec::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_67ec_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_67ec_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_acde2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_0d62c(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_67ec_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_68659(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_8925>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_35267(this as *mut UniformReducerAdapter<ValueNumberingReducer_8925>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_1865::Get(
                    Self::Asm::<Assembler_GraphVisitor_1865>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_1865::output_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_09493(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_1865::input_graph(Self::Asm::<
            Assembler_GraphVisitor_1865,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_0d62c(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_1865::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_1865>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ca29::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_94703(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8cbd4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_1865::output_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_7fb7c(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_7fb7c(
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
                    Assembler_GraphVisitor_1865::output_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_1865,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_7fb7c(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_1865,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_94703(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_3d905(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<MaglevAssertTypesReducer_48ed> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5a965(this: *mut Self) {
        RequiredOptimizationReducer::<MaglevAssertTypesReducer_48ed>::turboshaft_ctor_e7f52(
            this as *mut RequiredOptimizationReducer<MaglevAssertTypesReducer_48ed>,
        );
        VariableReducer_VariableTable::<MaglevAssertTypesReducer_48ed>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_46d9,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_bc15f(this: *mut Self) {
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
        VariableReducer_VariableTable::<MaglevAssertTypesReducer_48ed>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<MaglevAssertTypesReducer_48ed>::turboshaft_dtor_4a03e(
            this as *mut RequiredOptimizationReducer<MaglevAssertTypesReducer_48ed>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_97e53(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5f26::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_5f26, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<MaglevAssertTypesReducer_48ed> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_9f26::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_44a15(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_9e3d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_9e3d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_9e3d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_46d9,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_9e3d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_9e3d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_9e3d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_9e3d_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_35c5e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_51753(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_9e3d_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_c4b67(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_15e1::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_522a6(
                this as *mut UniformReducerAdapter_15e1,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_46d9::Get(
                    Self::Asm::<Assembler_GraphVisitor_46d9>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_46d9::output_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_dc4ad(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<
            Assembler_GraphVisitor_46d9,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_51753(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_46d9::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_46d9>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_9f26::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_60290(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_800b1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_46d9::output_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_faa60(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_faa60(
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
                    Assembler_GraphVisitor_46d9::output_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_46d9,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_faa60(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_46d9,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_60290(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5f5df::<UntaggedUnion<EagerFrameState, LazyFrameState>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_44b5 =
    VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>>;

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn turboshaft_ctor_cc38e(this: *mut Self) {
        RequiredOptimizationReducer_7b4c::turboshaft_ctor_b5bc1(this as *mut RequiredOptimizationReducer_7b4c);
        VariableReducer_44b5_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_728f::input_graph(Self::Asm::<Assembler_728f>(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_d1f75(this: *mut Self) {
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
        VariableReducer_44b5_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_7b4c::turboshaft_dtor_1c1ca(this as *mut RequiredOptimizationReducer_7b4c);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_62a2a(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_ee82::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_ee82, new_block);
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
        let merge_variables = VariableReducer_44b5_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_b62e::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_860da(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_a7bd::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_a7bd::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_a7bd_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector::<pair_Variable_OpIndex>::new(Assembler_728f::phase_zone(
                    Self::Asm::<Assembler_728f>(this),
                ));
                let mut begin_2 =
                    IntrusiveSet_Variable_a7bd::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_a7bd::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_a7bd_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_a7bd_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_b59b3(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_effb8(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_a7bd_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_8e9b4(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_13e72(this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_728f::Get(
                    Self::Asm::<Assembler_728f>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_728f::output_graph(Self::Asm::<Assembler_728f>(this)),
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
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_effb8(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_728f::generating_unreachable_operations(Self::Asm::<Assembler_728f>(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_b62e::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_8ef1d(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_98720(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(Assembler_728f::output_graph(Self::Asm::<Assembler_728f>(this)), *inputs.op_index(0)),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_7267f(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_7267f(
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
                    Assembler_728f::output_graph(Self::Asm::<Assembler_728f>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)));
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_7267f(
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
                ZoneVector::<OpIndex>::new(Assembler_728f::phase_zone(Self::Asm::<Assembler_728f>(this)));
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_8ef1d(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_62237::<UntaggedUnion<EagerFrameState, LazyFrameState>>(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<SelectLoweringReducer_4c77> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e3afa(this: *mut Self) {
        RequiredOptimizationReducer::<SelectLoweringReducer_4c77>::turboshaft_ctor_24e28(
            this as *mut RequiredOptimizationReducer<SelectLoweringReducer_4c77>,
        );
        VariableReducer_VariableTable::<SelectLoweringReducer_4c77>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_bef9,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_b5fe8(this: *mut Self) {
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
        VariableReducer_VariableTable::<SelectLoweringReducer_4c77>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<SelectLoweringReducer_4c77>::turboshaft_dtor_5ace4(
            this as *mut RequiredOptimizationReducer<SelectLoweringReducer_4c77>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_df491(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_0cb1::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_0cb1, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<SelectLoweringReducer_4c77> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bf93::StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_538(
            &raw mut (*this).table_.base,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_)
                .to_Vector_const_Snapshot(),
            &raw const merge_variables,
        );
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_5dc6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5dc6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5dc6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_bef9,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_5dc6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5dc6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5dc6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5dc6_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_36dc7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_47c37(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5dc6_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_03858(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0cb1>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_45881(this as *mut UniformReducerAdapter<ValueNumberingReducer_0cb1>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_bef9::Get(
                    Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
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
}

impl VariableReducer<TypedOptimizationsReducer_5b99> {
    #[inline]
    pub unsafe fn turboshaft_ctor_90069(this: *mut Self) {
        RequiredOptimizationReducer::<TypedOptimizationsReducer_5b99>::turboshaft_ctor_6da45(
            this as *mut RequiredOptimizationReducer<TypedOptimizationsReducer_5b99>,
        );
        VariableReducer_VariableTable::<TypedOptimizationsReducer_5b99>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_c1bf::input_graph(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_c1bf,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_ce975(this: *mut Self) {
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
        VariableReducer_VariableTable::<TypedOptimizationsReducer_5b99>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<TypedOptimizationsReducer_5b99>::turboshaft_dtor_29bd2(
            this as *mut RequiredOptimizationReducer<TypedOptimizationsReducer_5b99>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_c3d29(this: *mut Self, new_block: *mut Block) {
        TypeInferenceReducer::<EmitProjectionReducer_511d>::turboshaft_Bind_Block_ptr_846d5(
            this as *mut TypeInferenceReducer<EmitProjectionReducer_511d>,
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
        let merge_variables = VariableReducer_Bind_Lambda::<TypedOptimizationsReducer_5b99> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_d2b5::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_cb6d5(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_89e3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_89e3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_89e3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_c1bf,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_89e3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_89e3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_89e3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_89e3_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_9daa3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c1bf>(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_84576(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_89e3_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_fccec(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_4e5a0(this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_c1bf::Get(
                    Self::Asm::<Assembler_GraphVisitor_c1bf>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_c1bf::output_graph(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_da772(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_c1bf::input_graph(Self::Asm::<
            Assembler_GraphVisitor_c1bf,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_84576(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_c1bf::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_c1bf>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_d2b5::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_73a2f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_e617b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c1bf>(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_c1bf::output_graph(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_35fdf(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_35fdf(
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
                    Assembler_GraphVisitor_c1bf::output_graph(Self::Asm::<Assembler_GraphVisitor_c1bf>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_c1bf,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_35fdf(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_c1bf,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_73a2f(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5005b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c1bf>(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmInJSInliningReducer_25a5> {
    #[inline]
    pub unsafe fn turboshaft_ctor_39a56(this: *mut Self) {
        RequiredOptimizationReducer::<WasmInJSInliningReducer_25a5>::turboshaft_ctor_20dac(
            this as *mut RequiredOptimizationReducer<WasmInJSInliningReducer_25a5>,
        );
        VariableReducer_VariableTable::<WasmInJSInliningReducer_25a5>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_242c::input_graph(Self::Asm::<Assembler_GraphVisitor_242c>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_242c,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4a609(this: *mut Self) {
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
        VariableReducer_VariableTable::<WasmInJSInliningReducer_25a5>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<WasmInJSInliningReducer_25a5>::turboshaft_dtor_b2ef7(
            this as *mut RequiredOptimizationReducer<WasmInJSInliningReducer_25a5>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_2cd8f(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_0d5c::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_0d5c, new_block);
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
        let merge_variables = VariableReducer_Bind_Lambda::<WasmInJSInliningReducer_25a5> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a790::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_cd871(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_c7a3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c7a3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c7a3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_242c,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_c7a3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c7a3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c7a3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c7a3_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_ea417(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_d8a79(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c7a3_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_88952(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_5391b(this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>, destination, is_backedge));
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_242c::Get(
                    Self::Asm::<Assembler_GraphVisitor_242c>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_242c::output_graph(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_d2462(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_242c::input_graph(Self::Asm::<
            Assembler_GraphVisitor_242c,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_d8a79(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_242c>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a790::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7f635(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_12979(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_242c::output_graph(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_3153b(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_3153b(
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
                    Assembler_GraphVisitor_242c::output_graph(Self::Asm::<Assembler_GraphVisitor_242c>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_242c,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_3153b(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_242c,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7f635(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_e3d35::<UntaggedUnion<EagerFrameState, LazyFrameState>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_32d49(this: *mut Self) {
        RequiredOptimizationReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_ctor_d002d(this as *mut RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>);
        VariableReducer_VariableTable::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_a13d::input_graph(Self::Asm::<Assembler_GraphVisitor_a13d>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_a13d,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_2fd74(this: *mut Self) {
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
        VariableReducer_VariableTable::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_dtor_639ef(this as *mut RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_050e4(this: *mut Self, new_block: *mut Block) {
        WasmGCTypedOptimizationReducer_50fe::Bind(this as *mut WasmGCTypedOptimizationReducer_50fe, new_block);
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
            VariableReducer_Bind_Lambda::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>> {
                this_: this,
            };
        ChangeTrackingSnapshotTable_VariableTable_f16b::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_f3829(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_84cd::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_84cd::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_84cd_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_a13d,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_84cd::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_84cd::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_84cd_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_84cd_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9dfd>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_6175f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_ff2c5(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_84cd_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_90817(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_5133::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_572d4(
                this as *mut UniformReducerAdapter_5133,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_a13d::Get(
                    Self::Asm::<Assembler_GraphVisitor_a13d>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_a13d::output_graph(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_8db1d(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_a13d::input_graph(Self::Asm::<
            Assembler_GraphVisitor_a13d,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_ff2c5(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_a13d::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_a13d>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_f16b::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_23e66(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_9dfd>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_8e690(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_a13d::output_graph(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_e7812(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_e7812(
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
                    Assembler_GraphVisitor_a13d::output_graph(Self::Asm::<Assembler_GraphVisitor_a13d>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_a13d,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_e7812(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_a13d,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_23e66(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_9dfd>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_caa91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

pub type VariableReducer_71aa =
    VariableReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>>;

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn turboshaft_ctor_72101(this: *mut Self) {
        RequiredOptimizationReducer_cdde::turboshaft_ctor_077fe(this as *mut RequiredOptimizationReducer_cdde);
        VariableReducer_71aa_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_c47c::input_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_c47c,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_70187(this: *mut Self) {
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
        VariableReducer_71aa_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_cdde::turboshaft_dtor_55e74(this as *mut RequiredOptimizationReducer_cdde);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_0d2c6(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_71aa_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_23fe::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7efa7(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_1ba9::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_1ba9::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_1ba9_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_c47c,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_1ba9::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_1ba9::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_1ba9_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_1ba9_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_7b348(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_aad54(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_1ba9_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_806be(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_7a08::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_420c6(
                this as *mut UniformReducerAdapter_7a08,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_c47c::Get(
                    Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_c47c::output_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_594df(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_c47c::input_graph(Self::Asm::<
            Assembler_GraphVisitor_c47c,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_aad54(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_c47c::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_c47c>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_23fe::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7445f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_f6564(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_c47c::output_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_37a47(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_37a47(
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
                    Assembler_GraphVisitor_c47c::output_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_c47c,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_37a47(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_c47c,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7445f(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5b84c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_91fd6(this: *mut Self) {
        RequiredOptimizationReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_ctor_5c543(
            this as *mut RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
        );
        VariableReducer_VariableTable::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)))
                as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_bef9,
            >(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_ec687(this: *mut Self) {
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
        VariableReducer_VariableTable::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::dtor(
            &raw mut (*this).table_,
        );
        RequiredOptimizationReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_dtor_ab4e7(
            this as *mut RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_5a9b5(this: *mut Self, new_block: *mut Block) {
        VariableReducer::<SelectLoweringReducer_4c77>::turboshaft_Bind_Block_ptr_df491(
            this as *mut VariableReducer<SelectLoweringReducer_4c77>,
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
            VariableReducer_Bind_Lambda::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_88c8::StartNewSnapshot_Vector_const_Snapshot_Lambda_ref_538(
            &raw mut (*this).table_.base,
            base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_)
                .to_Vector_const_Snapshot(),
            &raw const merge_variables,
        );
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_5d99::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5d99::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5d99_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                        Assembler_GraphVisitor_bef9,
                    >(
                        this
                    )));
                let mut begin_2 =
                    IntrusiveSet_Variable_5d99::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5d99::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5d99_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5d99_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_36dc7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_47c37(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5d99_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_d8136(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = VariableReducer::<SelectLoweringReducer_4c77>::turboshaft_ReduceGoto_Block_ptr_bool_03858(
            this as *mut VariableReducer<SelectLoweringReducer_4c77>,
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
                let pending_phi = Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_bef9::Get(
                    Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                    *pending_phi_idx,
                ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_7b8ce(this: *mut Self, n: usize) -> bool {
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
        let can_create = (Graph::max_merge_pred_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm::<
            Assembler_GraphVisitor_bef9,
        >(this))) as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer<WasmRevecReducer_77c2> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0d9ea(this: *mut Self) {
        RequiredOptimizationReducer::<WasmRevecReducer_77c2>::turboshaft_ctor_b6ae8(
            this as *mut RequiredOptimizationReducer<WasmRevecReducer_77c2>,
        );
        VariableReducer_VariableTable::<WasmRevecReducer_77c2>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(
                this,
            )),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_WasmRevecReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_WasmRevecReducer,
            >(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(
                this,
            )),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_WasmRevecReducer,
            >(
                this
            )));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(
                this,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_78a4f(this: *mut Self) {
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
        VariableReducer_VariableTable::<WasmRevecReducer_77c2>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<WasmRevecReducer_77c2>::turboshaft_dtor_9e5c3(
            this as *mut RequiredOptimizationReducer<WasmRevecReducer_77c2>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_06cf1(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<WasmRevecReducer_77c2> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_7b85::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_f5897(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_2e2e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_2e2e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_2e2e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(
                        Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                    ));
                let mut begin_2 =
                    IntrusiveSet_Variable_2e2e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_2e2e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_2e2e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_2e2e_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_461d>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_ab807(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_93dee(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_2e2e_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_2a009(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(UniformReducerAdapter::<EmitProjectionReducer_aeb9>::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_019a4(this as *mut UniformReducerAdapter<EmitProjectionReducer_aeb9>, destination, is_backedge));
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
                    Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_WasmRevecReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                        *pending_phi_idx,
                    ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_WasmRevecReducer,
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_9e54b(this: *mut Self, n: usize) -> bool {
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
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_WasmRevecReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_WasmRevecReducer,
            >(this))) as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_93dee(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_WasmRevecReducer::generating_unreachable_operations(Self::Asm::<
            Assembler_GraphVisitor_WasmRevecReducer,
        >(this))
        {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_7b85::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_375ad(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_461d>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_d77fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm::<
                    Assembler_GraphVisitor_WasmRevecReducer,
                >(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_a120c(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_a120c(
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
                    Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_WasmRevecReducer,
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_WasmRevecReducer,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_a120c(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_WasmRevecReducer,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_375ad(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_461d>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_127d3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl VariableReducer<WasmShuffleReducer_c6d1> {
    #[inline]
    pub unsafe fn turboshaft_ctor_8f608(this: *mut Self) {
        RequiredOptimizationReducer::<WasmShuffleReducer_c6d1>::turboshaft_ctor_c46b9(
            this as *mut RequiredOptimizationReducer<WasmShuffleReducer_c6d1>,
        );
        VariableReducer_VariableTable::<WasmShuffleReducer_c6d1>::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
            ),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = GrowingBlockSidetable::<__Cr_optional_Snapshot_1e592>::new_usize(
            Graph::block_count(Assembler_GraphVisitor_WasmShuffleReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_WasmShuffleReducer,
            >(this))) as usize,
            __Cr_optional_Snapshot_1e592::__Cr_new_nullopt_t_7c9c5(nullopt),
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
            ),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
            ));
        ZoneAbslFlatHashMap_BlockIndex_780c::internal_ctor_Zone_ptr_usize_e91cf(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(
                Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
            ),
            0,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_bafc3(this: *mut Self) {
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
        VariableReducer_VariableTable::<WasmShuffleReducer_c6d1>::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<WasmShuffleReducer_c6d1>::turboshaft_dtor_28c65(
            this as *mut RequiredOptimizationReducer<WasmShuffleReducer_c6d1>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_b054d(this: *mut Self, new_block: *mut Block) {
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
        let merge_variables = VariableReducer_Bind_Lambda::<WasmShuffleReducer_c6d1> { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_c906::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7183c(&raw mut (*this).table_.base, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<OpIndex, VariableData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_variables);
        (*this).current_block_ = new_block;
        if Block::IsLoop(new_block) {
            // When starting a loop, we need to create a PendingLoopPhi for each
            // currently active variable (except those that are marked as
            // loop-invariant).
            let active_loop_variables_begin =
                IntrusiveSet_Variable_e876::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e876::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e876_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector::<pair_Variable_OpIndex>::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(
                        Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                    ));
                let mut begin_2 =
                    IntrusiveSet_Variable_e876::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e876::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e876_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e876_iterator::base_op_deref_562dd(&raw mut begin_2);
                    let rep = (*SnapshotTableKey::<
                        OpIndex,
                        VariableData,
                        turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
                    >::data(&raw mut var))
                    .rep;
                    let pending_loop_phi = V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_a7ac1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var), RegisterRepresentation::new_MaybeRegisterRepresentation(rep)));
                    Self::turboshaft_SetVariable_Variable_OpIndex_36b06(this, var, pending_loop_phi.base);
                    ZoneVector::<pair_Variable_OpIndex>::internal_push_back_T_687cb(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_V_Any_ref(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e876_iterator::base_op_inc_f5863(&raw mut begin_2);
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
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_0dfd1(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        let result = V::<None_>::new_OpIndex(
            UniformReducerAdapter_c9da::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_598be(
                this as *mut UniformReducerAdapter_c9da,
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
                    Operation::Cast_const::<PendingLoopPhiOp>(Assembler_GraphVisitor_WasmShuffleReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                        *pending_phi_idx,
                    ));
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_WasmShuffleReducer,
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
    pub unsafe fn turboshaft_CanCreateNVariables_usize_c866c(this: *mut Self, n: usize) -> bool {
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
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_WasmShuffleReducer::input_graph(Self::Asm::<
                Assembler_GraphVisitor_WasmShuffleReducer,
            >(this))) as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_36b06(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_WasmShuffleReducer::generating_unreachable_operations(Self::Asm::<
            Assembler_GraphVisitor_WasmShuffleReducer,
        >(this))
        {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_c906::Set(&raw mut (*this).table_.base, var, new_index);
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_50846(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_7062c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm::<
                    Assembler_GraphVisitor_WasmShuffleReducer,
                >(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_24122(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_24122(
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
                    Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm::<
                        Assembler_GraphVisitor_WasmShuffleReducer,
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_WasmShuffleReducer,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_24122(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_WasmShuffleReducer,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_50846(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_acf81(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_GetActiveLoopVariablesIndex<AfterNext> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<AfterNext>,
}

#[cfg(feature = "unittests")]
pub type VariableReducer_2c3b_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

pub type VariableReducer_17bd_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
>;

pub type VariableReducer_60fb_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>,
>;

pub type VariableReducer_2da5_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>,
>;

pub type VariableReducer_6376_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
>;

pub type VariableReducer_e806_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>,
>;

pub type VariableReducer_44b5_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>,
>;

pub type VariableReducer_71aa_GetActiveLoopVariablesIndex = VariableReducer_GetActiveLoopVariablesIndex<
    WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
>;

impl<AfterNext: Copy> VariableReducer_GetActiveLoopVariablesIndex<AfterNext> {
    #[inline]
    pub unsafe fn call(
        self,
        mut var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    ) -> *mut IntrusiveSetIndex {
        &raw mut (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_VariableTable<AfterNext> {
    pub base: ChangeTrackingSnapshotTable<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>,
    pub active_loop_variables: ZoneIntrusiveSet<
        SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        VariableReducer_GetActiveLoopVariablesIndex<AfterNext>,
    >,
    pub _of: std::marker::PhantomData<AfterNext>,
}

impl<AfterNext: Copy> VariableReducer_VariableTable<AfterNext> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable::<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>::dtor::<16, 16>(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, VariableData>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable::<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>::ctor(
            this as *mut ChangeTrackingSnapshotTable<Self, OpIndex, VariableData>,
            zone,
        );
        ZoneIntrusiveSet::<
            SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
            VariableReducer_GetActiveLoopVariablesIndex<AfterNext>,
        >::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_GetActiveLoopVariablesIndex::<AfterNext> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn OnValueChange(
        this: *mut Self,
        mut var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        if (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet::<
                SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
                VariableReducer_GetActiveLoopVariablesIndex<AfterNext>,
            >::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet::<
                SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
                VariableReducer_GetActiveLoopVariablesIndex<AfterNext>,
            >::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

#[cfg(feature = "unittests")]
pub type VariableReducer_2c3b_VariableTable =
    VariableReducer_VariableTable<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>>;

pub type VariableReducer_17bd_VariableTable =
    VariableReducer_VariableTable<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>>;

pub type VariableReducer_60fb_VariableTable = VariableReducer_VariableTable<
    LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>,
>;

pub type VariableReducer_2da5_VariableTable = VariableReducer_VariableTable<
    turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>,
>;

pub type VariableReducer_6376_VariableTable = VariableReducer_VariableTable<
    LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
>;

pub type VariableReducer_e806_VariableTable =
    VariableReducer_VariableTable<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>>;

pub type VariableReducer_44b5_VariableTable =
    VariableReducer_VariableTable<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>>;

pub type VariableReducer_71aa_VariableTable =
    VariableReducer_VariableTable<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>>;

impl<AfterNext: Copy> VariableReducer<AfterNext> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }

    #[inline]
    pub unsafe fn GetVariable(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    ) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::turboshaft_Get_T_const_6e83d(&raw const (*this).table_.base.base, var)
    }

    #[inline]
    pub unsafe fn GetPredecessorValue(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        predecessor_index: i32,
    ) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::turboshaft_GetPredecessorValue_T_i32_fc4f7(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_SetVariable_Variable_OpIndex_47c37(
        this: *mut Self,
        var: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        new_index: OpIndex,
    ) {
        if Assembler_GraphVisitor_bef9::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_bef9>(
            this,
        )) {
            return;
        }
        ChangeTrackingSnapshotTable::<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>::Set(
            &raw mut (*this).table_.base,
            var,
            new_index,
        );
    }

    #[inline]
    pub unsafe fn NewLoopInvariantVariable(
        this: *mut Self,
        rep: MaybeRegisterRepresentation,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable::<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>::NewKey::<16>(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }

    #[inline]
    pub unsafe fn NewVariable(
        this: *mut Self,
        rep: MaybeRegisterRepresentation,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable::<VariableReducer_VariableTable<AfterNext>, OpIndex, VariableData>::NewKey::<16>(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }

    /// SealAndSaveVariableSnapshot seals the current snapshot, and stores it in
    /// {block_to_snapshot_mapping_}, so that it can be used for later merging.
    #[inline]
    pub unsafe fn SealAndSaveVariableSnapshot(this: *mut Self) {
        if SnapshotTable_OpIndex_VariableData::IsSealed(&raw mut (*this).table_.base.base) {
            return;
        }
        let a_1 = SnapshotTable_OpIndex_VariableData::turboshaft_Seal_6d017(&raw mut (*this).table_.base.base);
        __Cr_optional_Snapshot_1e592::__Cr_op_assign_T_444_1bbeb(
            GrowingSidetable::<__Cr_optional_Snapshot_1e592, BlockIndex>::detail_op_index_BlockIndex_8a14b(
                &raw mut (*this).block_to_snapshot_mapping_.base,
                Block::index((*this).current_block_),
            ),
            a_1,
        );
        (*this).current_block_ = std::ptr::null::<Block>();
    }

    #[inline]
    pub unsafe fn turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a9b65(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_234d7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, VectorOf_Vector_const_OpIndex_ref(inputs), RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep))
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
            Graph::Get(
                Assembler_GraphVisitor_bef9::output_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
                *inputs.op_index(0),
            ),
        ) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::turboshaft_MergeFrameState_Vector_const_OpIndex_23057(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_MergeFrameState_Vector_const_OpIndex_23057(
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
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_bef9,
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
                let merged_parent_frame_state = Self::turboshaft_MergeFrameState_Vector_const_OpIndex_23057(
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
                ZoneVector::<OpIndex>::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<
                    Assembler_GraphVisitor_bef9,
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
                let new_input = Self::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a9b65(
                    this,
                    base_VectorOf_T_256_de741::<OpIndex>(&raw mut indices_to_merge).to_Vector_const_OpIndex_OpIndex(),
                    rep.base,
                );
                SmallVector_OpIndex_32::push_back(new_inputs, new_input);
            }
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_ad050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 32, 128>(new_inputs).to_Vector_const_OpIndex_OpIndex(), (*first_frame).inlined, (*first_frame).data).base
    }
}

impl<T: Copy, U: Copy>
    VariableReducer<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>
{
    #[inline]
    pub unsafe fn turboshaft_dtor_0502f(this: *mut Self) {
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
        VariableReducer_VariableTable::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::turboshaft_dtor_8b1c1(
            this as *mut RequiredOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        );
    }
}

impl<T: Copy, U: Copy>
    VariableReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_44a91(this: *mut Self) {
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
        VariableReducer_VariableTable::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::turboshaft_dtor_144b5(
            this as *mut RequiredOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_Bind_Lambda<AfterNext> {
    pub this_: *mut VariableReducer<AfterNext>,
}

pub type VariableReducer_44b5_Bind_Lambda =
    VariableReducer_Bind_Lambda<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>>;

pub type VariableReducer_2da5_Bind_Lambda = VariableReducer_Bind_Lambda<
    turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>,
>;

pub type VariableReducer_71aa_Bind_Lambda =
    VariableReducer_Bind_Lambda<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>>;

pub type VariableReducer_60fb_Bind_Lambda =
    VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>>;

#[cfg(feature = "unittests")]
pub type VariableReducer_2c3b_Bind_Lambda =
    VariableReducer_Bind_Lambda<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>>;

pub type VariableReducer_e806_Bind_Lambda =
    VariableReducer_Bind_Lambda<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>>;

pub type VariableReducer_6376_Bind_Lambda = VariableReducer_Bind_Lambda<
    LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
>;

pub type VariableReducer_17bd_Bind_Lambda =
    VariableReducer_Bind_Lambda<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>>;

impl VariableReducer_Bind_Lambda<AssertTypesReducer_be4f> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_447b5(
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
                Assembler_GraphVisitor_18f2::output_graph(VariableReducer::<AssertTypesReducer_be4f>::Asm::<
                    Assembler_GraphVisitor_18f2,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_LoadRootRegister_acb41(
                    &raw mut (*VariableReducer::<AssertTypesReducer_be4f>::Asm::<Assembler_GraphVisitor_18f2>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_02ab
                    .base
                    .base
                    .base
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
        VariableReducer::<AssertTypesReducer_be4f>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_39e26((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<BlockInstrumentationReducer_813f> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_db881(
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
                Assembler_GraphVisitor_a18e::output_graph(VariableReducer::<BlockInstrumentationReducer_813f>::Asm::<
                    Assembler_GraphVisitor_a18e,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_LoadRootRegister_591df(
                    &raw mut (*VariableReducer::<BlockInstrumentationReducer_813f>::Asm::<Assembler_GraphVisitor_a18e>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_d150
                    .base
                    .base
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
        VariableReducer::<BlockInstrumentationReducer_813f>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_74d19((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_17bd_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_b5714(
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
                Assembler_GraphVisitor_81c9::output_graph(VariableReducer_17bd::Asm::<Assembler_GraphVisitor_81c9>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_LoadRootRegister_786eb(
                    &raw mut (*VariableReducer_17bd::Asm::<Assembler_GraphVisitor_81c9>((*this).this_))
                        .base_GraphVisitor_0735
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
        VariableReducer_17bd::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_224c2((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_cfa1> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_9c214(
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
                Assembler_GraphVisitor::output_graph(VariableReducer::<EmitProjectionReducer_cfa1>::Asm::<
                    Assembler_GraphVisitor,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_4859>>::turboshaft_LoadRootRegister_25b63(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_cfa1>::Asm::<Assembler_GraphVisitor>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_8ec1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                );
            }
        }
        VariableReducer::<EmitProjectionReducer_cfa1>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_9a4d0((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_e842> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_bb691(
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
                Assembler_ReschedulingReducer_GraphVisitor::output_graph(
                    VariableReducer::<EmitProjectionReducer_e842>::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_6d19>>::turboshaft_LoadRootRegister_e58c4(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_e842>::Asm::<
                        Assembler_ReschedulingReducer_GraphVisitor,
                    >((*this).this_))
                    .base_ReschedulingReducer_60b4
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
        VariableReducer::<EmitProjectionReducer_e842>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_636e6((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_06b8> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_d6488(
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
                Assembler_3cdf::output_graph(VariableReducer::<EmitProjectionReducer_06b8>::Asm::<Assembler_3cdf>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRootRegister_849f2(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_06b8>::Asm::<Assembler_3cdf>((*this).this_))
                        .base_SelectLoweringReducer_a2e4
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
        VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_be1b4((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer_a479> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_aad54(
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
                Assembler_9a5c::output_graph(VariableReducer::<EmitProjectionReducer_a479>::Asm::<Assembler_9a5c>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_LoadRootRegister_724f3(
                    &raw mut (*VariableReducer::<EmitProjectionReducer_a479>::Asm::<Assembler_9a5c>((*this).this_))
                        .base_SelectLoweringReducer_49ed
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
            }
        }
        VariableReducer::<EmitProjectionReducer_a479>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2eaf2((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<EmitProjectionReducer<ValueNumberingReducer_ed69>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_426fc(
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
                Assembler_ee4f::output_graph(
                    VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::Asm::<Assembler_ee4f>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadRootRegister_88501(
                    &raw mut (*VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::Asm::<
                        Assembler_ee4f,
                    >((*this).this_))
                    .base_ExplicitTruncationReducer_14fc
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
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_acff8((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<IfElseCascadeToSwitchReducer_84c6> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_f3489(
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
                Assembler_GraphVisitor_83cf::output_graph(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::Asm::<
                    Assembler_GraphVisitor_83cf,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadRootRegister_ec192(&raw mut (*VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::Asm::<Assembler_GraphVisitor_83cf>((*this).this_)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base);
            }
        }
        VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c6a4f((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LateEscapeAnalysisReducer_fa49> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_ccd09(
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
                Assembler_GraphVisitor_ba3d::output_graph(VariableReducer::<LateEscapeAnalysisReducer_fa49>::Asm::<
                    Assembler_GraphVisitor_ba3d,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_63d1>>::turboshaft_LoadRootRegister_b8b00(
                    &raw mut (*VariableReducer::<LateEscapeAnalysisReducer_fa49>::Asm::<Assembler_GraphVisitor_ba3d>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_7b6f
                    .base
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
        VariableReducer::<LateEscapeAnalysisReducer_fa49>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_5b3e0((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_60fb_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_4ab43(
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
                Assembler_GraphVisitor_0103::output_graph(VariableReducer_60fb::Asm::<Assembler_GraphVisitor_0103>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadRootRegister_20de1(
                    &raw mut (*VariableReducer_60fb::Asm::<Assembler_GraphVisitor_0103>((*this).this_))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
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
        VariableReducer_60fb::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_91455((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2da5_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_0b0fa(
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
                Assembler_GraphVisitor_23d7::output_graph(VariableReducer_2da5::Asm::<Assembler_GraphVisitor_23d7>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_12b0>>::turboshaft_LoadRootRegister_78201(
                    &raw mut (*VariableReducer_2da5::Asm::<Assembler_GraphVisitor_23d7>((*this).this_))
                        .base_GraphVisitor_7001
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
        VariableReducer_2da5::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_2d3a4((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_6376_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_79302(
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
                Assembler_GraphVisitor_e513::output_graph(VariableReducer_6376::Asm::<Assembler_GraphVisitor_e513>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_LoadRootRegister_0faea(
                    &raw mut (*VariableReducer_6376::Asm::<Assembler_GraphVisitor_e513>((*this).this_))
                        .base_GraphVisitor_0378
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
        VariableReducer_6376::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_fba82((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoopOptimizationReducer_e641> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_46e83(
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
                Assembler_GraphVisitor_8128::output_graph(VariableReducer::<LoopOptimizationReducer_e641>::Asm::<
                    Assembler_GraphVisitor_8128,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_924c>>::turboshaft_LoadRootRegister_cade2(
                    &raw mut (*VariableReducer::<LoopOptimizationReducer_e641>::Asm::<Assembler_GraphVisitor_8128>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_1f8f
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
        VariableReducer::<LoopOptimizationReducer_e641>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_b439f((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoopPeelingReducer_c5ed> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_31a3c(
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
                Assembler_GraphVisitor_9720::output_graph(VariableReducer::<LoopPeelingReducer_c5ed>::Asm::<
                    Assembler_GraphVisitor_9720,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_e3f4>>::turboshaft_LoadRootRegister_6954a(
                    &raw mut (*VariableReducer::<LoopPeelingReducer_c5ed>::Asm::<Assembler_GraphVisitor_9720>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_20bd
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
        VariableReducer::<LoopPeelingReducer_c5ed>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_49483((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_62398(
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
                Assembler_GraphVisitor_0a00::output_graph(VariableReducer::<
                    LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>,
                >::Asm::<Assembler_GraphVisitor_0a00>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_7f85>>::turboshaft_LoadRootRegister_417aa(
                    &raw mut (*VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::Asm::<
                        Assembler_GraphVisitor_0a00,
                    >((*this).this_))
                    .base_GraphVisitor_dc2a
                    .base
                    .base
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
        VariableReducer::<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a640d((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_b6c94(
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
                Assembler_GraphVisitor_5b86::output_graph(VariableReducer::<
                    LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>,
                >::Asm::<Assembler_GraphVisitor_5b86>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_LoadRootRegister_1a9e7(
                    &raw mut (*VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::Asm::<
                        Assembler_GraphVisitor_5b86,
                    >((*this).this_))
                    .base_GraphVisitor_55f6
                    .base
                    .base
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
        VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_c3f8d((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<MachineOptimizationReducer_4207> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_333f1(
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
                Assembler_GraphVisitor_9ab6::output_graph(VariableReducer::<MachineOptimizationReducer_4207>::Asm::<
                    Assembler_GraphVisitor_9ab6,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_3092>>::turboshaft_LoadRootRegister_084dd(
                    &raw mut (*VariableReducer::<MachineOptimizationReducer_4207>::Asm::<Assembler_GraphVisitor_9ab6>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_2c35
                    .base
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
        VariableReducer::<MachineOptimizationReducer_4207>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_18c82((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_e806_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_146dd(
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
                Assembler_GraphVisitor_7bc5::output_graph(VariableReducer_e806::Asm::<Assembler_GraphVisitor_7bc5>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_c7ef>>::turboshaft_LoadRootRegister_3ac9f(
                    &raw mut (*VariableReducer_e806::Asm::<Assembler_GraphVisitor_7bc5>((*this).this_))
                        .base_GraphVisitor_e8b0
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
        VariableReducer_e806::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_ace91((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<MachineOptimizationReducer_de0b> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_4ca0a(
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
                Assembler_GraphVisitor_1865::output_graph(VariableReducer::<MachineOptimizationReducer_de0b>::Asm::<
                    Assembler_GraphVisitor_1865,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadRootRegister_d51b3(
                    &raw mut (*VariableReducer::<MachineOptimizationReducer_de0b>::Asm::<Assembler_GraphVisitor_1865>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_6ac1
                    .base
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
        VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_94703((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<MaglevAssertTypesReducer_48ed> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_9f793(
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
                Assembler_GraphVisitor_46d9::output_graph(VariableReducer::<MaglevAssertTypesReducer_48ed>::Asm::<
                    Assembler_GraphVisitor_46d9,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_LoadRootRegister_6b499(
                    &raw mut (*VariableReducer::<MaglevAssertTypesReducer_48ed>::Asm::<Assembler_GraphVisitor_46d9>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        VariableReducer::<MaglevAssertTypesReducer_48ed>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_60290((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_44b5_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_f79e4(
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
                Assembler_728f::output_graph(VariableReducer_44b5::Asm::<Assembler_728f>((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadRootRegister_03c01(
                    &raw mut (*VariableReducer_44b5::Asm::<Assembler_728f>((*this).this_))
                        .base_BlockOriginTrackingReducer_7550
                        .base
                        .base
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
        VariableReducer_44b5::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_8ef1d((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl<AfterNext: Copy> VariableReducer_Bind_Lambda<AfterNext> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_e246b(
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
                Assembler_GraphVisitor_bef9::output_graph(VariableReducer::<AfterNext>::Asm::<
                    Assembler_GraphVisitor_bef9,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRootRegister_8f325(
                    &raw mut (*VariableReducer::<AfterNext>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
        VariableReducer::<AfterNext>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_a9b65((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<TypedOptimizationsReducer_5b99> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_5d783(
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
                Assembler_GraphVisitor_c1bf::output_graph(VariableReducer::<TypedOptimizationsReducer_5b99>::Asm::<
                    Assembler_GraphVisitor_c1bf,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b305>>::turboshaft_LoadRootRegister_8321e(
                    &raw mut (*VariableReducer::<TypedOptimizationsReducer_5b99>::Asm::<Assembler_GraphVisitor_c1bf>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_f483
                    .base
                    .base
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
        VariableReducer::<TypedOptimizationsReducer_5b99>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_73a2f((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<WasmInJSInliningReducer_25a5> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_9bd60(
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
                Assembler_GraphVisitor_242c::output_graph(VariableReducer::<WasmInJSInliningReducer_25a5>::Asm::<
                    Assembler_GraphVisitor_242c,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRootRegister_2ab80(
                    &raw mut (*VariableReducer::<WasmInJSInliningReducer_25a5>::Asm::<Assembler_GraphVisitor_242c>(
                        (*this).this_,
                    ))
                    .base_GraphVisitor_6ba4
                    .base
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
        VariableReducer::<WasmInJSInliningReducer_25a5>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7f635((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_4eb99(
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
                Assembler_GraphVisitor_a13d::output_graph(VariableReducer::<
                    WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>,
                >::Asm::<Assembler_GraphVisitor_a13d>(
                    (*this).this_
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_9dfd>>::turboshaft_LoadRootRegister_66087(&raw mut (*VariableReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::Asm::<Assembler_GraphVisitor_a13d>((*this).this_)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base);
            }
        }
        VariableReducer::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_23e66((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_71aa_Bind_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_49884(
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
                Assembler_GraphVisitor_c47c::output_graph(VariableReducer_71aa::Asm::<Assembler_GraphVisitor_c47c>(
                    (*this).this_,
                )),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadRootRegister_834f0(
                    &raw mut (*VariableReducer_71aa::Asm::<Assembler_GraphVisitor_c47c>((*this).this_))
                        .base_GraphVisitor_f667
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
        VariableReducer_71aa::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_7445f((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<WasmRevecReducer_77c2> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_867a6(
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
                Assembler_GraphVisitor_WasmRevecReducer::output_graph(VariableReducer::<WasmRevecReducer_77c2>::Asm::<
                    Assembler_GraphVisitor_WasmRevecReducer,
                >((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_461d>>::turboshaft_LoadRootRegister_60abf(&raw mut (*VariableReducer::<WasmRevecReducer_77c2>::Asm::<Assembler_GraphVisitor_WasmRevecReducer>((*this).this_)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base);
            }
        }
        VariableReducer::<WasmRevecReducer_77c2>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_375ad((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}

impl VariableReducer_Bind_Lambda<WasmShuffleReducer_c6d1> {
    #[inline]
    pub unsafe fn turboshaft_call_Variable_Vector_const_OpIndex_const_51748(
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
                Assembler_GraphVisitor_WasmShuffleReducer::output_graph(
                    VariableReducer::<WasmShuffleReducer_c6d1>::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(
                        (*this).this_,
                    ),
                ),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_LoadRootRegister_f7386(
                    &raw mut (*VariableReducer::<WasmShuffleReducer_c6d1>::Asm::<
                        Assembler_GraphVisitor_WasmShuffleReducer,
                    >((*this).this_))
                    .base_GraphVisitor_1be8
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
        VariableReducer::<WasmShuffleReducer_c6d1>::turboshaft_MergeOpIndices_Vector_const_OpIndex_MaybeRegisterRepresentatio_50846((*this).this_, predecessors, (*SnapshotTableKey::<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>::data(&raw mut var)).rep)
    }
}
