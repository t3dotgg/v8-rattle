// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/variable-reducer.h

use crate::imports::cout;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::intrusive_set::{
    IntrusiveSetIndex, IntrusiveSet_Variable_097e, IntrusiveSet_Variable_097e_iterator, IntrusiveSet_Variable_1ba9,
    IntrusiveSet_Variable_1ba9_iterator, IntrusiveSet_Variable_1c44, IntrusiveSet_Variable_1c44_iterator,
    IntrusiveSet_Variable_24a7, IntrusiveSet_Variable_24a7_iterator, IntrusiveSet_Variable_2e2e,
    IntrusiveSet_Variable_2e2e_iterator, IntrusiveSet_Variable_2ea6, IntrusiveSet_Variable_2ea6_iterator,
    IntrusiveSet_Variable_3ad2, IntrusiveSet_Variable_3ad2_iterator, IntrusiveSet_Variable_51f2,
    IntrusiveSet_Variable_51f2_iterator, IntrusiveSet_Variable_5d99, IntrusiveSet_Variable_5d99_iterator,
    IntrusiveSet_Variable_5dc6, IntrusiveSet_Variable_5dc6_iterator, IntrusiveSet_Variable_5ef7,
    IntrusiveSet_Variable_5ef7_iterator, IntrusiveSet_Variable_67ec, IntrusiveSet_Variable_67ec_iterator,
    IntrusiveSet_Variable_84cd, IntrusiveSet_Variable_84cd_iterator, IntrusiveSet_Variable_8604,
    IntrusiveSet_Variable_8604_iterator, IntrusiveSet_Variable_89e3, IntrusiveSet_Variable_89e3_iterator,
    IntrusiveSet_Variable_9e3d, IntrusiveSet_Variable_9e3d_iterator, IntrusiveSet_Variable_a0e3,
    IntrusiveSet_Variable_a0e3_iterator, IntrusiveSet_Variable_a7bd, IntrusiveSet_Variable_a7bd_iterator,
    IntrusiveSet_Variable_c5c7, IntrusiveSet_Variable_c5c7_iterator, IntrusiveSet_Variable_c7a3,
    IntrusiveSet_Variable_c7a3_iterator, IntrusiveSet_Variable_ccff, IntrusiveSet_Variable_ccff_iterator,
    IntrusiveSet_Variable_cef3, IntrusiveSet_Variable_cef3_iterator, IntrusiveSet_Variable_cf3e,
    IntrusiveSet_Variable_cf3e_iterator, IntrusiveSet_Variable_dd68, IntrusiveSet_Variable_dd68_iterator,
    IntrusiveSet_Variable_e310, IntrusiveSet_Variable_e310_iterator, IntrusiveSet_Variable_e876,
    IntrusiveSet_Variable_e876_iterator, IntrusiveSet_Variable_e895, IntrusiveSet_Variable_e895_iterator,
    IntrusiveSet_Variable_ed50, IntrusiveSet_Variable_ed50_iterator, IntrusiveSet_Variable_fdac,
    IntrusiveSet_Variable_fdac_iterator, IntrusiveSet_Variable_fedb, IntrusiveSet_Variable_fedb_iterator,
};
use crate::src::base::small_vector::{SmallVector_OpIndex_32, SmallVector_const_FrameStateOp_ptr_32};
use crate::src::base::vector::{
    VectorOf_OpIndex, VectorOf_SmallVector_OpIndex_32_ref, VectorOf_Vector_const_OpIndex_ref, Vector_const_OpIndex,
    base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_d6605,
    base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_6db1a,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_09ac, AssemblerOpInterface_13d8, AssemblerOpInterface_14cc, AssemblerOpInterface_17cd,
    AssemblerOpInterface_1d24, AssemblerOpInterface_1ddc, AssemblerOpInterface_25c3, AssemblerOpInterface_2bb6,
    AssemblerOpInterface_2be5, AssemblerOpInterface_3260, AssemblerOpInterface_357f, AssemblerOpInterface_531a,
    AssemblerOpInterface_5af8, AssemblerOpInterface_62f8, AssemblerOpInterface_7df2, AssemblerOpInterface_8e3a,
    AssemblerOpInterface_907b, AssemblerOpInterface_93cf, AssemblerOpInterface_9451, AssemblerOpInterface_a414,
    AssemblerOpInterface_a4ef, AssemblerOpInterface_a9ac, AssemblerOpInterface_ac77, AssemblerOpInterface_b02a,
    AssemblerOpInterface_bed2, AssemblerOpInterface_c410, AssemblerOpInterface_e891, AssemblerOpInterface_ed2c,
    AssemblerOpInterface_f377, Assembler_3cdf, Assembler_728f, Assembler_9a5c, Assembler_GraphVisitor,
    Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2,
    Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86,
    Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf,
    Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6, Assembler_GraphVisitor_WasmRevecReducer,
    Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d, Assembler_GraphVisitor_a18e,
    Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf, Assembler_GraphVisitor_c47c,
    Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor, Assembler_ee4f,
};
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer_365f, BranchEliminationReducer_50a8, BranchEliminationReducer_809d,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{OpIndex, V_Any, V_None_};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    LoopStackCheckElisionReducer_4b9a, LoopStackCheckElisionReducer_ac2e,
};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, PendingLoopPhiOp, VariableData};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer_05cc, RequiredOptimizationReducer_20b7, RequiredOptimizationReducer_25a4,
    RequiredOptimizationReducer_2904, RequiredOptimizationReducer_2e19, RequiredOptimizationReducer_2f1f,
    RequiredOptimizationReducer_3f7f, RequiredOptimizationReducer_4351, RequiredOptimizationReducer_47bf,
    RequiredOptimizationReducer_4dbf, RequiredOptimizationReducer_521b, RequiredOptimizationReducer_56e4,
    RequiredOptimizationReducer_59c2, RequiredOptimizationReducer_5f6a, RequiredOptimizationReducer_60bf,
    RequiredOptimizationReducer_6288, RequiredOptimizationReducer_6af5, RequiredOptimizationReducer_75e0,
    RequiredOptimizationReducer_7b4c, RequiredOptimizationReducer_7d70, RequiredOptimizationReducer_8263,
    RequiredOptimizationReducer_8ec6, RequiredOptimizationReducer_a313, RequiredOptimizationReducer_b0e0,
    RequiredOptimizationReducer_bb3f, RequiredOptimizationReducer_c4f0, RequiredOptimizationReducer_c957,
    RequiredOptimizationReducer_cdde, RequiredOptimizationReducer_d136, RequiredOptimizationReducer_dec9,
};
use crate::src::compiler::turboshaft::sidetable::{
    detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda,
    turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_VariableTable_0662, ChangeTrackingSnapshotTable_VariableTable_0ed4,
    ChangeTrackingSnapshotTable_VariableTable_23fe, ChangeTrackingSnapshotTable_VariableTable_2643,
    ChangeTrackingSnapshotTable_VariableTable_2a62, ChangeTrackingSnapshotTable_VariableTable_35ce,
    ChangeTrackingSnapshotTable_VariableTable_4206, ChangeTrackingSnapshotTable_VariableTable_4a28,
    ChangeTrackingSnapshotTable_VariableTable_688f, ChangeTrackingSnapshotTable_VariableTable_76bf,
    ChangeTrackingSnapshotTable_VariableTable_7b85, ChangeTrackingSnapshotTable_VariableTable_801d,
    ChangeTrackingSnapshotTable_VariableTable_88c8, ChangeTrackingSnapshotTable_VariableTable_8d08,
    ChangeTrackingSnapshotTable_VariableTable_937e, ChangeTrackingSnapshotTable_VariableTable_9f26,
    ChangeTrackingSnapshotTable_VariableTable_a790, ChangeTrackingSnapshotTable_VariableTable_a88b,
    ChangeTrackingSnapshotTable_VariableTable_ad6a, ChangeTrackingSnapshotTable_VariableTable_b62e,
    ChangeTrackingSnapshotTable_VariableTable_bacf, ChangeTrackingSnapshotTable_VariableTable_bf93,
    ChangeTrackingSnapshotTable_VariableTable_c906, ChangeTrackingSnapshotTable_VariableTable_ca29,
    ChangeTrackingSnapshotTable_VariableTable_cca1, ChangeTrackingSnapshotTable_VariableTable_d2b5,
    ChangeTrackingSnapshotTable_VariableTable_da33, ChangeTrackingSnapshotTable_VariableTable_db39,
    ChangeTrackingSnapshotTable_VariableTable_ec9e, ChangeTrackingSnapshotTable_VariableTable_f16b,
    SnapshotTable_OpIndex_VariableData, Variable,
};
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer_5838;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_15e1, UniformReducerAdapter_1869, UniformReducerAdapter_24d3, UniformReducerAdapter_2788,
    UniformReducerAdapter_2e55, UniformReducerAdapter_2e9a, UniformReducerAdapter_3421, UniformReducerAdapter_3d8e,
    UniformReducerAdapter_4ac9, UniformReducerAdapter_4beb, UniformReducerAdapter_5133, UniformReducerAdapter_6738,
    UniformReducerAdapter_768b, UniformReducerAdapter_7827, UniformReducerAdapter_7a08, UniformReducerAdapter_85da,
    UniformReducerAdapter_8e5f, UniformReducerAdapter_9b64, UniformReducerAdapter_WasmRevecReducer_b5ae,
    UniformReducerAdapter_a5ea, UniformReducerAdapter_c9da, UniformReducerAdapter_cdc9, UniformReducerAdapter_da37,
    UniformReducerAdapter_eccd, UniformReducerAdapter_fa3e, UniformReducerAdapter_fd27,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0cb1, ValueNumberingReducer_0d5c, ValueNumberingReducer_22df, ValueNumberingReducer_40e2,
    ValueNumberingReducer_490a, ValueNumberingReducer_5545, ValueNumberingReducer_584f, ValueNumberingReducer_5969,
    ValueNumberingReducer_5f26, ValueNumberingReducer_6aca, ValueNumberingReducer_8925, ValueNumberingReducer_d082,
    ValueNumberingReducer_ed69, ValueNumberingReducer_ee82,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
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
    ZoneAbslFlatHashMap_BlockIndex_780c, ZoneIntrusiveSet_Variable_140f, ZoneIntrusiveSet_Variable_15b0,
    ZoneIntrusiveSet_Variable_268f, ZoneIntrusiveSet_Variable_2c93, ZoneIntrusiveSet_Variable_31b0,
    ZoneIntrusiveSet_Variable_3373, ZoneIntrusiveSet_Variable_53ed, ZoneIntrusiveSet_Variable_5660,
    ZoneIntrusiveSet_Variable_617a, ZoneIntrusiveSet_Variable_6bcf, ZoneIntrusiveSet_Variable_703c,
    ZoneIntrusiveSet_Variable_73b2, ZoneIntrusiveSet_Variable_7752, ZoneIntrusiveSet_Variable_79ce,
    ZoneIntrusiveSet_Variable_7b82, ZoneIntrusiveSet_Variable_808e, ZoneIntrusiveSet_Variable_82f2,
    ZoneIntrusiveSet_Variable_8b2a, ZoneIntrusiveSet_Variable_9603, ZoneIntrusiveSet_Variable_9da9,
    ZoneIntrusiveSet_Variable_a480, ZoneIntrusiveSet_Variable_ac33, ZoneIntrusiveSet_Variable_b641,
    ZoneIntrusiveSet_Variable_ba28, ZoneIntrusiveSet_Variable_d884, ZoneIntrusiveSet_Variable_dd35,
    ZoneIntrusiveSet_Variable_ed6b, ZoneIntrusiveSet_Variable_f438, ZoneIntrusiveSet_Variable_f86f,
    ZoneIntrusiveSet_Variable_fe6f, ZoneVector_OpIndex, ZoneVector_pair_Variable_OpIndex,
    internal_ZoneVector_Snapshot_9a288,
};

// VariableReducer always adds a RequiredOptimizationReducer, because phis
// with constant inputs introduced by `VariableReducer` need to be eliminated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9f3b {
    pub base: RequiredOptimizationReducer_8ec6,
    pub table_: VariableReducer_9f3b_VariableTable,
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

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_8ec6::ctor(this as *mut RequiredOptimizationReducer_8ec6);
        VariableReducer_9f3b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_18f2::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_78fd {
    pub base: RequiredOptimizationReducer_4dbf,
    pub table_: VariableReducer_78fd_VariableTable,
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

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_4dbf::ctor(this as *mut RequiredOptimizationReducer_4dbf);
        VariableReducer_78fd_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_a18e::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_17bd {
    pub base: RequiredOptimizationReducer_c4f0,
    pub table_: VariableReducer_17bd_VariableTable,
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

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_c4f0::ctor(this as *mut RequiredOptimizationReducer_c4f0);
        VariableReducer_17bd_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c558 {
    pub base: RequiredOptimizationReducer_8263,
    pub table_: VariableReducer_c558_VariableTable,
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

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_8263::ctor(this as *mut RequiredOptimizationReducer_8263);
        VariableReducer_c558_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1f75 {
    pub base: RequiredOptimizationReducer_521b,
    pub table_: VariableReducer_1f75_VariableTable,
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

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_521b::ctor(this as *mut RequiredOptimizationReducer_521b);
        VariableReducer_1f75_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
        );
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_3786 {
    pub base: RequiredOptimizationReducer_20b7,
    pub table_: VariableReducer_3786_VariableTable,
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

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_20b7::ctor(this as *mut RequiredOptimizationReducer_20b7);
        VariableReducer_3786_VariableTable::ctor(&raw mut (*this).table_, Assembler_3cdf::phase_zone(Self::Asm(this)));
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_3cdf::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_3cdf::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(Assembler_3cdf::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_3cdf::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2ee4 {
    pub base: RequiredOptimizationReducer_75e0,
    pub table_: VariableReducer_2ee4_VariableTable,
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

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_75e0::ctor(this as *mut RequiredOptimizationReducer_75e0);
        VariableReducer_2ee4_VariableTable::ctor(&raw mut (*this).table_, Assembler_9a5c::phase_zone(Self::Asm(this)));
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_9a5c::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_9a5c::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(Assembler_9a5c::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_9a5c::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdf2 {
    pub base: RequiredOptimizationReducer_b0e0,
    pub table_: VariableReducer_fdf2_VariableTable,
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

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_b0e0::ctor(this as *mut RequiredOptimizationReducer_b0e0);
        VariableReducer_fdf2_VariableTable::ctor(&raw mut (*this).table_, Assembler_ee4f::phase_zone(Self::Asm(this)));
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_ee4f::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_ee4f::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_ee4f::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_5b8f {
    pub base: RequiredOptimizationReducer_05cc,
    pub table_: VariableReducer_5b8f_VariableTable,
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

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_05cc::ctor(this as *mut RequiredOptimizationReducer_05cc);
        VariableReducer_5b8f_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0ec2 {
    pub base: RequiredOptimizationReducer_2904,
    pub table_: VariableReducer_0ec2_VariableTable,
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

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_2904::ctor(this as *mut RequiredOptimizationReducer_2904);
        VariableReducer_0ec2_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_ba3d::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_60fb {
    pub base: RequiredOptimizationReducer_47bf,
    pub table_: VariableReducer_60fb_VariableTable,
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

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_47bf::ctor(this as *mut RequiredOptimizationReducer_47bf);
        VariableReducer_60fb_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_0103::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2da5 {
    pub base: RequiredOptimizationReducer_a313,
    pub table_: VariableReducer_2da5_VariableTable,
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

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_a313::ctor(this as *mut RequiredOptimizationReducer_a313);
        VariableReducer_2da5_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_23d7::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6376 {
    pub base: RequiredOptimizationReducer_2f1f,
    pub table_: VariableReducer_6376_VariableTable,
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

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_2f1f::ctor(this as *mut RequiredOptimizationReducer_2f1f);
        VariableReducer_6376_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_e513::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_96cb {
    pub base: RequiredOptimizationReducer_c957,
    pub table_: VariableReducer_96cb_VariableTable,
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

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_c957::ctor(this as *mut RequiredOptimizationReducer_c957);
        VariableReducer_96cb_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_8128::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7d8e {
    pub base: RequiredOptimizationReducer_2e19,
    pub table_: VariableReducer_7d8e_VariableTable,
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

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_2e19::ctor(this as *mut RequiredOptimizationReducer_2e19);
        VariableReducer_7d8e_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_9720::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_072c {
    pub base: RequiredOptimizationReducer_6af5,
    pub table_: VariableReducer_072c_VariableTable,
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

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_6af5::ctor(this as *mut RequiredOptimizationReducer_6af5);
        VariableReducer_072c_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8b38 {
    pub base: RequiredOptimizationReducer_3f7f,
    pub table_: VariableReducer_8b38_VariableTable,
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

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_3f7f::ctor(this as *mut RequiredOptimizationReducer_3f7f);
        VariableReducer_8b38_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdbf {
    pub base: RequiredOptimizationReducer_7d70,
    pub table_: VariableReducer_fdbf_VariableTable,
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

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_7d70::ctor(this as *mut RequiredOptimizationReducer_7d70);
        VariableReducer_fdbf_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e806 {
    pub base: RequiredOptimizationReducer_bb3f,
    pub table_: VariableReducer_e806_VariableTable,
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

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_bb3f::ctor(this as *mut RequiredOptimizationReducer_bb3f);
        VariableReducer_e806_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_7bc5::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_506b {
    pub base: RequiredOptimizationReducer_25a4,
    pub table_: VariableReducer_506b_VariableTable,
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

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_25a4::ctor(this as *mut RequiredOptimizationReducer_25a4);
        VariableReducer_506b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_1865::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_f019 {
    pub base: RequiredOptimizationReducer_60bf,
    pub table_: VariableReducer_f019_VariableTable,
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

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_60bf::ctor(this as *mut RequiredOptimizationReducer_60bf);
        VariableReducer_f019_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_44b5 {
    pub base: RequiredOptimizationReducer_7b4c,
    pub table_: VariableReducer_44b5_VariableTable,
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

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_7b4c::ctor(this as *mut RequiredOptimizationReducer_7b4c);
        VariableReducer_44b5_VariableTable::ctor(&raw mut (*this).table_, Assembler_728f::phase_zone(Self::Asm(this)));
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_728f::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_728f::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(Assembler_728f::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_728f::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_32cb {
    pub base: RequiredOptimizationReducer_5f6a,
    pub table_: VariableReducer_32cb_VariableTable,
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

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_5f6a::ctor(this as *mut RequiredOptimizationReducer_5f6a);
        VariableReducer_32cb_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_572b {
    pub base: RequiredOptimizationReducer_dec9,
    pub table_: VariableReducer_572b_VariableTable,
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

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_dec9::ctor(this as *mut RequiredOptimizationReducer_dec9);
        VariableReducer_572b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_c1bf::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_554e {
    pub base: RequiredOptimizationReducer_56e4,
    pub table_: VariableReducer_554e_VariableTable,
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

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_56e4::ctor(this as *mut RequiredOptimizationReducer_56e4);
        VariableReducer_554e_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e5dd {
    pub base: RequiredOptimizationReducer_6288,
    pub table_: VariableReducer_e5dd_VariableTable,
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

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_6288::ctor(this as *mut RequiredOptimizationReducer_6288);
        VariableReducer_e5dd_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_a13d::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_71aa {
    pub base: RequiredOptimizationReducer_cdde,
    pub table_: VariableReducer_71aa_VariableTable,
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

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_cdde::ctor(this as *mut RequiredOptimizationReducer_cdde);
        VariableReducer_71aa_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_c47c::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7ccb {
    pub base: RequiredOptimizationReducer_59c2,
    pub table_: VariableReducer_7ccb_VariableTable,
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

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_59c2::ctor(this as *mut RequiredOptimizationReducer_59c2);
        VariableReducer_7ccb_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c1ac {
    pub base: RequiredOptimizationReducer_4351,
    pub table_: VariableReducer_c1ac_VariableTable,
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

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_4351::ctor(this as *mut RequiredOptimizationReducer_4351);
        VariableReducer_c1ac_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_WasmRevecReducer::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)),
        );
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b19b {
    pub base: RequiredOptimizationReducer_d136,
    pub table_: VariableReducer_b19b_VariableTable,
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

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_d136::ctor(this as *mut RequiredOptimizationReducer_d136);
        VariableReducer_b19b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_WasmShuffleReducer::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)),
        );
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9f3b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_78fd_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_17bd_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c558_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1f75_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_3786_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2ee4_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdf2_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_5b8f_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0ec2_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_60fb_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2da5_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6376_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_96cb_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7d8e_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_072c_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8b38_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdbf_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e806_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_506b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_f019_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_44b5_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_32cb_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_572b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_554e_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e5dd_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_71aa_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7ccb_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c1ac_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b19b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

impl VariableReducer_9f3b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_78fd_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_17bd_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_c558_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_1f75_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_3786_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_2ee4_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_fdf2_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_5b8f_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_0ec2_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_60fb_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_2da5_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_6376_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_96cb_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_7d8e_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_072c_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_8b38_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_fdbf_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_e806_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_506b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_f019_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_44b5_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_32cb_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_572b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_554e_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_e5dd_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_71aa_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_7ccb_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_c1ac_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_b19b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9f3b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_2643,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_ba28,
}

impl VariableReducer_9f3b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_2643::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_2643,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_78fd_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_4a28,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_d884,
}

impl VariableReducer_78fd_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_4a28::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_4a28,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_17bd_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_ad6a,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_2c93,
}

impl VariableReducer_17bd_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_ad6a::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ad6a,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c558_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_db39,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_8b2a,
}

impl VariableReducer_c558_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_db39::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_db39,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1f75_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_cca1,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_617a,
}

impl VariableReducer_1f75_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_cca1::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_cca1,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_3786_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_ec9e,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_f438,
}

impl VariableReducer_3786_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_ec9e::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ec9e,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2ee4_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_0ed4,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_ed6b,
}

impl VariableReducer_2ee4_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_0ed4::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_0ed4,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdf2_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_801d,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_a480,
}

impl VariableReducer_fdf2_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_801d::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_801d,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_5b8f_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_8d08,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_15b0,
}

impl VariableReducer_5b8f_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_8d08::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_8d08,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0ec2_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_a88b,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_dd35,
}

impl VariableReducer_0ec2_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_a88b::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a88b,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_60fb_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_2a62,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_268f,
}

impl VariableReducer_60fb_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_2a62::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_2a62,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2da5_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_76bf,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_140f,
}

impl VariableReducer_2da5_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_76bf::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_76bf,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6376_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_da33,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_fe6f,
}

impl VariableReducer_6376_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_da33::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_da33,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_96cb_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_688f,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_703c,
}

impl VariableReducer_96cb_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_688f::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_688f,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7d8e_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_0662,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_3373,
}

impl VariableReducer_7d8e_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_0662::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_0662,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_072c_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_35ce,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_7752,
}

impl VariableReducer_072c_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_35ce::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_35ce,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8b38_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_bacf,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_53ed,
}

impl VariableReducer_8b38_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_bacf::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bacf,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdbf_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_4206,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_b641,
}

impl VariableReducer_fdbf_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_4206::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_4206,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e806_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_937e,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_ac33,
}

impl VariableReducer_e806_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_937e::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_937e,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_506b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_ca29,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_73b2,
}

impl VariableReducer_506b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_ca29::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ca29,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_f019_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_9f26,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_9603,
}

impl VariableReducer_f019_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_9f26::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_9f26,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_44b5_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_b62e,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_79ce,
}

impl VariableReducer_44b5_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_b62e::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_b62e,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_32cb_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_bf93,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_31b0,
}

impl VariableReducer_32cb_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_bf93::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bf93,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_572b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_d2b5,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_f86f,
}

impl VariableReducer_572b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_d2b5::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_d2b5,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_554e_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_a790,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_9da9,
}

impl VariableReducer_554e_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_a790::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a790,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e5dd_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_f16b,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_6bcf,
}

impl VariableReducer_e5dd_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_f16b::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_f16b,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_71aa_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_23fe,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_808e,
}

impl VariableReducer_71aa_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_23fe::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_23fe,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7ccb_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_88c8,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_7b82,
}

impl VariableReducer_7ccb_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_88c8::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_88c8,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c1ac_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_7b85,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_5660,
}

impl VariableReducer_c1ac_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_7b85::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_7b85,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b19b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_c906,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_82f2,
}

impl VariableReducer_b19b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_c906::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_c906,
        );
    }
}

impl VariableReducer_9f3b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_2643::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_2643,
            zone,
        );
        ZoneIntrusiveSet_Variable_ba28::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_9f3b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_78fd_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_4a28::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_4a28,
            zone,
        );
        ZoneIntrusiveSet_Variable_d884::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_78fd_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_17bd_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_ad6a::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ad6a,
            zone,
        );
        ZoneIntrusiveSet_Variable_2c93::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_17bd_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_c558_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_db39::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_db39,
            zone,
        );
        ZoneIntrusiveSet_Variable_8b2a::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_c558_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_1f75_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_cca1::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_cca1,
            zone,
        );
        ZoneIntrusiveSet_Variable_617a::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_1f75_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_3786_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_ec9e::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ec9e,
            zone,
        );
        ZoneIntrusiveSet_Variable_f438::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_3786_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_2ee4_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_0ed4::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_0ed4,
            zone,
        );
        ZoneIntrusiveSet_Variable_ed6b::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_2ee4_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_fdf2_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_801d::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_801d,
            zone,
        );
        ZoneIntrusiveSet_Variable_a480::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_fdf2_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_5b8f_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_8d08::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_8d08,
            zone,
        );
        ZoneIntrusiveSet_Variable_15b0::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_5b8f_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_0ec2_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_a88b::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a88b,
            zone,
        );
        ZoneIntrusiveSet_Variable_dd35::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_0ec2_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_60fb_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_2a62::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_2a62,
            zone,
        );
        ZoneIntrusiveSet_Variable_268f::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_60fb_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_2da5_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_76bf::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_76bf,
            zone,
        );
        ZoneIntrusiveSet_Variable_140f::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_2da5_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_6376_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_da33::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_da33,
            zone,
        );
        ZoneIntrusiveSet_Variable_fe6f::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_6376_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_96cb_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_688f::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_688f,
            zone,
        );
        ZoneIntrusiveSet_Variable_703c::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_96cb_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_7d8e_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_0662::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_0662,
            zone,
        );
        ZoneIntrusiveSet_Variable_3373::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_7d8e_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_072c_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_35ce::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_35ce,
            zone,
        );
        ZoneIntrusiveSet_Variable_7752::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_072c_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_8b38_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_bacf::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bacf,
            zone,
        );
        ZoneIntrusiveSet_Variable_53ed::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_8b38_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_fdbf_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_4206::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_4206,
            zone,
        );
        ZoneIntrusiveSet_Variable_b641::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_fdbf_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_e806_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_937e::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_937e,
            zone,
        );
        ZoneIntrusiveSet_Variable_ac33::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_e806_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_506b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_ca29::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ca29,
            zone,
        );
        ZoneIntrusiveSet_Variable_73b2::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_506b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_f019_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_9f26::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_9f26,
            zone,
        );
        ZoneIntrusiveSet_Variable_9603::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_f019_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_44b5_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_b62e::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_b62e,
            zone,
        );
        ZoneIntrusiveSet_Variable_79ce::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_44b5_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_32cb_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_bf93::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bf93,
            zone,
        );
        ZoneIntrusiveSet_Variable_31b0::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_32cb_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_572b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_d2b5::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_d2b5,
            zone,
        );
        ZoneIntrusiveSet_Variable_f86f::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_572b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_554e_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_a790::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a790,
            zone,
        );
        ZoneIntrusiveSet_Variable_9da9::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_554e_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_e5dd_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_f16b::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_f16b,
            zone,
        );
        ZoneIntrusiveSet_Variable_6bcf::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_e5dd_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_71aa_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_23fe::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_23fe,
            zone,
        );
        ZoneIntrusiveSet_Variable_808e::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_71aa_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_7ccb_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_88c8::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_88c8,
            zone,
        );
        ZoneIntrusiveSet_Variable_7b82::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_7ccb_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_c1ac_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_7b85::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_7b85,
            zone,
        );
        ZoneIntrusiveSet_Variable_5660::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_c1ac_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_b19b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_c906::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_c906,
            zone,
        );
        ZoneIntrusiveSet_Variable_82f2::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_b19b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_9f3b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_2ea6::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_2ea6::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_78fd_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_fedb::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_fedb::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_17bd_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_cef3::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_cef3::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_c558_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_097e::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_097e::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_1f75_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_fdac::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_fdac::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_3786_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_5ef7::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_5ef7::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_2ee4_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_e895::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_e895::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_fdf2_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_a0e3::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_a0e3::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_5b8f_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_c5c7::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_c5c7::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_0ec2_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_ccff::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_ccff::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_60fb_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_ed50::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_ed50::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_2da5_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_dd68::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_dd68::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_6376_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_e310::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_e310::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_96cb_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_8604::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_8604::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_7d8e_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_3ad2::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_3ad2::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_072c_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_51f2::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_51f2::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_8b38_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_1c44::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_1c44::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_fdbf_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_cf3e::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_cf3e::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_e806_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_24a7::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_24a7::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_506b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_67ec::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_67ec::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_f019_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_9e3d::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_9e3d::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_44b5_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_a7bd::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_a7bd::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_32cb_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_5dc6::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_5dc6::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_572b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_89e3::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_89e3::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_554e_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_c7a3::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_c7a3::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_e5dd_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_84cd::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_84cd::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_71aa_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_1ba9::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_1ba9::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_7ccb_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_5d99::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_5d99::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_c1ac_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_2e2e::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_2e2e::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_b19b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_e876::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_e876::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_18f2 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_18f2
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a18e {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a18e
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ReschedulingReducer_GraphVisitor {
        (this as *mut u8).sub(32) as *mut Assembler_ReschedulingReducer_GraphVisitor
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_3cdf { (this as *mut u8).sub(32) as *mut Assembler_3cdf }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_9a5c { (this as *mut u8).sub(32) as *mut Assembler_9a5c }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f { (this as *mut u8).sub(32) as *mut Assembler_ee4f }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_83cf
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_ba3d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_ba3d
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_23d7 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_23d7
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_e513 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_e513
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_8128 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_8128
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9720 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9720
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0a00 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0a00
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_5b86 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_5b86
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9ab6 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9ab6
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_7bc5 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_7bc5
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1865 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1865
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c1bf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c1bf
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_242c
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a13d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a13d
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c47c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c47c
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmRevecReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_WasmRevecReducer
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmShuffleReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_WasmShuffleReducer
    }
}

impl VariableReducer_9f3b {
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
        VariableReducer_9f3b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_8ec6::dtor(this as *mut RequiredOptimizationReducer_8ec6);
    }
}

impl VariableReducer_78fd {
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
        VariableReducer_78fd_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_4dbf::dtor(this as *mut RequiredOptimizationReducer_4dbf);
    }
}

impl VariableReducer_17bd {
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
        VariableReducer_17bd_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_c4f0::dtor(this as *mut RequiredOptimizationReducer_c4f0);
    }
}

impl VariableReducer_c558 {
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
        VariableReducer_c558_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_8263::dtor(this as *mut RequiredOptimizationReducer_8263);
    }
}

impl VariableReducer_1f75 {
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
        VariableReducer_1f75_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_521b::dtor(this as *mut RequiredOptimizationReducer_521b);
    }
}

impl VariableReducer_3786 {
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
        VariableReducer_3786_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_20b7::dtor(this as *mut RequiredOptimizationReducer_20b7);
    }
}

impl VariableReducer_2ee4 {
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
        VariableReducer_2ee4_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_75e0::dtor(this as *mut RequiredOptimizationReducer_75e0);
    }
}

impl VariableReducer_fdf2 {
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
        VariableReducer_fdf2_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_b0e0::dtor(this as *mut RequiredOptimizationReducer_b0e0);
    }
}

impl VariableReducer_5b8f {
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
        VariableReducer_5b8f_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_05cc::dtor(this as *mut RequiredOptimizationReducer_05cc);
    }
}

impl VariableReducer_0ec2 {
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
        VariableReducer_0ec2_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_2904::dtor(this as *mut RequiredOptimizationReducer_2904);
    }
}

impl VariableReducer_60fb {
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
        VariableReducer_60fb_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_47bf::dtor(this as *mut RequiredOptimizationReducer_47bf);
    }
}

impl VariableReducer_2da5 {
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
        VariableReducer_2da5_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_a313::dtor(this as *mut RequiredOptimizationReducer_a313);
    }
}

impl VariableReducer_6376 {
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
        VariableReducer_6376_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_2f1f::dtor(this as *mut RequiredOptimizationReducer_2f1f);
    }
}

impl VariableReducer_96cb {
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
        VariableReducer_96cb_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_c957::dtor(this as *mut RequiredOptimizationReducer_c957);
    }
}

impl VariableReducer_7d8e {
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
        VariableReducer_7d8e_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_2e19::dtor(this as *mut RequiredOptimizationReducer_2e19);
    }
}

impl VariableReducer_072c {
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
        VariableReducer_072c_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_6af5::dtor(this as *mut RequiredOptimizationReducer_6af5);
    }
}

impl VariableReducer_8b38 {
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
        VariableReducer_8b38_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_3f7f::dtor(this as *mut RequiredOptimizationReducer_3f7f);
    }
}

impl VariableReducer_fdbf {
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
        VariableReducer_fdbf_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_7d70::dtor(this as *mut RequiredOptimizationReducer_7d70);
    }
}

impl VariableReducer_e806 {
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
        VariableReducer_e806_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_bb3f::dtor(this as *mut RequiredOptimizationReducer_bb3f);
    }
}

impl VariableReducer_506b {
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
        VariableReducer_506b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_25a4::dtor(this as *mut RequiredOptimizationReducer_25a4);
    }
}

impl VariableReducer_f019 {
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
        VariableReducer_f019_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_60bf::dtor(this as *mut RequiredOptimizationReducer_60bf);
    }
}

impl VariableReducer_44b5 {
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
        VariableReducer_44b5_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_7b4c::dtor(this as *mut RequiredOptimizationReducer_7b4c);
    }
}

impl VariableReducer_32cb {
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
        VariableReducer_32cb_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_5f6a::dtor(this as *mut RequiredOptimizationReducer_5f6a);
    }
}

impl VariableReducer_572b {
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
        VariableReducer_572b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_dec9::dtor(this as *mut RequiredOptimizationReducer_dec9);
    }
}

impl VariableReducer_554e {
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
        VariableReducer_554e_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_56e4::dtor(this as *mut RequiredOptimizationReducer_56e4);
    }
}

impl VariableReducer_e5dd {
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
        VariableReducer_e5dd_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_6288::dtor(this as *mut RequiredOptimizationReducer_6288);
    }
}

impl VariableReducer_71aa {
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
        VariableReducer_71aa_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_cdde::dtor(this as *mut RequiredOptimizationReducer_cdde);
    }
}

impl VariableReducer_7ccb {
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
        VariableReducer_7ccb_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_59c2::dtor(this as *mut RequiredOptimizationReducer_59c2);
    }
}

impl VariableReducer_c1ac {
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
        VariableReducer_c1ac_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_4351::dtor(this as *mut RequiredOptimizationReducer_4351);
    }
}

impl VariableReducer_b19b {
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
        VariableReducer_b19b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_d136::dtor(this as *mut RequiredOptimizationReducer_d136);
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_40e2::Bind(this as *mut ValueNumberingReducer_40e2, new_block);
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
        let merge_variables = VariableReducer_9f3b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_2643::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_2ea6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_2ea6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_2ea6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_2ea6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_2ea6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_2ea6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_2ea6_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_2be5::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_2ea6_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        BlockInstrumentationReducer_813f::Bind(this as *mut BlockInstrumentationReducer_813f, new_block);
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
        let merge_variables = VariableReducer_78fd_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_4a28::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_fedb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_fedb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_fedb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_fedb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fedb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fedb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fedb_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_b02a::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fedb_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_584f::Bind(this as *mut ValueNumberingReducer_584f, new_block);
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
        let merge_variables = VariableReducer_17bd_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ad6a::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_cef3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_cef3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_cef3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_cef3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_cef3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_cef3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_cef3_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_13d8::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_cef3_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_c558 {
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
        let merge_variables = VariableReducer_c558_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_db39::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_097e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_097e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_097e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_097e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_097e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_097e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_097e_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_1ddc::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_097e_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_1f75 {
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
        let merge_variables = VariableReducer_1f75_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_cca1::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_fdac::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_fdac::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_fdac_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector_pair_Variable_OpIndex::new(
                    Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
                );
                let mut begin_2 =
                    IntrusiveSet_Variable_fdac::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_fdac::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_fdac_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_fdac_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_17cd::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_fdac_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_3786 {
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
        let merge_variables = VariableReducer_3786_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ec9e::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_5ef7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5ef7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5ef7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_3cdf::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_5ef7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5ef7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5ef7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5ef7_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_5af8::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5ef7_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_2ee4 {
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
        let merge_variables = VariableReducer_2ee4_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_0ed4::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_e895::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e895::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e895_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_9a5c::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_e895::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e895::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e895_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e895_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_14cc::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e895_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_ed69::Bind(this as *mut ValueNumberingReducer_ed69, new_block);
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
        let merge_variables = VariableReducer_fdf2_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_801d::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_a0e3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_a0e3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_a0e3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_a0e3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_a0e3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_a0e3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_a0e3_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_9451::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
                            .base_ExplicitTruncationReducer_14fc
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
                    IntrusiveSet_Variable_a0e3_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_490a::Bind(this as *mut ValueNumberingReducer_490a, new_block);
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
        let merge_variables = VariableReducer_5b8f_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_8d08::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_c5c7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c5c7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c5c7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_c5c7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c5c7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c5c7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c5c7_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_bed2::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_32bb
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c5c7_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_22df::Bind(this as *mut ValueNumberingReducer_22df, new_block);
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
        let merge_variables = VariableReducer_0ec2_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a88b::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_ccff::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ccff::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ccff_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_ccff::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ccff::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ccff_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ccff_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_907b::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ccff_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer_809d::Bind(this as *mut BranchEliminationReducer_809d, new_block);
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
        let merge_variables = VariableReducer_60fb_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_2a62::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_ed50::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ed50::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ed50_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_ed50::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ed50::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ed50_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ed50_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_2bb6::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ed50_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5969::Bind(this as *mut ValueNumberingReducer_5969, new_block);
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
        let merge_variables = VariableReducer_2da5_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_76bf::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_dd68::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_dd68::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_dd68_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_dd68::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_dd68::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_dd68_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_dd68_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_a4ef::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_dd68_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_6376 {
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
        let merge_variables = VariableReducer_6376_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_da33::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_e310::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e310::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e310_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_e310::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e310::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e310_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e310_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_ed2c::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e310_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_d082::Bind(this as *mut ValueNumberingReducer_d082, new_block);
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
        let merge_variables = VariableReducer_96cb_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_688f::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_8604::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_8604::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_8604_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_8604::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_8604::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_8604_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_8604_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_ac77::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_8604_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_6aca::Bind(this as *mut ValueNumberingReducer_6aca, new_block);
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
        let merge_variables = VariableReducer_7d8e_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_0662::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_3ad2::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_3ad2::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_3ad2_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_3ad2::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_3ad2::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_3ad2_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_3ad2_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_f377::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_3ad2_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer_ac2e::Bind(this as *mut LoopStackCheckElisionReducer_ac2e, new_block);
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
        let merge_variables = VariableReducer_072c_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_35ce::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_51f2::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_51f2::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_51f2_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_51f2::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_51f2::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_51f2_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_51f2_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_c410::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_51f2_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        LoopStackCheckElisionReducer_4b9a::Bind(this as *mut LoopStackCheckElisionReducer_4b9a, new_block);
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
        let merge_variables = VariableReducer_8b38_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bacf::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_1c44::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_1c44::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_1c44_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_1c44::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_1c44::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_1c44_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_1c44_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_a414::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_1c44_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer_365f::Bind(this as *mut BranchEliminationReducer_365f, new_block);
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
        let merge_variables = VariableReducer_fdbf_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_4206::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_cf3e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_cf3e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_cf3e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_cf3e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_cf3e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_cf3e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_cf3e_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_93cf::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_cf3e_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5545::Bind(this as *mut ValueNumberingReducer_5545, new_block);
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
        let merge_variables = VariableReducer_e806_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_937e::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_24a7::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_24a7::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_24a7_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_24a7::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_24a7::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_24a7_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_24a7_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_1d24::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_24a7_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_8925::Bind(this as *mut ValueNumberingReducer_8925, new_block);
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
        let merge_variables = VariableReducer_506b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ca29::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_67ec::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_67ec::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_67ec_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_67ec::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_67ec::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_67ec_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_67ec_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_25c3::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_67ec_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_5f26::Bind(this as *mut ValueNumberingReducer_5f26, new_block);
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
        let merge_variables = VariableReducer_f019_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_9f26::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_9e3d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_9e3d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_9e3d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_9e3d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_9e3d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_9e3d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_9e3d_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_7df2::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_9e3d_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_ee82::Bind(this as *mut ValueNumberingReducer_ee82, new_block);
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
        let merge_variables = VariableReducer_44b5_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_b62e::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_a7bd::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_a7bd::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_a7bd_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_728f::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_a7bd::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_a7bd::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_a7bd_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_a7bd_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_62f8::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_a7bd_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_0cb1::Bind(this as *mut ValueNumberingReducer_0cb1, new_block);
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
        let merge_variables = VariableReducer_32cb_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bf93::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_5dc6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5dc6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5dc6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_5dc6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5dc6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5dc6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5dc6_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_3260::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5dc6_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        TypeInferenceReducer_5838::Bind(this as *mut TypeInferenceReducer_5838, new_block);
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
        let merge_variables = VariableReducer_572b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_d2b5::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_89e3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_89e3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_89e3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_89e3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_89e3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_89e3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_89e3_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_357f::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_89e3_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_0d5c::Bind(this as *mut ValueNumberingReducer_0d5c, new_block);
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
        let merge_variables = VariableReducer_554e_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a790::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_c7a3::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c7a3::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c7a3_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_c7a3::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c7a3::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c7a3_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c7a3_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_531a::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c7a3_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        WasmGCTypedOptimizationReducer_50fe::Bind(this as *mut WasmGCTypedOptimizationReducer_50fe, new_block);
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
        let merge_variables = VariableReducer_e5dd_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_f16b::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_84cd::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_84cd::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_84cd_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_84cd::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_84cd::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_84cd_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_84cd_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_09ac::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_84cd_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_71aa {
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
        let merge_variables = VariableReducer_71aa_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_23fe::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_1ba9::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_1ba9::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_1ba9_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_1ba9::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_1ba9::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_1ba9_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_1ba9_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_8e3a::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_1ba9_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        VariableReducer_32cb::Bind(this as *mut VariableReducer_32cb, new_block);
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
        let merge_variables = VariableReducer_7ccb_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_88c8::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_5d99::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5d99::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5d99_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_5d99::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5d99::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5d99_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5d99_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_3260::PendingLoopPhi(
                        &raw mut (*Self::Asm(this))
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
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5d99_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_c1ac {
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
        let merge_variables = VariableReducer_c1ac_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_7b85::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_2e2e::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_2e2e::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_2e2e_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector_pair_Variable_OpIndex::new(
                    Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)),
                );
                let mut begin_2 =
                    IntrusiveSet_Variable_2e2e::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_2e2e::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_2e2e_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_2e2e_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_a9ac::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_2e2e_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_b19b {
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
        let merge_variables = VariableReducer_b19b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_c906::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_e876::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_e876::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_e876_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector_pair_Variable_OpIndex::new(
                    Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)),
                );
                let mut begin_2 =
                    IntrusiveSet_Variable_e876::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_e876::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_e876_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_e876_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_e891::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_e876_iterator::op_inc(&raw mut begin_2);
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
pub struct VariableReducer_c558_Bind_Lambda {
    pub this_: *mut VariableReducer_c558,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2ee4_Bind_Lambda {
    pub this_: *mut VariableReducer_2ee4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_32cb_Bind_Lambda {
    pub this_: *mut VariableReducer_32cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b19b_Bind_Lambda {
    pub this_: *mut VariableReducer_b19b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_78fd_Bind_Lambda {
    pub this_: *mut VariableReducer_78fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1f75_Bind_Lambda {
    pub this_: *mut VariableReducer_1f75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_554e_Bind_Lambda {
    pub this_: *mut VariableReducer_554e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_5b8f_Bind_Lambda {
    pub this_: *mut VariableReducer_5b8f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdf2_Bind_Lambda {
    pub this_: *mut VariableReducer_fdf2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8b38_Bind_Lambda {
    pub this_: *mut VariableReducer_8b38,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_44b5_Bind_Lambda {
    pub this_: *mut VariableReducer_44b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2da5_Bind_Lambda {
    pub this_: *mut VariableReducer_2da5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_072c_Bind_Lambda {
    pub this_: *mut VariableReducer_072c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e5dd_Bind_Lambda {
    pub this_: *mut VariableReducer_e5dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_71aa_Bind_Lambda {
    pub this_: *mut VariableReducer_71aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fdbf_Bind_Lambda {
    pub this_: *mut VariableReducer_fdbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_572b_Bind_Lambda {
    pub this_: *mut VariableReducer_572b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0ec2_Bind_Lambda {
    pub this_: *mut VariableReducer_0ec2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_60fb_Bind_Lambda {
    pub this_: *mut VariableReducer_60fb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7d8e_Bind_Lambda {
    pub this_: *mut VariableReducer_7d8e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_506b_Bind_Lambda {
    pub this_: *mut VariableReducer_506b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_f019_Bind_Lambda {
    pub this_: *mut VariableReducer_f019,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_96cb_Bind_Lambda {
    pub this_: *mut VariableReducer_96cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c1ac_Bind_Lambda {
    pub this_: *mut VariableReducer_c1ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_3786_Bind_Lambda {
    pub this_: *mut VariableReducer_3786,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9f3b_Bind_Lambda {
    pub this_: *mut VariableReducer_9f3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_7ccb_Bind_Lambda {
    pub this_: *mut VariableReducer_7ccb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_e806_Bind_Lambda {
    pub this_: *mut VariableReducer_e806,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6376_Bind_Lambda {
    pub this_: *mut VariableReducer_6376,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_17bd_Bind_Lambda {
    pub this_: *mut VariableReducer_17bd,
}

impl VariableReducer_9f3b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_18f2::output_graph(VariableReducer_9f3b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_2be5::LoadRootRegister(
                    &raw mut (*VariableReducer_9f3b::Asm((*this).this_))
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
        VariableReducer_9f3b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_78fd_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_a18e::output_graph(VariableReducer_78fd::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_b02a::LoadRootRegister(
                    &raw mut (*VariableReducer_78fd::Asm((*this).this_))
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
        VariableReducer_78fd::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_17bd_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_81c9::output_graph(VariableReducer_17bd::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_13d8::LoadRootRegister(
                    &raw mut (*VariableReducer_17bd::Asm((*this).this_))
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
        VariableReducer_17bd::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_c558_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor::output_graph(VariableReducer_c558::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_1ddc::LoadRootRegister(
                    &raw mut (*VariableReducer_c558::Asm((*this).this_))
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
        VariableReducer_c558::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_1f75_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_ReschedulingReducer_GraphVisitor::output_graph(VariableReducer_1f75::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_17cd::LoadRootRegister(
                    &raw mut (*VariableReducer_1f75::Asm((*this).this_))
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
        VariableReducer_1f75::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_3786_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_3cdf::output_graph(VariableReducer_3786::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_5af8::LoadRootRegister(
                    &raw mut (*VariableReducer_3786::Asm((*this).this_))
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
        VariableReducer_3786::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2ee4_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_9a5c::output_graph(VariableReducer_2ee4::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_14cc::LoadRootRegister(
                    &raw mut (*VariableReducer_2ee4::Asm((*this).this_))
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
        VariableReducer_2ee4::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_fdf2_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_ee4f::output_graph(VariableReducer_fdf2::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_9451::LoadRootRegister(
                    &raw mut (*VariableReducer_fdf2::Asm((*this).this_))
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
        VariableReducer_fdf2::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_5b8f_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_83cf::output_graph(VariableReducer_5b8f::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_bed2::LoadRootRegister(
                    &raw mut (*VariableReducer_5b8f::Asm((*this).this_))
                        .base_GraphVisitor_32bb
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
        VariableReducer_5b8f::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_0ec2_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_ba3d::output_graph(VariableReducer_0ec2::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_907b::LoadRootRegister(
                    &raw mut (*VariableReducer_0ec2::Asm((*this).this_))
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
        VariableReducer_0ec2::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_60fb_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_0103::output_graph(VariableReducer_60fb::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_2bb6::LoadRootRegister(
                    &raw mut (*VariableReducer_60fb::Asm((*this).this_))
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
        VariableReducer_60fb::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2da5_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_23d7::output_graph(VariableReducer_2da5::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_a4ef::LoadRootRegister(
                    &raw mut (*VariableReducer_2da5::Asm((*this).this_))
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
        VariableReducer_2da5::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_6376_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_e513::output_graph(VariableReducer_6376::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_ed2c::LoadRootRegister(
                    &raw mut (*VariableReducer_6376::Asm((*this).this_))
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
        VariableReducer_6376::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_96cb_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_8128::output_graph(VariableReducer_96cb::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_ac77::LoadRootRegister(
                    &raw mut (*VariableReducer_96cb::Asm((*this).this_))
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
        VariableReducer_96cb::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_7d8e_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_9720::output_graph(VariableReducer_7d8e::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_f377::LoadRootRegister(
                    &raw mut (*VariableReducer_7d8e::Asm((*this).this_))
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
        VariableReducer_7d8e::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_072c_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_0a00::output_graph(VariableReducer_072c::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_c410::LoadRootRegister(
                    &raw mut (*VariableReducer_072c::Asm((*this).this_))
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
        VariableReducer_072c::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_8b38_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_5b86::output_graph(VariableReducer_8b38::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_a414::LoadRootRegister(
                    &raw mut (*VariableReducer_8b38::Asm((*this).this_))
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
        VariableReducer_8b38::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_fdbf_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_9ab6::output_graph(VariableReducer_fdbf::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_93cf::LoadRootRegister(
                    &raw mut (*VariableReducer_fdbf::Asm((*this).this_))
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
        VariableReducer_fdbf::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_e806_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_7bc5::output_graph(VariableReducer_e806::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_1d24::LoadRootRegister(
                    &raw mut (*VariableReducer_e806::Asm((*this).this_))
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
        VariableReducer_e806::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_506b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_1865::output_graph(VariableReducer_506b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_25c3::LoadRootRegister(
                    &raw mut (*VariableReducer_506b::Asm((*this).this_))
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
        VariableReducer_506b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_f019_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_46d9::output_graph(VariableReducer_f019::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_7df2::LoadRootRegister(
                    &raw mut (*VariableReducer_f019::Asm((*this).this_))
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
        VariableReducer_f019::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_44b5_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_728f::output_graph(VariableReducer_44b5::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_62f8::LoadRootRegister(
                    &raw mut (*VariableReducer_44b5::Asm((*this).this_))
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
        VariableReducer_44b5::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_32cb_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_bef9::output_graph(VariableReducer_32cb::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_3260::LoadRootRegister(
                    &raw mut (*VariableReducer_32cb::Asm((*this).this_))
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
        VariableReducer_32cb::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_572b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_c1bf::output_graph(VariableReducer_572b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_357f::LoadRootRegister(
                    &raw mut (*VariableReducer_572b::Asm((*this).this_))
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
        VariableReducer_572b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_554e_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_242c::output_graph(VariableReducer_554e::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_531a::LoadRootRegister(
                    &raw mut (*VariableReducer_554e::Asm((*this).this_))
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
        VariableReducer_554e::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_e5dd_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_a13d::output_graph(VariableReducer_e5dd::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_09ac::LoadRootRegister(
                    &raw mut (*VariableReducer_e5dd::Asm((*this).this_))
                        .base_GraphVisitor_2eb8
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
        VariableReducer_e5dd::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_71aa_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_c47c::output_graph(VariableReducer_71aa::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_8e3a::LoadRootRegister(
                    &raw mut (*VariableReducer_71aa::Asm((*this).this_))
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
        VariableReducer_71aa::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_7ccb_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_bef9::output_graph(VariableReducer_7ccb::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_3260::LoadRootRegister(
                    &raw mut (*VariableReducer_7ccb::Asm((*this).this_))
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
        VariableReducer_7ccb::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_c1ac_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_WasmRevecReducer::output_graph(VariableReducer_c1ac::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_a9ac::LoadRootRegister(
                    &raw mut (*VariableReducer_c1ac::Asm((*this).this_))
                        .base_GraphVisitor_17cd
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
        VariableReducer_c1ac::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_b19b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_WasmShuffleReducer::output_graph(VariableReducer_b19b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_e891::LoadRootRegister(
                    &raw mut (*VariableReducer_b19b::Asm((*this).this_))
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
        VariableReducer_b19b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn RestoreTemporaryVariableSnapshotAfter(this: *mut Self, block: *const Block) {
        ChangeTrackingSnapshotTable_VariableTable_bacf::StartNewSnapshot(
            &raw mut (*this).table_.base,
            *__Cr_optional_Snapshot_1e592::op_deref(
                detail_GrowingSidetable_optional_Snapshot_BlockIndex_c8bda::op_index(
                    &raw mut (*this).block_to_snapshot_mapping_.base,
                    Block::index(block),
                ),
            ),
        );
        (*this).is_temporary_ = true;
    }

    #[inline]
    pub unsafe fn CloseTemporaryVariableSnapshot(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::Seal(&raw mut (*this).table_.base.base);
        (*this).is_temporary_ = false;
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_fa3e::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_fa3e,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_18f2::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_18f2::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_9b64::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_9b64,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_a18e::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_a18e::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_85da::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_85da,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_81c9::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_81c9::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_768b::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_768b,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_4beb::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_4beb,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_ReschedulingReducer_GraphVisitor::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_eccd::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_eccd,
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
                    Operation::Cast_PendingLoopPhiOp_const(Assembler_3cdf::Get(Self::Asm(this), *pending_phi_idx));
                Graph::Replace_PhiOp_9800(
                    Assembler_3cdf::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_1869::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_1869,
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
                    Operation::Cast_PendingLoopPhiOp_const(Assembler_9a5c::Get(Self::Asm(this), *pending_phi_idx));
                Graph::Replace_PhiOp_9800(
                    Assembler_9a5c::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_2e55::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_2e55,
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
                    Operation::Cast_PendingLoopPhiOp_const(Assembler_ee4f::Get(Self::Asm(this), *pending_phi_idx));
                Graph::Replace_PhiOp_9800(
                    Assembler_ee4f::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_da37::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_da37,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_83cf::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_83cf::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_8e5f::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_8e5f,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_ba3d::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_ba3d::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = BranchEliminationReducer_809d::ReduceGoto(
            this as *mut BranchEliminationReducer_809d,
            destination,
            is_backedge,
        );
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_0103::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_2788::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_2788,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_23d7::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_23d7::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_3421::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_3421,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_e513::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_e513::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_fd27::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_fd27,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_8128::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_8128::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_6738::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_6738,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_9720::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_9720::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = BranchEliminationReducer_50a8::ReduceGoto(
            this as *mut BranchEliminationReducer_50a8,
            destination,
            is_backedge,
        );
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_0a00::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_7827::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_7827,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_5b86::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_5b86::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = BranchEliminationReducer_365f::ReduceGoto(
            this as *mut BranchEliminationReducer_365f,
            destination,
            is_backedge,
        );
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_9ab6::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_2e9a::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_2e9a,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_7bc5::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_7bc5::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_4ac9::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_4ac9,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_1865::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_1865::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_15e1::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_15e1,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_46d9::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_cdc9::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_cdc9,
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
                    Operation::Cast_PendingLoopPhiOp_const(Assembler_728f::Get(Self::Asm(this), *pending_phi_idx));
                Graph::Replace_PhiOp_9800(
                    Assembler_728f::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_3d8e::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_3d8e,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_24d3::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_24d3,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_c1bf::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_c1bf::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_a5ea::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_a5ea,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_242c::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_242c::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_5133::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_5133,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_a13d::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_a13d::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_7a08::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_7a08,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_c47c::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_c47c::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = VariableReducer_32cb::ReduceGoto(this as *mut VariableReducer_32cb, destination, is_backedge);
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_WasmRevecReducer_b5ae::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_WasmRevecReducer_b5ae,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_WasmRevecReducer::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_c9da::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_c9da,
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
                let pending_phi: *const PendingLoopPhiOp = Operation::Cast_PendingLoopPhiOp_const(
                    Assembler_GraphVisitor_WasmShuffleReducer::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm(this)),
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
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_18f2::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_a18e::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool =
            (Graph::max_merge_pred_count(Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm(this)))
                as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_ba3d::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_23d7::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_e513::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_8128::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_9720::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_0a00::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_9ab6::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_7bc5::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_1865::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_c1bf::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_242c::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_a13d::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_c47c::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool =
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_WasmRevecReducer::input_graph(Self::Asm(this)))
                as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn CanCreateNVariables(this: *mut Self, n: usize) -> bool {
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
        let can_create: bool =
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_WasmShuffleReducer::input_graph(Self::Asm(this)))
                as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_18f2::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_2643::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_a18e::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_4a28::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_81c9::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ad6a::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_db39::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_ReschedulingReducer_GraphVisitor::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_cca1::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_3cdf::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ec9e::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_9a5c::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_0ed4::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_ee4f::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_801d::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_83cf::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_8d08::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_ba3d::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a88b::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_0103::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_2a62::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_23d7::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_76bf::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_e513::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_da33::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_8128::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_688f::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_9720::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_0662::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_0a00::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_35ce::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_5b86::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_bacf::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_9ab6::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_4206::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_7bc5::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_937e::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_1865::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ca29::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_46d9::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_9f26::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_728f::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_b62e::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_bef9::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_bf93::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_c1bf::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_d2b5::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_242c::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a790::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_a13d::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_f16b::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_c47c::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_23fe::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_bef9::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_88c8::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_WasmRevecReducer::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_7b85::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_WasmShuffleReducer::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_c906::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_2643::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_4a28::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_ad6a::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_db39::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_cca1::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_ec9e::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_0ed4::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_8d08::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_a88b::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_2a62::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_76bf::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_da33::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_688f::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_0662::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_35ce::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_bacf::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_4206::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_937e::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_ca29::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_9f26::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_b62e::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_d2b5::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_a790::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_f16b::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_23fe::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_88c8::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_7b85::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_c906::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_ec9e::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_0ed4::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_801d::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_b62e::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_a790::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_88c8::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_9f3b {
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
}

impl VariableReducer_78fd {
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
}

impl VariableReducer_17bd {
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
}

impl VariableReducer_c558 {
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
}

impl VariableReducer_1f75 {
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
}

impl VariableReducer_3786 {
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
}

impl VariableReducer_2ee4 {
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
}

impl VariableReducer_fdf2 {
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
}

impl VariableReducer_5b8f {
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
}

impl VariableReducer_0ec2 {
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
}

impl VariableReducer_60fb {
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
}

impl VariableReducer_2da5 {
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
}

impl VariableReducer_6376 {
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
}

impl VariableReducer_96cb {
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
}

impl VariableReducer_7d8e {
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
}

impl VariableReducer_072c {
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
}

impl VariableReducer_8b38 {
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
}

impl VariableReducer_fdbf {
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
}

impl VariableReducer_e806 {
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
}

impl VariableReducer_506b {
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
}

impl VariableReducer_f019 {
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
}

impl VariableReducer_44b5 {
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
}

impl VariableReducer_32cb {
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
}

impl VariableReducer_572b {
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
}

impl VariableReducer_554e {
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
}

impl VariableReducer_e5dd {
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
}

impl VariableReducer_71aa {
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
}

impl VariableReducer_7ccb {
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
}

impl VariableReducer_c1ac {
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
}

impl VariableReducer_b19b {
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
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_2be5::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_18f2::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_b02a::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_a18e::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_13d8::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_81c9::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_1ddc::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_17cd::Phi(
                &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_5af8::Phi(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_3cdf::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_14cc::Phi(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_9a5c::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_9451::Phi(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_ee4f::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_bed2::Phi(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_32bb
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_83cf::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_907b::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_ba3d::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_2bb6::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_a4ef::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_23d7::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_ed2c::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_e513::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_ac77::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_8128::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_f377::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_9720::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_c410::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_a414::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_5b86::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_93cf::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_1d24::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_7bc5::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_25c3::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_1865::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_7df2::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_62f8::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_728f::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_3260::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_357f::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_c1bf::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_531a::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_242c::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_09ac::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_a13d::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_8e3a::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_c47c::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_3260::Phi(
                &raw mut (*Self::Asm(this))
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
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_a9ac::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_e891::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm(this)),
            *inputs.op_index(0),
        )) {
            // Frame states need be be merged recursively, because they represent
            // multiple scalar values that will lead to multiple phi nodes.
            Self::MergeFrameState(this, inputs)
        } else {
            OpIndex::Invalid()
        }
    }
}

impl VariableReducer_9f3b {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_18f2::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_18f2::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_2be5::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_78fd {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_a18e::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_a18e::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_b02a::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_17bd {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_81c9::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_13d8::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_c558 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_GraphVisitor::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_GraphVisitor::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_GraphVisitor::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_1ddc::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_8ec1.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_1f75 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_ReschedulingReducer_GraphVisitor::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_17cd::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_3786 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_3cdf::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_3cdf::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_3cdf::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_5af8::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_2ee4 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_9a5c::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_9a5c::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_9a5c::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_14cc::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_fdf2 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_9451::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_5b8f {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_83cf::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_bed2::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_0ec2 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_ba3d::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_907b::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_60fb {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_0103::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_2bb6::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_2da5 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_23d7::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_23d7::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_a4ef::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_6376 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_e513::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_e513::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_ed2c::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_96cb {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_8128::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_8128::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_ac77::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_7d8e {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_9720::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_9720::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_f377::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_072c {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_0a00::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_0a00::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_c410::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_8b38 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_5b86::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_5b86::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_a414::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_fdbf {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_9ab6::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_9ab6::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_93cf::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_e806 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_7bc5::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_7bc5::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_1d24::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_506b {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_1865::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_25c3::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_f019 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_7df2::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_44b5 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_728f::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_728f::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_728f::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_62f8::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_32cb {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_3260::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_572b {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_c1bf::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_c1bf::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_357f::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_554e {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_242c::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_242c::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_531a::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_e5dd {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_a13d::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_09ac::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_71aa {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_c47c::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_8e3a::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_7ccb {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_bef9::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_3260::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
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
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_c1ac {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_WasmRevecReducer::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_WasmRevecReducer::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_a9ac::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_17cd.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_b19b {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(
                    Assembler_GraphVisitor_WasmShuffleReducer::output_graph(Self::Asm(this)),
                    idx,
                )),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge =
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_e891::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}
