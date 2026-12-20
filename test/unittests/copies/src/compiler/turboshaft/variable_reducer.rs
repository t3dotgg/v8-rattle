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
use crate::test_::unittests::copies::src::base::intrusive_set::{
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
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_09a6, AssemblerOpInterface_0be2, AssemblerOpInterface_3ea3, AssemblerOpInterface_450d,
    AssemblerOpInterface_4706, AssemblerOpInterface_52c4, AssemblerOpInterface_5c68, AssemblerOpInterface_9421,
    AssemblerOpInterface_ad9f, AssemblerOpInterface_ae08, AssemblerOpInterface_af8c, AssemblerOpInterface_b274,
    AssemblerOpInterface_d6e9, AssemblerOpInterface_ec4f, AssemblerOpInterface_fab4, Assembler_GraphVisitor_01e4,
    Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84, Assembler_GraphVisitor_79d5,
    Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer, Assembler_GraphVisitor_accf,
    Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0, Assembler_GraphVisitor_f472,
    Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, Assembler_VariableReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer_2711, BranchEliminationReducer_6d30,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer_00a5, RequiredOptimizationReducer_24d0, RequiredOptimizationReducer_2a50,
    RequiredOptimizationReducer_345a, RequiredOptimizationReducer_475a, RequiredOptimizationReducer_6447,
    RequiredOptimizationReducer_7120, RequiredOptimizationReducer_7a1c, RequiredOptimizationReducer_879c,
    RequiredOptimizationReducer_9a15, RequiredOptimizationReducer_c2fc, RequiredOptimizationReducer_ca4b,
    RequiredOptimizationReducer_d636, RequiredOptimizationReducer_e8e6, RequiredOptimizationReducer_fc71,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable_VariableTable_02e0, ChangeTrackingSnapshotTable_VariableTable_140a,
    ChangeTrackingSnapshotTable_VariableTable_1d70, ChangeTrackingSnapshotTable_VariableTable_22e3,
    ChangeTrackingSnapshotTable_VariableTable_5dca, ChangeTrackingSnapshotTable_VariableTable_80a0,
    ChangeTrackingSnapshotTable_VariableTable_8625, ChangeTrackingSnapshotTable_VariableTable_913f,
    ChangeTrackingSnapshotTable_VariableTable_a73b, ChangeTrackingSnapshotTable_VariableTable_b9b5,
    ChangeTrackingSnapshotTable_VariableTable_bcb9, ChangeTrackingSnapshotTable_VariableTable_dede,
    ChangeTrackingSnapshotTable_VariableTable_e49d, ChangeTrackingSnapshotTable_VariableTable_ee6a,
    ChangeTrackingSnapshotTable_VariableTable_f1da,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_0981, UniformReducerAdapter_09ef, UniformReducerAdapter_1313, UniformReducerAdapter_1add,
    UniformReducerAdapter_1d3d, UniformReducerAdapter_81df, UniformReducerAdapter_898c, UniformReducerAdapter_8c77,
    UniformReducerAdapter_96cf, UniformReducerAdapter_97a1, UniformReducerAdapter_c8d0, UniformReducerAdapter_ca78,
    UniformReducerAdapter_ef05,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
use crate::test_::unittests::copies::src::zone::zone_containers::{
    ZoneIntrusiveSet_Variable_13a7, ZoneIntrusiveSet_Variable_1e59, ZoneIntrusiveSet_Variable_3a4a,
    ZoneIntrusiveSet_Variable_47ef, ZoneIntrusiveSet_Variable_4944, ZoneIntrusiveSet_Variable_50a4,
    ZoneIntrusiveSet_Variable_55ac, ZoneIntrusiveSet_Variable_579b, ZoneIntrusiveSet_Variable_594a,
    ZoneIntrusiveSet_Variable_65b9, ZoneIntrusiveSet_Variable_69ab, ZoneIntrusiveSet_Variable_7829,
    ZoneIntrusiveSet_Variable_818f, ZoneIntrusiveSet_Variable_cea4, ZoneIntrusiveSet_Variable_fc5a,
};

// VariableReducer always adds a RequiredOptimizationReducer, because phis
// with constant inputs introduced by `VariableReducer` need to be eliminated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c366 {
    pub base: RequiredOptimizationReducer_7a1c,
    pub table_: VariableReducer_c366_VariableTable,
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

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_7a1c::ctor(this as *mut RequiredOptimizationReducer_7a1c);
        VariableReducer_c366_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2c3b {
    pub base: RequiredOptimizationReducer_475a,
    pub table_: VariableReducer_2c3b_VariableTable,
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

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_475a::ctor(this as *mut RequiredOptimizationReducer_475a);
        VariableReducer_2c3b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fb8b {
    pub base: RequiredOptimizationReducer_345a,
    pub table_: VariableReducer_fb8b_VariableTable,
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

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_345a::ctor(this as *mut RequiredOptimizationReducer_345a);
        VariableReducer_fb8b_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_1320::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0224 {
    pub base: RequiredOptimizationReducer_ca4b,
    pub table_: VariableReducer_0224_VariableTable,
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

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_ca4b::ctor(this as *mut RequiredOptimizationReducer_ca4b);
        VariableReducer_0224_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_7f3a::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c677 {
    pub base: RequiredOptimizationReducer_d636,
    pub table_: VariableReducer_c677_VariableTable,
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

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_d636::ctor(this as *mut RequiredOptimizationReducer_d636);
        VariableReducer_c677_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_VariableReducer::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_VariableReducer::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_VariableReducer::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_VariableReducer::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_VariableReducer::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6216 {
    pub base: RequiredOptimizationReducer_fc71,
    pub table_: VariableReducer_6216_VariableTable,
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

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_fc71::ctor(this as *mut RequiredOptimizationReducer_fc71);
        VariableReducer_6216_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8f4a {
    pub base: RequiredOptimizationReducer_9a15,
    pub table_: VariableReducer_8f4a_VariableTable,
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

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_9a15::ctor(this as *mut RequiredOptimizationReducer_9a15);
        VariableReducer_8f4a_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_f472::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b1f0 {
    pub base: RequiredOptimizationReducer_c2fc,
    pub table_: VariableReducer_b1f0_VariableTable,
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

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_c2fc::ctor(this as *mut RequiredOptimizationReducer_c2fc);
        VariableReducer_b1f0_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_accf::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9aaa {
    pub base: RequiredOptimizationReducer_6447,
    pub table_: VariableReducer_9aaa_VariableTable,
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

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_6447::ctor(this as *mut RequiredOptimizationReducer_6447);
        VariableReducer_9aaa_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_fe30::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2860 {
    pub base: RequiredOptimizationReducer_24d0,
    pub table_: VariableReducer_2860_VariableTable,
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

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_24d0::ctor(this as *mut RequiredOptimizationReducer_24d0);
        VariableReducer_2860_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_LoopPeelingReducer::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ = internal_ZoneVector_Snapshot_9a288::new(
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
        );
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_417c {
    pub base: RequiredOptimizationReducer_2a50,
    pub table_: VariableReducer_417c_VariableTable,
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

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_2a50::ctor(this as *mut RequiredOptimizationReducer_2a50);
        VariableReducer_417c_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_04bb::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_ec7f {
    pub base: RequiredOptimizationReducer_e8e6,
    pub table_: VariableReducer_ec7f_VariableTable,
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

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_e8e6::ctor(this as *mut RequiredOptimizationReducer_e8e6);
        VariableReducer_ec7f_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_01e4::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1a2e {
    pub base: RequiredOptimizationReducer_7120,
    pub table_: VariableReducer_1a2e_VariableTable,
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

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_7120::ctor(this as *mut RequiredOptimizationReducer_7120);
        VariableReducer_1a2e_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_4f84::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1869 {
    pub base: RequiredOptimizationReducer_879c,
    pub table_: VariableReducer_1869_VariableTable,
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

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_879c::ctor(this as *mut RequiredOptimizationReducer_879c);
        VariableReducer_1869_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_79d5::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_52a2 {
    pub base: RequiredOptimizationReducer_00a5,
    pub table_: VariableReducer_52a2_VariableTable,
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

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_00a5::ctor(this as *mut RequiredOptimizationReducer_00a5);
        VariableReducer_52a2_VariableTable::ctor(
            &raw mut (*this).table_,
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)),
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).block_to_snapshot_mapping_ = turboshaft_GrowingBlockSidetable_optional_Snapshot_2da7e::new(
            Graph::block_count(Assembler_GraphVisitor_d259::input_graph(Self::Asm(this))) as usize,
            __Cr_optional_Snapshot_1e592::new_nullopt_t(nullopt),
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)),
        );
        (*this).is_temporary_ = false;
        (*this).variable_count_ = 0;
        (*this).too_many_variables_bailouts_count_ = 0;
        (*this).predecessors_ =
            internal_ZoneVector_Snapshot_9a288::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)));
        ZoneAbslFlatHashMap_BlockIndex_780c::ctor(
            &raw mut (*this).loop_pending_phis_,
            Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c366_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2c3b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fb8b_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0224_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c677_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6216_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8f4a_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b1f0_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9aaa_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2860_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_417c_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_ec7f_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1a2e_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1869_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_52a2_GetActiveLoopVariablesIndex {
    pub _empty: u8,
}

impl VariableReducer_c366_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_2c3b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_fb8b_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_0224_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_c677_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_6216_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_8f4a_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_b1f0_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_9aaa_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_2860_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_417c_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_ec7f_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_1a2e_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_1869_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

impl VariableReducer_52a2_GetActiveLoopVariablesIndex {
    #[inline]
    pub unsafe fn call(self, mut var: Variable) -> *mut IntrusiveSetIndex {
        &raw mut (*Variable::data(&raw mut var)).active_loop_variables_index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c366_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_f1da,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_818f,
}

impl VariableReducer_c366_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_f1da::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_f1da,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2c3b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_140a,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_594a,
}

impl VariableReducer_2c3b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_140a::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_140a,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fb8b_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_22e3,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_1e59,
}

impl VariableReducer_fb8b_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_22e3::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_22e3,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0224_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_bcb9,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_47ef,
}

impl VariableReducer_0224_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_bcb9::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bcb9,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c677_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_913f,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_55ac,
}

impl VariableReducer_c677_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_913f::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_913f,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6216_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_1d70,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_cea4,
}

impl VariableReducer_6216_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_1d70::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_1d70,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8f4a_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_02e0,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_13a7,
}

impl VariableReducer_8f4a_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_02e0::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_02e0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b1f0_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_b9b5,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_50a4,
}

impl VariableReducer_b1f0_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_b9b5::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_b9b5,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9aaa_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_dede,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_65b9,
}

impl VariableReducer_9aaa_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_dede::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_dede,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2860_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_8625,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_69ab,
}

impl VariableReducer_2860_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_8625::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_8625,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_417c_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_5dca,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_3a4a,
}

impl VariableReducer_417c_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_5dca::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_5dca,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_ec7f_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_a73b,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_579b,
}

impl VariableReducer_ec7f_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_a73b::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a73b,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1a2e_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_ee6a,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_fc5a,
}

impl VariableReducer_1a2e_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_ee6a::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ee6a,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1869_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_80a0,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_7829,
}

impl VariableReducer_1869_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_80a0::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_80a0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_52a2_VariableTable {
    pub base: ChangeTrackingSnapshotTable_VariableTable_e49d,
    pub active_loop_variables: ZoneIntrusiveSet_Variable_4944,
}

impl VariableReducer_52a2_VariableTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChangeTrackingSnapshotTable_VariableTable_e49d::dtor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_e49d,
        );
    }
}

impl VariableReducer_c366_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_f1da::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_f1da,
            zone,
        );
        ZoneIntrusiveSet_Variable_818f::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_c366_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_2c3b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_140a::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_140a,
            zone,
        );
        ZoneIntrusiveSet_Variable_594a::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_2c3b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_fb8b_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_22e3::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_22e3,
            zone,
        );
        ZoneIntrusiveSet_Variable_1e59::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_fb8b_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_0224_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_bcb9::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_bcb9,
            zone,
        );
        ZoneIntrusiveSet_Variable_47ef::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_0224_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_c677_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_913f::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_913f,
            zone,
        );
        ZoneIntrusiveSet_Variable_55ac::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_c677_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_6216_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_1d70::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_1d70,
            zone,
        );
        ZoneIntrusiveSet_Variable_cea4::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_6216_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_8f4a_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_02e0::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_02e0,
            zone,
        );
        ZoneIntrusiveSet_Variable_13a7::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_8f4a_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_b1f0_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_b9b5::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_b9b5,
            zone,
        );
        ZoneIntrusiveSet_Variable_50a4::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_b1f0_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_9aaa_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_dede::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_dede,
            zone,
        );
        ZoneIntrusiveSet_Variable_65b9::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_9aaa_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_2860_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_8625::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_8625,
            zone,
        );
        ZoneIntrusiveSet_Variable_69ab::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_2860_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_417c_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_5dca::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_5dca,
            zone,
        );
        ZoneIntrusiveSet_Variable_3a4a::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_417c_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_ec7f_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_a73b::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_a73b,
            zone,
        );
        ZoneIntrusiveSet_Variable_579b::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_ec7f_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_1a2e_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_ee6a::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_ee6a,
            zone,
        );
        ZoneIntrusiveSet_Variable_fc5a::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_1a2e_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_1869_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_80a0::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_80a0,
            zone,
        );
        ZoneIntrusiveSet_Variable_7829::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_1869_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_52a2_VariableTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ChangeTrackingSnapshotTable_VariableTable_e49d::ctor(
            this as *mut ChangeTrackingSnapshotTable_VariableTable_e49d,
            zone,
        );
        ZoneIntrusiveSet_Variable_4944::ctor(
            &raw mut (*this).active_loop_variables,
            zone,
            VariableReducer_52a2_GetActiveLoopVariablesIndex { _empty: 0 },
        );
    }
}

impl VariableReducer_c366_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_999d::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_999d::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_2c3b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_f279::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_f279::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_fb8b_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_229d::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_229d::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_0224_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_94b6::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_94b6::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_c677_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_5e5a::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_5e5a::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_6216_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_989c::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_989c::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_8f4a_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_92ed::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_92ed::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_b1f0_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_3c00::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_3c00::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_9aaa_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_4429::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_4429::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_2860_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_ca20::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_ca20::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_417c_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_bb63::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_bb63::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_ec7f_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_14fb::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_14fb::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_1a2e_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_c882::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_c882::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_1869_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_43bc::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_43bc::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_52a2_VariableTable {
    #[inline]
    pub unsafe fn OnValueChange(this: *mut Self, mut var: Variable, old_value: OpIndex, new_value: OpIndex) {
        if (*Variable::data(&raw mut var)).loop_invariant {
            return;
        }
        if old_value.valid() && !new_value.valid() {
            IntrusiveSet_Variable_53cb::Remove(&raw mut (*this).active_loop_variables.base, var);
        } else if !old_value.valid() && new_value.valid() {
            IntrusiveSet_Variable_53cb::Add(&raw mut (*this).active_loop_variables.base, var);
        }
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d67f {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d67f
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_edd0 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_edd0
    }
}

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1320 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1320
    }
}

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_7f3a {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_7f3a
    }
}

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_VariableReducer {
        (this as *mut u8).sub(32) as *mut Assembler_VariableReducer
    }
}

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f4d1 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f4d1
    }
}

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f472 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f472
    }
}

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_accf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_accf
    }
}

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_fe30 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_fe30
    }
}

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_LoopPeelingReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_LoopPeelingReducer
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_04bb {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_04bb
    }
}

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_01e4 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_01e4
    }
}

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_4f84 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_4f84
    }
}

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_79d5 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_79d5
    }
}

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d259 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d259
    }
}

impl VariableReducer_c366 {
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
        VariableReducer_c366_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_7a1c::dtor(this as *mut RequiredOptimizationReducer_7a1c);
    }
}

impl VariableReducer_2c3b {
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
        VariableReducer_2c3b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_475a::dtor(this as *mut RequiredOptimizationReducer_475a);
    }
}

impl VariableReducer_fb8b {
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
        VariableReducer_fb8b_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_345a::dtor(this as *mut RequiredOptimizationReducer_345a);
    }
}

impl VariableReducer_0224 {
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
        VariableReducer_0224_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_ca4b::dtor(this as *mut RequiredOptimizationReducer_ca4b);
    }
}

impl VariableReducer_c677 {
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
        VariableReducer_c677_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_d636::dtor(this as *mut RequiredOptimizationReducer_d636);
    }
}

impl VariableReducer_6216 {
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
        VariableReducer_6216_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_fc71::dtor(this as *mut RequiredOptimizationReducer_fc71);
    }
}

impl VariableReducer_8f4a {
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
        VariableReducer_8f4a_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_9a15::dtor(this as *mut RequiredOptimizationReducer_9a15);
    }
}

impl VariableReducer_b1f0 {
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
        VariableReducer_b1f0_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_c2fc::dtor(this as *mut RequiredOptimizationReducer_c2fc);
    }
}

impl VariableReducer_9aaa {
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
        VariableReducer_9aaa_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_6447::dtor(this as *mut RequiredOptimizationReducer_6447);
    }
}

impl VariableReducer_2860 {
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
        VariableReducer_2860_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_24d0::dtor(this as *mut RequiredOptimizationReducer_24d0);
    }
}

impl VariableReducer_417c {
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
        VariableReducer_417c_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_2a50::dtor(this as *mut RequiredOptimizationReducer_2a50);
    }
}

impl VariableReducer_ec7f {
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
        VariableReducer_ec7f_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_e8e6::dtor(this as *mut RequiredOptimizationReducer_e8e6);
    }
}

impl VariableReducer_1a2e {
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
        VariableReducer_1a2e_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_7120::dtor(this as *mut RequiredOptimizationReducer_7120);
    }
}

impl VariableReducer_1869 {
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
        VariableReducer_1869_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_879c::dtor(this as *mut RequiredOptimizationReducer_879c);
    }
}

impl VariableReducer_52a2 {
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
        VariableReducer_52a2_VariableTable::dtor(&raw mut (*this).table_);
        RequiredOptimizationReducer_00a5::dtor(this as *mut RequiredOptimizationReducer_00a5);
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer_2711::Bind(this as *mut BranchEliminationReducer_2711, new_block);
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
        let merge_variables = VariableReducer_c366_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_f1da::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_999d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_999d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_999d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_999d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_999d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_999d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_999d_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_ec4f::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_999d_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer_6d30::Bind(this as *mut BranchEliminationReducer_6d30, new_block);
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
        let merge_variables = VariableReducer_2c3b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_140a::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_f279::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_f279::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_f279_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_f279::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_f279::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_f279_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_f279_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_d6e9::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_f279_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_fb8b {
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
        let merge_variables = VariableReducer_fb8b_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_22e3::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_229d::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_229d::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_229d_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_229d::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_229d::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_229d_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_229d_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_9421::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_229d_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_0224 {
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
        let merge_variables = VariableReducer_0224_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_bcb9::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_94b6::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_94b6::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_94b6_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_94b6::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_94b6::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_94b6_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_94b6_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_fab4::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_94b6_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_c677 {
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
        let merge_variables = VariableReducer_c677_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_913f::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_5e5a::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_5e5a::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_5e5a_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_VariableReducer::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_5e5a::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_5e5a::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_5e5a_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_5e5a_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_ad9f::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_5e5a_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_c194::Bind(this as *mut ValueNumberingReducer_c194, new_block);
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
        let merge_variables = VariableReducer_6216_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_1d70::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_989c::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_989c::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_989c_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_989c::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_989c::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_989c_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_989c_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_ae08::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_989c_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_8f4a {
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
        let merge_variables = VariableReducer_8f4a_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_02e0::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_92ed::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_92ed::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_92ed_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_92ed::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_92ed::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_92ed_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_92ed_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_b274::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_92ed_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_b1f0 {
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
        let merge_variables = VariableReducer_b1f0_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_b9b5::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_3c00::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_3c00::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_3c00_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_3c00::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_3c00::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_3c00_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_3c00_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_52c4::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_3c00_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_9aaa {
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
        let merge_variables = VariableReducer_9aaa_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_dede::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_4429::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_4429::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_4429_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_4429::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_4429::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_4429_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_4429_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_0be2::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_4429_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_2860 {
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
        let merge_variables = VariableReducer_2860_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_8625::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_ca20::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_ca20::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_ca20_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis = ZoneVector_pair_Variable_OpIndex::new(
                    Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)),
                );
                let mut begin_2 =
                    IntrusiveSet_Variable_ca20::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_ca20::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_ca20_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_ca20_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_09a6::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_ca20_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_417c {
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
        let merge_variables = VariableReducer_417c_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_5dca::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_bb63::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_bb63::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_bb63_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_bb63::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_bb63::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_bb63_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_bb63_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_4706::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_bb63_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_ec7f {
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
        let merge_variables = VariableReducer_ec7f_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_a73b::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_14fb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_14fb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_14fb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_14fb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_14fb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_14fb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_14fb_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_af8c::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_14fb_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_1a2e {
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
        let merge_variables = VariableReducer_1a2e_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_ee6a::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_c882::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_c882::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_c882_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_c882::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_c882::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_c882_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_c882_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_450d::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_c882_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_1869 {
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
        let merge_variables = VariableReducer_1869_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_80a0::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_43bc::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_43bc::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_43bc_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_43bc::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_43bc::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_43bc_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_43bc_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_3ea3::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_43bc_iterator::op_inc(&raw mut begin_2);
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

impl VariableReducer_52a2 {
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
        let merge_variables = VariableReducer_52a2_Bind_Lambda { this_: this };
        ChangeTrackingSnapshotTable_VariableTable_e49d::StartNewSnapshot_Lambda(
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
                IntrusiveSet_Variable_53cb::begin(&raw const (*this).table_.active_loop_variables.base);
            let active_loop_variables_end =
                IntrusiveSet_Variable_53cb::end(&raw const (*this).table_.active_loop_variables.base);
            if IntrusiveSet_Variable_53cb_iterator::op_ne(
                &raw const active_loop_variables_begin,
                active_loop_variables_end,
            ) {
                let mut pending_phis =
                    ZoneVector_pair_Variable_OpIndex::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)));
                let mut begin_2 =
                    IntrusiveSet_Variable_53cb::begin(&raw const (*this).table_.active_loop_variables.base);
                let end_2 = IntrusiveSet_Variable_53cb::end(&raw const (*this).table_.active_loop_variables.base);
                while IntrusiveSet_Variable_53cb_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut var = IntrusiveSet_Variable_53cb_iterator::op_deref(&raw mut begin_2);
                    let rep = (*Variable::data(&raw mut var)).rep;
                    let pending_loop_phi = V_Any::new_OpIndex(AssemblerOpInterface_5c68::PendingLoopPhi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base,
                        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var),
                        RegisterRepresentation::new_MaybeRegisterRepresentation(rep),
                    ));
                    Self::SetVariable(this, var, pending_loop_phi.base);
                    ZoneVector_pair_Variable_OpIndex::push_back(
                        &raw mut pending_phis,
                        &mut pair_Variable_OpIndex::new_Variable_ref_V_Any_ref_0(var, pending_loop_phi),
                    );
                    IntrusiveSet_Variable_53cb_iterator::op_inc(&raw mut begin_2);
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
pub struct VariableReducer_52a2_Bind_Lambda {
    pub this_: *mut VariableReducer_52a2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_8f4a_Bind_Lambda {
    pub this_: *mut VariableReducer_8f4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_ec7f_Bind_Lambda {
    pub this_: *mut VariableReducer_ec7f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_fb8b_Bind_Lambda {
    pub this_: *mut VariableReducer_fb8b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_6216_Bind_Lambda {
    pub this_: *mut VariableReducer_6216,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_0224_Bind_Lambda {
    pub this_: *mut VariableReducer_0224,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_9aaa_Bind_Lambda {
    pub this_: *mut VariableReducer_9aaa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1a2e_Bind_Lambda {
    pub this_: *mut VariableReducer_1a2e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c366_Bind_Lambda {
    pub this_: *mut VariableReducer_c366,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2c3b_Bind_Lambda {
    pub this_: *mut VariableReducer_2c3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_417c_Bind_Lambda {
    pub this_: *mut VariableReducer_417c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_c677_Bind_Lambda {
    pub this_: *mut VariableReducer_c677,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_2860_Bind_Lambda {
    pub this_: *mut VariableReducer_2860,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_b1f0_Bind_Lambda {
    pub this_: *mut VariableReducer_b1f0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableReducer_1869_Bind_Lambda {
    pub this_: *mut VariableReducer_1869,
}

impl VariableReducer_c366_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_d67f::output_graph(VariableReducer_c366::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_ec4f::LoadRootRegister(
                    &raw mut (*VariableReducer_c366::Asm((*this).this_))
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
        VariableReducer_c366::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2c3b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_edd0::output_graph(VariableReducer_2c3b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_d6e9::LoadRootRegister(
                    &raw mut (*VariableReducer_2c3b::Asm((*this).this_))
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
        VariableReducer_2c3b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_fb8b_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_1320::output_graph(VariableReducer_fb8b::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_9421::LoadRootRegister(
                    &raw mut (*VariableReducer_fb8b::Asm((*this).this_))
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
        VariableReducer_fb8b::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_0224_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_7f3a::output_graph(VariableReducer_0224::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_fab4::LoadRootRegister(
                    &raw mut (*VariableReducer_0224::Asm((*this).this_))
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
        VariableReducer_0224::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_c677_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_VariableReducer::output_graph(VariableReducer_c677::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_ad9f::LoadRootRegister(
                    &raw mut (*VariableReducer_c677::Asm((*this).this_)).base_VariableReducer_c677.base.base.base.base,
                );
            }
        }
        VariableReducer_c677::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_6216_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_f4d1::output_graph(VariableReducer_6216::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_ae08::LoadRootRegister(
                    &raw mut (*VariableReducer_6216::Asm((*this).this_))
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
        VariableReducer_6216::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_8f4a_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_f472::output_graph(VariableReducer_8f4a::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_b274::LoadRootRegister(
                    &raw mut (*VariableReducer_8f4a::Asm((*this).this_))
                        .base_GraphVisitor_2a23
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
        VariableReducer_8f4a::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_b1f0_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_accf::output_graph(VariableReducer_b1f0::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_52c4::LoadRootRegister(
                    &raw mut (*VariableReducer_b1f0::Asm((*this).this_))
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
        VariableReducer_b1f0::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_9aaa_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_fe30::output_graph(VariableReducer_9aaa::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_0be2::LoadRootRegister(
                    &raw mut (*VariableReducer_9aaa::Asm((*this).this_))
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
        VariableReducer_9aaa::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_2860_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_LoopPeelingReducer::output_graph(VariableReducer_2860::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_09a6::LoadRootRegister(
                    &raw mut (*VariableReducer_2860::Asm((*this).this_))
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
        VariableReducer_2860::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_417c_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_04bb::output_graph(VariableReducer_417c::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_4706::LoadRootRegister(
                    &raw mut (*VariableReducer_417c::Asm((*this).this_))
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
        VariableReducer_417c::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_ec7f_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_01e4::output_graph(VariableReducer_ec7f::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_af8c::LoadRootRegister(
                    &raw mut (*VariableReducer_ec7f::Asm((*this).this_))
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
        VariableReducer_ec7f::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_1a2e_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_4f84::output_graph(VariableReducer_1a2e::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_450d::LoadRootRegister(
                    &raw mut (*VariableReducer_1a2e::Asm((*this).this_))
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
        VariableReducer_1a2e::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_1869_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_79d5::output_graph(VariableReducer_1869::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_3ea3::LoadRootRegister(
                    &raw mut (*VariableReducer_1869::Asm((*this).this_))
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
        VariableReducer_1869::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_52a2_Bind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut var: Variable, predecessors: Vector_const_OpIndex) -> OpIndex {
        for idx in rt::values(predecessors.begin(), predecessors.end()) {
            if !idx.valid() {
                // If any of the predecessors' value is Invalid, then we shouldn't
                // merge {var}.
                return OpIndex::Invalid();
            } else if Operation::Is_LoadRootRegisterOp(Graph::Get(
                Assembler_GraphVisitor_d259::output_graph(VariableReducer_52a2::Asm((*this).this_)),
                idx,
            )) {
                // Variables that once contain the root register never contain another
                // value.
                return AssemblerOpInterface_5c68::LoadRootRegister(
                    &raw mut (*VariableReducer_52a2::Asm((*this).this_))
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
        VariableReducer_52a2::MergeOpIndices((*this).this_, predecessors, (*Variable::data(&raw mut var)).rep)
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = BranchEliminationReducer_2711::ReduceGoto(
            this as *mut BranchEliminationReducer_2711,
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
                    Assembler_GraphVisitor_d67f::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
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

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = BranchEliminationReducer_6d30::ReduceGoto(
            this as *mut BranchEliminationReducer_6d30,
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
                    Assembler_GraphVisitor_edd0::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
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

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_ca78::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_ca78,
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
                    Assembler_GraphVisitor_1320::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_1320::output_graph(Self::Asm(this)),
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

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_ef05::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_ef05,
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
                    Assembler_GraphVisitor_7f3a::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_7f3a::output_graph(Self::Asm(this)),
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

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_0981::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_0981,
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
                    Assembler_VariableReducer::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_VariableReducer::output_graph(Self::Asm(this)),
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

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_96cf::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_96cf,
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
                    Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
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

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_898c::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_898c,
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
                    Assembler_GraphVisitor_f472::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_f472::output_graph(Self::Asm(this)),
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

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_c8d0::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_c8d0,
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
                    Assembler_GraphVisitor_accf::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_accf::output_graph(Self::Asm(this)),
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

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_1313::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_1313,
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
                    Assembler_GraphVisitor_fe30::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_fe30::output_graph(Self::Asm(this)),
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

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_1add::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_1add,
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
                    Assembler_GraphVisitor_LoopPeelingReducer::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm(this)),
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

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_97a1::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_97a1,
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
                    Assembler_GraphVisitor_04bb::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_04bb::output_graph(Self::Asm(this)),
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

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_8c77,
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
                    Assembler_GraphVisitor_01e4::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_01e4::output_graph(Self::Asm(this)),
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

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_1d3d::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_1d3d,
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
                    Assembler_GraphVisitor_4f84::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_4f84::output_graph(Self::Asm(this)),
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

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_81df::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_81df,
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
                    Assembler_GraphVisitor_79d5::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_79d5::output_graph(Self::Asm(this)),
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

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        let result = V_None_::new_OpIndex(UniformReducerAdapter_09ef::ReduceGoto_Block_ptr_bool(
            this as *mut UniformReducerAdapter_09ef,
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
                    Assembler_GraphVisitor_d259::Get(Self::Asm(this), *pending_phi_idx),
                );
                Graph::Replace_PhiOp_9800(
                    Assembler_GraphVisitor_d259::output_graph(Self::Asm(this)),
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

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn GetVariable(this: *mut Self, var: Variable) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::Get(&raw const (*this).table_.base.base, var)
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, var: Variable, predecessor_index: i32) -> OpIndex {
        *SnapshotTable_OpIndex_VariableData::GetPredecessorValue(
            &raw mut (*this).table_.base.base,
            var,
            predecessor_index,
        )
    }
}

impl VariableReducer_c366 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_d67f::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_2c3b {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_edd0::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_fb8b {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_1320::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_0224 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_7f3a::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_6216 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_8f4a {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_f472::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_b1f0 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_accf::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_9aaa {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_fe30::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_2860 {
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
            (Graph::max_merge_pred_count(Assembler_GraphVisitor_LoopPeelingReducer::input_graph(Self::Asm(this)))
                as usize)
                .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
                < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_417c {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_04bb::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_ec7f {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_01e4::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_1a2e {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_4f84::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_1869 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_79d5::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_52a2 {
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
        let can_create: bool = (Graph::max_merge_pred_count(Assembler_GraphVisitor_d259::input_graph(Self::Asm(this)))
            as usize)
            .wrapping_mul(((*this).variable_count_ as usize).wrapping_add(n))
            < kMaxAllowedMergeStateSize as usize;
        if !can_create {
            (*this).too_many_variables_bailouts_count_ = (*this).too_many_variables_bailouts_count_.wrapping_add(1);
        }
        can_create
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_d67f::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_f1da::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_edd0::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_140a::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_1320::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_22e3::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_7f3a::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_bcb9::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_VariableReducer::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_913f::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_f4d1::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_1d70::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_f472::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_02e0::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_accf::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_b9b5::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_fe30::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_dede::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_LoopPeelingReducer::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_8625::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_04bb::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_5dca::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_01e4::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_a73b::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_4f84::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_ee6a::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_79d5::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_80a0::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn SetVariable(this: *mut Self, var: Variable, new_index: OpIndex) {
        if Assembler_GraphVisitor_d259::generating_unreachable_operations(Self::Asm(this)) {
            return;
        }
        ChangeTrackingSnapshotTable_VariableTable_e49d::Set(&raw mut (*this).table_.base, var, new_index);
    }
}

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_f1da::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_140a::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_22e3::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_bcb9::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_1d70::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_02e0::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_b9b5::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_dede::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_8625::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_5dca::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_a73b::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_ee6a::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_80a0::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn NewLoopInvariantVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_e49d::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: true, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_913f::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, rep: MaybeRegisterRepresentation) -> Variable {
        (*this).variable_count_ = (*this).variable_count_.wrapping_add(1);
        ChangeTrackingSnapshotTable_VariableTable_5dca::NewKey(
            &raw mut (*this).table_.base,
            VariableData { rep, loop_invariant: false, active_loop_variables_index: IntrusiveSetIndex::new() },
            OpIndex::Invalid(),
        )
    }
}

impl VariableReducer_c366 {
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

impl VariableReducer_2c3b {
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

impl VariableReducer_fb8b {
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

impl VariableReducer_0224 {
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

impl VariableReducer_c677 {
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

impl VariableReducer_6216 {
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

impl VariableReducer_8f4a {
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

impl VariableReducer_b1f0 {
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

impl VariableReducer_9aaa {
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

impl VariableReducer_2860 {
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

impl VariableReducer_417c {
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

impl VariableReducer_ec7f {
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

impl VariableReducer_1a2e {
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

impl VariableReducer_1869 {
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

impl VariableReducer_52a2 {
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

impl VariableReducer_c366 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_ec4f::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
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

impl VariableReducer_2c3b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_d6e9::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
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

impl VariableReducer_fb8b {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_9421::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_1320::output_graph(Self::Asm(this)),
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

impl VariableReducer_0224 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_fab4::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_7f3a::output_graph(Self::Asm(this)),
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

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_ad9f::Phi(
                &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_VariableReducer::output_graph(Self::Asm(this)),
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

impl VariableReducer_6216 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_ae08::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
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

impl VariableReducer_8f4a {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_b274::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_f472::output_graph(Self::Asm(this)),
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

impl VariableReducer_b1f0 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_52c4::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_accf::output_graph(Self::Asm(this)),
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

impl VariableReducer_9aaa {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_0be2::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_fe30::output_graph(Self::Asm(this)),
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

impl VariableReducer_2860 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_09a6::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm(this)),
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

impl VariableReducer_417c {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_4706::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_04bb::output_graph(Self::Asm(this)),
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

impl VariableReducer_ec7f {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_af8c::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_01e4::output_graph(Self::Asm(this)),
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

impl VariableReducer_1a2e {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_450d::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_4f84::output_graph(Self::Asm(this)),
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

impl VariableReducer_1869 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_3ea3::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_79d5::output_graph(Self::Asm(this)),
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

impl VariableReducer_52a2 {
    #[inline]
    pub unsafe fn MergeOpIndices(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        maybe_rep: MaybeRegisterRepresentation,
    ) -> OpIndex {
        if op_ne_MaybeRegisterRepresentation(maybe_rep, MaybeRegisterRepresentation::None_()) {
            // Every Operation that has a RegisterRepresentation can be merged with a
            // simple Phi.
            AssemblerOpInterface_5c68::Phi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base,
                VectorOf_Vector_const_OpIndex_ref(inputs),
                RegisterRepresentation::new_MaybeRegisterRepresentation(maybe_rep),
            )
        } else if Operation::Is_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_d259::output_graph(Self::Asm(this)),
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

impl VariableReducer_c366 {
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
                    Assembler_GraphVisitor_d67f::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_d67f::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_ec4f::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_2c3b {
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
                    Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_edd0::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_d6e9::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_fb8b {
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
                    Assembler_GraphVisitor_1320::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_1320::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_9421::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_0224 {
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
                    Assembler_GraphVisitor_7f3a::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_7f3a::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_fab4::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2609.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_c677 {
    #[inline]
    pub unsafe fn MergeFrameState(this: *mut Self, frame_states_indices: Vector_const_OpIndex) -> OpIndex {
        rt::large!(frame_states, SmallVector_const_FrameStateOp_ptr_32);
        SmallVector_const_FrameStateOp_ptr_32::ctor(frame_states);
        let _frame_states = rt::guard(frame_states);
        SmallVector_const_FrameStateOp_ptr_32::reserve(frame_states, frame_states_indices.size());
        for idx in rt::values(frame_states_indices.begin(), frame_states_indices.end()) {
            SmallVector_const_FrameStateOp_ptr_32::push_back(
                frame_states,
                Operation::Cast_FrameStateOp(Graph::Get(Assembler_VariableReducer::output_graph(Self::Asm(this)), idx)),
            );
        }
        let first_frame = *SmallVector_const_FrameStateOp_ptr_32::op_index(frame_states, 0);
        rt::large!(new_inputs, SmallVector_OpIndex_32);
        SmallVector_OpIndex_32::ctor(new_inputs);
        let _new_inputs = rt::guard(new_inputs);
        // Merging the parent frame states.
        if (*first_frame).inlined {
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_VariableReducer::phase_zone(Self::Asm(this)));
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
            let mut indices_to_merge = ZoneVector_OpIndex::new(Assembler_VariableReducer::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_ad9f::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_6216 {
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
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_ae08::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_4e79.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_8f4a {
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
                    Assembler_GraphVisitor_f472::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_f472::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_b274::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_b1f0 {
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
                    Assembler_GraphVisitor_accf::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_accf::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_52c4::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_9aaa {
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
                    Assembler_GraphVisitor_fe30::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_fe30::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_0be2::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_2860 {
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
                    Assembler_GraphVisitor_LoopPeelingReducer::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_LoopPeelingReducer::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_09a6::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_417c {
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
                    Assembler_GraphVisitor_04bb::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_04bb::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_4706::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_ec7f {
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
                    Assembler_GraphVisitor_01e4::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_01e4::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_af8c::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_1a2e {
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
                    Assembler_GraphVisitor_4f84::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_4f84::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_450d::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_1869 {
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
                    Assembler_GraphVisitor_79d5::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_79d5::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_3ea3::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}

impl VariableReducer_52a2 {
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
                    Assembler_GraphVisitor_d259::output_graph(Self::Asm(this)),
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)));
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
                ZoneVector_OpIndex::new(Assembler_GraphVisitor_d259::phase_zone(Self::Asm(this)));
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
        AssemblerOpInterface_5c68::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_32_ref(new_inputs).to_Vector_const_OpIndex_OpIndex(),
            (*first_frame).inlined,
            (*first_frame).data,
        )
        .base
    }
}
