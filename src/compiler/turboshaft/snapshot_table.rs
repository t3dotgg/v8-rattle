// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    VectorOf_const_MapMaskAndOr, VectorOf_const_OpIndex, VectorOf_const_StoreObservability, VectorOf_const_Type,
    VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr, VectorOf_const_ValueType, VectorOf_const_bool,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_1bdab, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_241d4,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_399a2, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_54852,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_55405, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7e810,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7f0b8, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_d636e,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_ea7ec, base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f4797,
    base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f97dc, base_VectorOf_Snapshot_initializer_list_Snapshot_265_2d290,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_4c6c9,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_6dc1e,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_86f20,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_9a745,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_9e729,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_f39b3,
    base_VectorOf_Snapshot_initializer_list_Snapshot_265_fdf78, base_Vector_LogEntry_004ae, base_Vector_LogEntry_09994,
    base_Vector_LogEntry_1c4ff, base_Vector_LogEntry_4080d, base_Vector_LogEntry_77ca8, base_Vector_LogEntry_7e473,
    base_Vector_LogEntry_7f1f9, base_Vector_LogEntry_bf215, base_Vector_LogEntry_c2350, base_Vector_LogEntry_e5094,
    base_Vector_LogEntry_f0939, base_Vector_const_Snapshot_08047, base_Vector_const_Snapshot_16db9,
    base_Vector_const_Snapshot_215e4, base_Vector_const_Snapshot_413f4, base_Vector_const_Snapshot_7996d,
    base_Vector_const_Snapshot_c0b00, base_Vector_const_Snapshot_d349a, base_Vector_const_Snapshot_dcefe,
    base_Vector_const_Snapshot_df2df, base_Vector_const_Snapshot_e95c6, base_Vector_const_Snapshot_f9634,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807, LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821,
    LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847, LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807,
    LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821, LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847,
    MapMaskAndOr, MemoryContentTable,
};
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, MaybeRedundantStoresTable, MaybeRedundantStoresTable_BeginBlock_Lambda,
    MaybeRedundantStoresTable_Seal_Lambda, StoreObservability,
};
use crate::src::compiler::turboshaft::type_inference_analysis::{
    TypeInferenceAnalysis_ProcessBlock_0_Lambda, TypeInferenceAnalysis_ProcessBlock_1_Lambda,
};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_5838_Bind_Lambda, TypeInferenceReducer_7c92_Bind_Lambda,
};
use crate::src::compiler::turboshaft::types::{Type, op_eq};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_072c_Bind_Lambda, VariableReducer_072c_VariableTable, VariableReducer_0ec2_Bind_Lambda,
    VariableReducer_0ec2_VariableTable, VariableReducer_17bd_Bind_Lambda, VariableReducer_17bd_VariableTable,
    VariableReducer_1f75_Bind_Lambda, VariableReducer_1f75_VariableTable, VariableReducer_2da5_Bind_Lambda,
    VariableReducer_2da5_VariableTable, VariableReducer_2ee4_Bind_Lambda, VariableReducer_2ee4_VariableTable,
    VariableReducer_32cb_Bind_Lambda, VariableReducer_32cb_VariableTable, VariableReducer_3786_Bind_Lambda,
    VariableReducer_3786_VariableTable, VariableReducer_44b5_Bind_Lambda, VariableReducer_44b5_VariableTable,
    VariableReducer_506b_Bind_Lambda, VariableReducer_506b_VariableTable, VariableReducer_554e_Bind_Lambda,
    VariableReducer_554e_VariableTable, VariableReducer_572b_Bind_Lambda, VariableReducer_572b_VariableTable,
    VariableReducer_5b8f_Bind_Lambda, VariableReducer_5b8f_VariableTable, VariableReducer_60fb_Bind_Lambda,
    VariableReducer_60fb_VariableTable, VariableReducer_6376_Bind_Lambda, VariableReducer_6376_VariableTable,
    VariableReducer_71aa_Bind_Lambda, VariableReducer_71aa_VariableTable, VariableReducer_78fd_Bind_Lambda,
    VariableReducer_78fd_VariableTable, VariableReducer_7ccb_Bind_Lambda, VariableReducer_7ccb_VariableTable,
    VariableReducer_7d8e_Bind_Lambda, VariableReducer_7d8e_VariableTable, VariableReducer_8b38_Bind_Lambda,
    VariableReducer_8b38_VariableTable, VariableReducer_96cb_Bind_Lambda, VariableReducer_96cb_VariableTable,
    VariableReducer_9f3b_Bind_Lambda, VariableReducer_9f3b_VariableTable, VariableReducer_b19b_Bind_Lambda,
    VariableReducer_b19b_VariableTable, VariableReducer_c1ac_Bind_Lambda, VariableReducer_c1ac_VariableTable,
    VariableReducer_c558_Bind_Lambda, VariableReducer_c558_VariableTable, VariableReducer_e5dd_Bind_Lambda,
    VariableReducer_e5dd_VariableTable, VariableReducer_e806_Bind_Lambda, VariableReducer_e806_VariableTable,
    VariableReducer_f019_Bind_Lambda, VariableReducer_f019_VariableTable, VariableReducer_fdbf_Bind_Lambda,
    VariableReducer_fdbf_VariableTable, VariableReducer_fdf2_Bind_Lambda, VariableReducer_fdf2_VariableTable,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672, WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691,
    WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672, WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691,
    WasmMemoryContentTable,
};
use crate::src::copies::base::iterator::{
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_105bb,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_199a0,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_51389,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_aa854,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_d7557,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649,
    base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_09425,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_32b3d,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_62dd5,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_73378,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_7513a,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_8236d,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_c2c88,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_d2113,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_dc0d7,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_e4432,
    base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f,
};
use crate::src::copies::base::logging::CmpLEImpl_usize_u32;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_17221,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_77b56,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_a4c87,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_ba155,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_c191d,
    __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5,
    __Cr_reverse_iterator_LogEntry_ptr_2cbdd, __Cr_reverse_iterator_LogEntry_ptr_562bf,
    __Cr_reverse_iterator_LogEntry_ptr_6a734, __Cr_reverse_iterator_LogEntry_ptr_6c167,
    __Cr_reverse_iterator_LogEntry_ptr_8ceda, __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    __Cr_reverse_iterator_LogEntry_ptr_a85ba, __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    __Cr_reverse_iterator_LogEntry_ptr_d0c3c, __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    __Cr_reverse_iterator_LogEntry_ptr_db257, __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127, __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110, __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea, __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de, __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040, __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9, op_ne_0734,
    op_ne_0986, op_ne_12c8, op_ne_242d, op_ne_31a8, op_ne_48ea, op_ne_5c5d, op_ne_5d13, op_ne_7f70, op_ne_bb2e,
    op_ne_f294,
};
use crate::src::copies::lib::deque::{
    deque_180c, deque_3aec, deque_536b, deque_5871, deque_6134, deque_93ed, deque_SnapshotData_46ac,
    deque_SnapshotData_5019, deque_SnapshotData_50f3, deque_SnapshotData_7069, deque_SnapshotData_881b,
    deque_SnapshotData_a200, deque_SnapshotData_afd0, deque_SnapshotData_bcc7, deque_SnapshotData_be82,
    deque_SnapshotData_c65f, deque_SnapshotData_e104, deque_b10c, deque_d498, deque_d7d8, deque_d88b, deque_e3a6,
};
use crate::src::copies::lib::initializer_list::{
    std__initializer_list_Snapshot_0004d, std__initializer_list_Snapshot_25195, std__initializer_list_Snapshot_5658b,
    std__initializer_list_Snapshot_7f4a8, std__initializer_list_Snapshot_947fb, std__initializer_list_Snapshot_a381a,
    std__initializer_list_Snapshot_cb2d3, std__initializer_list_Snapshot_e85c6,
};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829;
use crate::src::maglev::turbolev_escape_analysis::{FieldValuesTracker_CreateSnapshotFor_Lambda_1033, ObjectField};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneDeque_14d2, ZoneDeque_1c8e, ZoneDeque_24b1, ZoneDeque_32bc, ZoneDeque_4a01, ZoneDeque_4e85, ZoneDeque_69ce,
    ZoneDeque_83f3, ZoneDeque_a9d7, ZoneDeque_eb3f, ZoneDeque_fb3d, ZoneVector_0286, ZoneVector_2125, ZoneVector_4cd1,
    ZoneVector_5647, ZoneVector_5c76, ZoneVector_7a02, ZoneVector_8677, ZoneVector_MapMaskAndOr, ZoneVector_OpIndex,
    ZoneVector_StoreObservability, ZoneVector_Type, ZoneVector_ValueNode_ptr, ZoneVector_ValueType, ZoneVector_ae0c,
    ZoneVector_bool, ZoneVector_c56a, ZoneVector_const_ValueNode_ptr, ZoneVector_d679, ZoneVector_d6ac,
    internal_ZoneDeque_SnapshotData_050a7, internal_ZoneDeque_SnapshotData_1a2bc,
    internal_ZoneDeque_SnapshotData_3185c, internal_ZoneDeque_SnapshotData_4eb4e,
    internal_ZoneDeque_SnapshotData_62a7e, internal_ZoneDeque_SnapshotData_8367f,
    internal_ZoneDeque_SnapshotData_b5596, internal_ZoneDeque_SnapshotData_cbfbb,
    internal_ZoneDeque_SnapshotData_e4855, internal_ZoneDeque_SnapshotData_eb041,
    internal_ZoneDeque_SnapshotData_fc52f, internal_ZoneVector_LogEntry_1897a, internal_ZoneVector_LogEntry_212ce,
    internal_ZoneVector_LogEntry_24ac9, internal_ZoneVector_LogEntry_46761, internal_ZoneVector_LogEntry_56f03,
    internal_ZoneVector_LogEntry_6d7c2, internal_ZoneVector_LogEntry_a663a, internal_ZoneVector_LogEntry_c03b1,
    internal_ZoneVector_LogEntry_c0bb4, internal_ZoneVector_LogEntry_f486b, internal_ZoneVector_LogEntry_fd50b,
    internal_ZoneVector_SnapshotData_ptr_1bd21, internal_ZoneVector_SnapshotData_ptr_37c1f,
    internal_ZoneVector_SnapshotData_ptr_43f88, internal_ZoneVector_SnapshotData_ptr_4be35,
    internal_ZoneVector_SnapshotData_ptr_64c37, internal_ZoneVector_SnapshotData_ptr_9144b,
    internal_ZoneVector_SnapshotData_ptr_a275e, internal_ZoneVector_SnapshotData_ptr_bbcaf,
    internal_ZoneVector_SnapshotData_ptr_de3f9, internal_ZoneVector_SnapshotData_ptr_e5b56,
    internal_ZoneVector_SnapshotData_ptr_ec6e5,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoKeyData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoChangeCallback {
    pub _empty: u8,
}

// Place `KeyData` in a superclass to benefit from empty-base optimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_bool_NoKeyData {
    pub value: bool,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    pub value: *const ValueNode,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    pub value: MapMaskAndOr,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    pub base: KeyData,
    pub value: OpIndex,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_OpIndex_VariableData {
    pub base: VariableData,
    pub value: OpIndex,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    pub base: crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    pub value: OpIndex,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_9c35 {
    pub base: MaybeRedundantStoresKeyData,
    pub value: StoreObservability,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_Type_NoKeyData {
    pub value: Type,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    pub value: *mut ValueNode,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_ValueNode_ptr_ObjectField {
    pub base: ObjectField,
    pub value: *mut ValueNode,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry_ValueType_NoKeyData {
    pub value: ValueType,
    // `merge_offset` is the offset in `merge_values_` where we store the
    // merged values. It is used during merging (to know what to merge) and when
    // calling GetPredecessorValue.
    pub merge_offset: u32,
    // Used during merging: the index of the predecessor for which we last
    // recorded a value. This allows us to only use the last value for a given
    // predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

impl SnapshotTableEntry_bool_NoKeyData {
    #[inline]
    pub unsafe fn new(value: bool, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    #[inline]
    pub unsafe fn new(value: *const ValueNode, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    #[inline]
    pub unsafe fn new(value: MapMaskAndOr, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    #[inline]
    pub unsafe fn new(value: OpIndex, data: KeyData) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_OpIndex_VariableData {
    #[inline]
    pub unsafe fn new(value: OpIndex, data: VariableData) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    #[inline]
    pub unsafe fn new(
        value: OpIndex,
        data: crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    ) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_9c35 {
    #[inline]
    pub unsafe fn new(value: StoreObservability, data: MaybeRedundantStoresKeyData) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_Type_NoKeyData {
    #[inline]
    pub unsafe fn new(value: Type, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    #[inline]
    pub unsafe fn new(value: *mut ValueNode, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_ValueNode_ptr_ObjectField {
    #[inline]
    pub unsafe fn new(value: *mut ValueNode, data: ObjectField) -> Self {
        Self {
            base: data,
            value,
            merge_offset: Self::kNoMergeOffset,
            last_merged_predecessor: Self::kNoMergedPredecessor,
        }
    }
}

impl SnapshotTableEntry_ValueType_NoKeyData {
    #[inline]
    pub unsafe fn new(value: ValueType, data: NoKeyData) -> Self {
        Self { value, merge_offset: Self::kNoMergeOffset, last_merged_predecessor: Self::kNoMergedPredecessor }
    }
}

impl SnapshotTableEntry_bool_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_OpIndex_VariableData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_9c35 {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_Type_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueNode_ptr_ObjectField {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueType_NoKeyData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTableEntry_bool_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_OpIndex_VariableData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_9c35 {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_Type_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueNode_ptr_ObjectField {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTableEntry_ValueType_NoKeyData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

// A `SnapshotTableKey` identifies an entry in the `SnapshotTable`. For better
// performance, keys always have identity. The template parameter `KeyData` can
// be used to embed additional data in the keys. A Key is implemented as a
// pointer into the table, which also contains the `KeyData`. Therefore, keys
// have pointer-size and are cheap to copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_bool_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_bool_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_const_ValueNode_ptr_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_MapMaskAndOr_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
    pub entry_: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub entry_: *mut SnapshotTableEntry_OpIndex_VariableData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
    pub entry_: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_0019 {
    pub entry_: *mut SnapshotTableEntry_9c35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_Type_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_Type_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_ValueNode_ptr_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub entry_: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey_ValueType_NoKeyData {
    pub entry_: *mut SnapshotTableEntry_ValueType_NoKeyData,
}

impl Key {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut KeyData { (*this).entry_ as *mut KeyData }
}

impl Variable {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut VariableData { (*this).entry_ as *mut VariableData }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
    #[inline]
    pub unsafe fn data(
        this: *mut Self,
    ) -> *mut crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData {
        (*this).entry_ as *mut crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData
    }
}

impl SnapshotTableKey_0019 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MaybeRedundantStoresKeyData {
        (*this).entry_ as *mut MaybeRedundantStoresKeyData
    }
}

impl Key {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ObjectField { (*this).entry_ as *mut ObjectField }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { entry_: std::ptr::null_mut::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1>() }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn new() -> Self { Self { entry_: std::ptr::null_mut::<SnapshotTableEntry_OpIndex_VariableData>() } }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { entry_: std::ptr::null_mut::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b>() }
    }
}

impl SnapshotTableKey_ValueNode_ptr_NoKeyData {
    #[inline]
    pub unsafe fn new() -> Self { Self { entry_: std::ptr::null_mut::<SnapshotTableEntry_ValueNode_ptr_NoKeyData>() } }
}

impl Key {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { entry_: std::ptr::null_mut::<SnapshotTableEntry_ValueNode_ptr_ObjectField>() }
    }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry_.is_null() }
}

impl Variable {
    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry_.is_null() }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry_.is_null() }
}

impl Key {
    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry_.is_null() }
}

impl SnapshotTableKey_bool_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_bool_NoKeyData) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_const_ValueNode_ptr_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_MapMaskAndOr_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData) -> Self { Self { entry_: entry } }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_OpIndex_KeyData_ref(
        entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> Self {
        Self { entry_: entry }
    }
}

impl Variable {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_OpIndex_VariableData_ref(
        entry: *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> Self {
        Self { entry_: entry }
    }
}

impl turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_OpIndex_KeyData_ref(
        entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> Self {
        Self { entry_: entry }
    }
}

impl SnapshotTableKey_0019 {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_9c35) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_Type_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_Type_NoKeyData) -> Self { Self { entry_: entry } }
}

impl SnapshotTableKey_ValueNode_ptr_NoKeyData {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_ValueNode_ptr_NoKeyData_ref(
        entry: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> Self {
        Self { entry_: entry }
    }
}

impl Key {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_ValueNode_ptr_ObjectField_ref(
        entry: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> Self {
        Self { entry_: entry }
    }
}

impl SnapshotTableKey_ValueType_NoKeyData {
    #[inline]
    pub unsafe fn new(entry: *mut SnapshotTableEntry_ValueType_NoKeyData) -> Self { Self { entry_: entry } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_eb3f,
    pub snapshots_: internal_ZoneDeque_SnapshotData_8367f,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_1897a,
    pub root_snapshot_: *mut SnapshotTable_bool_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_bool_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_7a02,
    pub merge_values_: ZoneVector_bool,
    pub path_: internal_ZoneVector_SnapshotData_ptr_e5b56,
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_8367f::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_eb3f::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_const_ValueNode_ptr {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_69ce,
    pub snapshots_: internal_ZoneDeque_SnapshotData_3185c,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_212ce,
    pub root_snapshot_: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_4cd1,
    pub merge_values_: ZoneVector_const_ValueNode_ptr,
    pub path_: internal_ZoneVector_SnapshotData_ptr_a275e,
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_3185c::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_69ce::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_MapMaskAndOr {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_1c8e,
    pub snapshots_: internal_ZoneDeque_SnapshotData_e4855,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_fd50b,
    pub root_snapshot_: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_0286,
    pub merge_values_: ZoneVector_MapMaskAndOr,
    pub path_: internal_ZoneVector_SnapshotData_ptr_64c37,
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_e4855::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_1c8e::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_32bc,
    pub snapshots_: internal_ZoneDeque_SnapshotData_1a2bc,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_a663a,
    pub root_snapshot_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    pub current_snapshot_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_8677,
    pub merge_values_: ZoneVector_OpIndex,
    pub path_: internal_ZoneVector_SnapshotData_ptr_4be35,
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_1a2bc::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_32bc::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_OpIndex_VariableData {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_4a01,
    pub snapshots_: internal_ZoneDeque_SnapshotData_62a7e,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_c03b1,
    pub root_snapshot_: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_2125,
    pub merge_values_: ZoneVector_OpIndex,
    pub path_: internal_ZoneVector_SnapshotData_ptr_37c1f,
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_62a7e::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_4a01::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_a9d7,
    pub snapshots_: internal_ZoneDeque_SnapshotData_b5596,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_56f03,
    pub root_snapshot_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    pub current_snapshot_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_ae0c,
    pub merge_values_: ZoneVector_OpIndex,
    pub path_: internal_ZoneVector_SnapshotData_ptr_ec6e5,
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_b5596::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_a9d7::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_8e6a {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_14d2,
    pub snapshots_: internal_ZoneDeque_SnapshotData_eb041,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_f486b,
    pub root_snapshot_: *mut SnapshotTable_8e6a_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_8e6a_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_d6ac,
    pub merge_values_: ZoneVector_StoreObservability,
    pub path_: internal_ZoneVector_SnapshotData_ptr_43f88,
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_eb041::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_14d2::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_Type {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_83f3,
    pub snapshots_: internal_ZoneDeque_SnapshotData_4eb4e,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_46761,
    pub root_snapshot_: *mut SnapshotTable_Type_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_Type_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_c56a,
    pub merge_values_: ZoneVector_Type,
    pub path_: internal_ZoneVector_SnapshotData_ptr_9144b,
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_4eb4e::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_83f3::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueNode_ptr {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_4e85,
    pub snapshots_: internal_ZoneDeque_SnapshotData_fc52f,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_6d7c2,
    pub root_snapshot_: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_d679,
    pub merge_values_: ZoneVector_ValueNode_ptr,
    pub path_: internal_ZoneVector_SnapshotData_ptr_bbcaf,
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_fc52f::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_4e85::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTable {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_fb3d,
    pub snapshots_: internal_ZoneDeque_SnapshotData_050a7,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_24ac9,
    pub root_snapshot_: *mut FieldValuesTable_SnapshotData,
    pub current_snapshot_: *mut FieldValuesTable_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_5c76,
    pub merge_values_: ZoneVector_ValueNode_ptr,
    pub path_: internal_ZoneVector_SnapshotData_ptr_1bd21,
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_050a7::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_fb3d::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueType {
    pub zone_: *mut Zone,
    pub table_: ZoneDeque_24b1,
    pub snapshots_: internal_ZoneDeque_SnapshotData_cbfbb,
    // While logically each snapshot has its own log, we allocate the memory as a
    // single global log with each snapshot pointing to a section of it to reduce
    // the number of allocations.
    pub log_: internal_ZoneVector_LogEntry_c0bb4,
    pub root_snapshot_: *mut SnapshotTable_ValueType_SnapshotData,
    pub current_snapshot_: *mut SnapshotTable_ValueType_SnapshotData,
    // The following members are only used temporarily during a merge operation
    // or when creating a new snapshot.
    // They are declared here to recycle the memory, avoiding repeated
    // Zone-allocation.
    pub merging_entries_: ZoneVector_5647,
    pub merge_values_: ZoneVector_ValueType,
    pub path_: internal_ZoneVector_SnapshotData_ptr_de3f9,
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_ZoneDeque_SnapshotData_cbfbb::dtor(&raw mut (*this).snapshots_);
        ZoneDeque_24b1::dtor(&raw mut (*this).table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_Snapshot {
    pub data_: *mut SnapshotTable_bool_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_const_ValueNode_ptr_Snapshot {
    pub data_: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_MapMaskAndOr_Snapshot {
    pub data_: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    pub data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_OpIndex_VariableData_Snapshot {
    pub data_: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    pub data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_8e6a_Snapshot {
    pub data_: *mut SnapshotTable_8e6a_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_Type_Snapshot {
    pub data_: *mut SnapshotTable_Type_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueNode_ptr_Snapshot {
    pub data_: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTable_Snapshot {
    pub data_: *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueType_Snapshot {
    pub data_: *mut SnapshotTable_ValueType_SnapshotData,
}

impl SnapshotTable_bool_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_bool_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_const_ValueNode_ptr_Snapshot {
    #[inline]
    pub unsafe fn new_SnapshotData_ref(data: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData) -> Self {
        Self { data_: data }
    }
}

impl SnapshotTable_MapMaskAndOr_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_MapMaskAndOr_SnapshotData) -> Self { Self { data_: data } }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496) -> Self {
        Self { data_: data }
    }
}

impl SnapshotTable_OpIndex_VariableData_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_OpIndex_VariableData_SnapshotData) -> Self { Self { data_: data } }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db) -> Self {
        Self { data_: data }
    }
}

impl SnapshotTable_8e6a_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_8e6a_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_Type_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_Type_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_ValueNode_ptr_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueNode_ptr_SnapshotData) -> Self { Self { data_: data } }
}

impl FieldValuesTable_Snapshot {
    #[inline]
    pub unsafe fn new_SnapshotData_ref(data: *mut FieldValuesTable_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_ValueType_Snapshot {
    #[inline]
    pub unsafe fn new_SnapshotData_ref(data: *mut SnapshotTable_ValueType_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_const_ValueNode_ptr_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData) -> Self { Self { data_: data } }
}

impl FieldValuesTable_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut FieldValuesTable_SnapshotData) -> Self { Self { data_: data } }
}

impl SnapshotTable_ValueType_Snapshot {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueType_SnapshotData) -> Self { Self { data_: data } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_const_ValueNode_ptr_MaybeSnapshot {
    pub data_: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTable_MaybeSnapshot {
    pub data_: *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueType_MaybeSnapshot {
    pub data_: *mut SnapshotTable_ValueType_SnapshotData,
}

impl FieldValuesTable_MaybeSnapshot {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl SnapshotTable_ValueType_MaybeSnapshot {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl SnapshotTable_const_ValueNode_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn value(self) -> SnapshotTable_const_ValueNode_ptr_Snapshot {
        SnapshotTable_const_ValueNode_ptr_Snapshot::new(self.data_)
    }
}

impl FieldValuesTable_MaybeSnapshot {
    #[inline]
    pub unsafe fn value(self) -> FieldValuesTable_Snapshot { FieldValuesTable_Snapshot::new(self.data_) }
}

impl SnapshotTable_ValueType_MaybeSnapshot {
    #[inline]
    pub unsafe fn value(self) -> SnapshotTable_ValueType_Snapshot { SnapshotTable_ValueType_Snapshot::new(self.data_) }
}

impl SnapshotTable_const_ValueNode_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn Set(this: *mut Self, snapshot: SnapshotTable_const_ValueNode_ptr_Snapshot) {
        (*this).data_ = snapshot.data_;
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: std::ptr::null_mut::<SnapshotTable_const_ValueNode_ptr_SnapshotData>() }
    }
}

impl FieldValuesTable_MaybeSnapshot {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<FieldValuesTable_SnapshotData>() } }
}

impl SnapshotTable_ValueType_MaybeSnapshot {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<SnapshotTable_ValueType_SnapshotData>() } }
}

impl FieldValuesTable_MaybeSnapshot {
    #[inline]
    pub unsafe fn new_Snapshot(snapshot: FieldValuesTable_Snapshot) -> Self { Self { data_: snapshot.data_ } }
}

impl SnapshotTable_ValueType_MaybeSnapshot {
    #[inline]
    pub unsafe fn new_Snapshot(snapshot: SnapshotTable_ValueType_Snapshot) -> Self { Self { data_: snapshot.data_ } }
}

impl SnapshotTable_bool {
    // A new Snapshot is based on a list of predecessor Snapshots. If no
    // predecessor is given, the new Snapshot is based on the initial state of the
    // table. A single predecessor Snapshot resets the table to exactly this
    // Snapshot. In the case of multiple Snapshots, a merge function is used to
    // unify values that were set since the last common ancestor snapshot.
    // The previous Snapshot needs to be closed using Seal() before another one
    // can be created.
    // The function `change_callback` is invoked for every atomic update to a
    // table entry as part of switching to the new snapshot and merging.
    // Note that the callback might be invoked multiple times for the same key,
    // because we first roll-back changes to the common ancestor and then apply
    // the merge function. The second update will have the new value of the first
    // update as old value. We should not rely on the exact sequence of updates,
    // only on the fact that the updates collectively transform the table into the
    // new state. The motivation for this feature are secondary indices that need
    // to be kept in sync with the main table.
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_08047,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_68b41(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b59d7(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_12f82(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_8eeef(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ddac(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_9fa89(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_30d89(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f91c1(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_be087(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_94fba(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_34cba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_dff91(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_86c65(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_30d2a(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_d61bb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_57036(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c9db6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3c9dd(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_03896(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b13(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0753a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f3caf(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c3e84(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0e459(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4507f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_cae72(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_8c94b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c71e6(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f7c53(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_171fb(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_cc301(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_64d7c(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6f3e5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_881f8(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4dac8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5cac2(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_bdc0f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_1870a(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0efdd(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2dd16(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_86f84(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5ad94(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ae4b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_28837(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1ffa2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0cb4d(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_33182(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_44e15(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1bfb3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_18836(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f244b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_579d1(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_a48d2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f009f(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6bcc8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3d727(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_170a2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f6bb6(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_96690(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0f411(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_5a768(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_16eb0(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_e6f5b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_39289(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f9de9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3a7ee(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f057c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_76140(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_79ca5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b60(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6c37b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_11a29(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_bff0a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_a1718(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_24412(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5671d(
            this,
            predecessors,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1838c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        Self::turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_8961e(
            this,
            predecessors,
            change_callback,
        );
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        change_callback: *const NoChangeCallback,
    ) {
        Self::MoveToNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_a381a,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_9a745(predecessors),
            change_callback,
        );
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_947fb,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_fdf78(predecessors),
            change_callback,
        );
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_7f4a8,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_4c6c9(predecessors),
            change_callback,
        );
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_5658b,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_2d290(predecessors),
            change_callback,
        );
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_e85c6,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_f39b3(predecessors),
            change_callback,
        );
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: SnapshotTable_bool_Snapshot,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_a381a {
                __begin_: &[parent] as *const [SnapshotTable_bool_Snapshot; 1] as *const SnapshotTable_bool_Snapshot,
                __size_: 1,
            },
            change_callback,
        );
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: SnapshotTable_MapMaskAndOr_Snapshot,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_947fb {
                __begin_: &[parent] as *const [SnapshotTable_MapMaskAndOr_Snapshot; 1]
                    as *const SnapshotTable_MapMaskAndOr_Snapshot,
                __size_: 1,
            },
            change_callback,
        );
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: FieldValuesTable_Snapshot,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_5658b {
                __begin_: &[parent] as *const [FieldValuesTable_Snapshot; 1] as *const FieldValuesTable_Snapshot,
                __size_: 1,
            },
            change_callback,
        );
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn StartNewSnapshot_NoChangeCallback(
        this: *mut Self,
        parent: SnapshotTable_ValueType_Snapshot,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_e85c6 {
                __begin_: &[parent] as *const [SnapshotTable_ValueType_Snapshot; 1]
                    as *const SnapshotTable_ValueType_Snapshot,
                __size_: 1,
            },
            change_callback,
        );
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e0eba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_fd03d(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_7bed4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_ee6f1(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_00471(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b12d9(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b851f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_314bc(this, predecessors, merge_fun, change_callback);
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_dfa20(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b4930(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_c2d2b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_637ea(this, predecessors, merge_fun, change_callback);
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c1832(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ddac(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8e663(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_40ce8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_12f82(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_efc83(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_6d7c9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_572b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_96690(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1b88d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9e756(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_86f84(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e9668(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7c5cb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_34cba(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a55c2(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_30bcd(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9f3b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4507f(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf397(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_18fab(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c558_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c3e84(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1cc32(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a6142(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_96cb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f057c(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a221a(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5d4e5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e5dd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_33182(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c7476(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e84d9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1f75_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f9de9(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_324ec(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_ab33b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_c9db6(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_33e73(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_22c67(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b19b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_e6f5b(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_18b07(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b8241(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdbf_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_4dac8(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_635f8(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d97f1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_3786_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f244b(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_ead1e(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0d8a4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6f3e5(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c485b(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_eb424(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c1ac_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_170a2(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2da70(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5a1e1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_072c_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_8c94b(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_391f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a4719(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_78fd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_f7c53(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_572ba(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_280ff(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8b38_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0efdd(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_3554d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3a01e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6bcc8(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_09906(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e8ff7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_5b8f_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1bfb3(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a22d5(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_389db(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0ec2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_d61bb(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5122d(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_223ed(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_506b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_bdc0f(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9125e(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c6c6d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_f019_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_0753a(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_814b3(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e9e7a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_5a768(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2fbe6(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_12847(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_554e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_be087(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7e9ee(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b5a9f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdf2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_03896(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f9cbc(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a5db7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7ccb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_a48d2(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7d502(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e66b2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2ee4_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_cc301(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e1e23(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5ffc1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_32cb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_3ae4b(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2854c(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a199f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7d8e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1ffa2(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_faefb(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c28f6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_86c65(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8cb75(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7a411(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_bff0a(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_948f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d08ff(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_6c37b(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca9(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_325f6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_24412(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a19ae(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f08cc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        Self::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_1838c(
            this,
            predecessors,
            change_callback,
        );
        Self::turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f67f0(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_10a02(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_0_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_179f3(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_91c06(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_1_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_635e1(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_23a69(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_5838_Bind_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d02ef(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_1e646(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_7c92_Bind_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
        Self::turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e6798(this, predecessors, merge_fun, change_callback);
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        merge_fun: *const MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback(this, predecessors, change_callback);
        Self::MergePredecessors_Lambda_NoChangeCallback(this, predecessors, merge_fun, change_callback);
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        merge_fun: *const FieldValuesTracker_CreateSnapshotFor_Lambda_1033,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::MergePredecessors_Lambda_NoChangeCallback(this, predecessors, merge_fun, change_callback);
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        merge_fun: *const WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        Self::StartNewSnapshot_NoChangeCallback_Vector_const_Snapshot(this, predecessors, change_callback);
        Self::MergePredecessors_Lambda_NoChangeCallback(this, predecessors, merge_fun, change_callback);
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_bool_Snapshot {
        SnapshotTable_bool_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_1897a::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_7a02::begin(&raw mut (*this).merging_entries_),
            ZoneVector_7a02::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_bool::clear(&raw mut (*this).merge_values_);
        ZoneVector_7a02::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_afd0::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_bool_Snapshot::new(parent);
        }
        SnapshotTable_bool_Snapshot::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_const_ValueNode_ptr_Snapshot {
        SnapshotTable_const_ValueNode_ptr_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_212ce::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_4cd1::begin(&raw mut (*this).merging_entries_),
            ZoneVector_4cd1::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_const_ValueNode_ptr::clear(&raw mut (*this).merge_values_);
        ZoneVector_4cd1::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_7069::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_const_ValueNode_ptr_Snapshot::new_SnapshotData_ref(parent);
        }
        SnapshotTable_const_ValueNode_ptr_Snapshot::new_SnapshotData_ref((*this).current_snapshot_)
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_MapMaskAndOr_Snapshot {
        SnapshotTable_MapMaskAndOr_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_fd50b::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_0286::begin(&raw mut (*this).merging_entries_),
            ZoneVector_0286::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_MapMaskAndOr::clear(&raw mut (*this).merge_values_);
        ZoneVector_0286::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_a200::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_MapMaskAndOr_Snapshot::new(parent);
        }
        SnapshotTable_MapMaskAndOr_Snapshot::new((*this).current_snapshot_)
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
        turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_a663a::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_8677::begin(&raw mut (*this).merging_entries_),
            ZoneVector_8677::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_OpIndex::clear(&raw mut (*this).merge_values_);
        ZoneVector_8677::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_c65f::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086::new(parent);
        }
        turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_OpIndex_VariableData_Snapshot {
        SnapshotTable_OpIndex_VariableData_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_c03b1::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_OpIndex::clear(&raw mut (*this).merge_values_);
        ZoneVector_2125::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_bcc7::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_OpIndex_VariableData_Snapshot::new(parent);
        }
        SnapshotTable_OpIndex_VariableData_Snapshot::new((*this).current_snapshot_)
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
        turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_56f03::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_ae0c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_ae0c::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_OpIndex::clear(&raw mut (*this).merge_values_);
        ZoneVector_ae0c::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_50f3::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172::new(parent);
        }
        turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_8e6a_Snapshot {
        SnapshotTable_8e6a_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_f486b::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_d6ac::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d6ac::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_StoreObservability::clear(&raw mut (*this).merge_values_);
        ZoneVector_d6ac::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_881b::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_8e6a_Snapshot::new(parent);
        }
        SnapshotTable_8e6a_Snapshot::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_Type_Snapshot {
        SnapshotTable_Type_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_46761::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_c56a::begin(&raw mut (*this).merging_entries_),
            ZoneVector_c56a::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_Type::clear(&raw mut (*this).merge_values_);
        ZoneVector_c56a::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_46ac::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_Type_Snapshot::new(parent);
        }
        SnapshotTable_Type_Snapshot::new((*this).current_snapshot_)
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_ValueNode_ptr_Snapshot {
        SnapshotTable_ValueNode_ptr_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_6d7c2::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_d679::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d679::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_ValueNode_ptr::clear(&raw mut (*this).merge_values_);
        ZoneVector_d679::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_e104::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_ValueNode_ptr_Snapshot::new(parent);
        }
        SnapshotTable_ValueNode_ptr_Snapshot::new((*this).current_snapshot_)
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> FieldValuesTable_Snapshot {
        FieldValuesTable_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_24ac9::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_5c76::begin(&raw mut (*this).merging_entries_),
            ZoneVector_5c76::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_ValueNode_ptr::clear(&raw mut (*this).merge_values_);
        ZoneVector_5c76::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_5019::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return FieldValuesTable_Snapshot::new_SnapshotData_ref(parent);
        }
        FieldValuesTable_Snapshot::new_SnapshotData_ref((*this).current_snapshot_)
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn Seal(this: *mut Self) -> SnapshotTable_ValueType_Snapshot {
        SnapshotTable_ValueType_SnapshotData::Seal(
            (*this).current_snapshot_,
            internal_ZoneVector_LogEntry_c0bb4::size(&raw const (*this).log_),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector_5647::begin(&raw mut (*this).merging_entries_),
            ZoneVector_5647::end(&raw mut (*this).merging_entries_),
        ) {
            (*entry).last_merged_predecessor = Self::kNoMergedPredecessor;
            (*entry).merge_offset = Self::kNoMergeOffset;
        }
        ZoneVector_ValueType::clear(&raw mut (*this).merge_values_);
        ZoneVector_5647::clear(&raw mut (*this).merging_entries_);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot_).log_begin == (*(*this).current_snapshot_).log_end {
            let parent = (*(*this).current_snapshot_).parent;
            deque_SnapshotData_be82::pop_back(&raw mut (*this).snapshots_.base);
            (*this).current_snapshot_ = parent;
            return SnapshotTable_ValueType_Snapshot::new_SnapshotData_ref(parent);
        }
        SnapshotTable_ValueType_Snapshot::new_SnapshotData_ref((*this).current_snapshot_)
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_bool_NoKeyData) -> *const bool {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
        key: SnapshotTableKey_const_ValueNode_ptr_NoKeyData,
    ) -> *const *const ValueNode {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_MapMaskAndOr_NoKeyData) -> *const MapMaskAndOr {
        &raw const (*key.entry_).value
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) -> *const OpIndex {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: Variable) -> *const OpIndex { &raw const (*key.entry_).value }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) -> *const OpIndex {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_0019) -> *const StoreObservability {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_Type_NoKeyData) -> *const Type {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_ValueNode_ptr_NoKeyData) -> *const *mut ValueNode {
        &raw const (*key.entry_).value
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: Key) -> *const *mut ValueNode { &raw const (*key.entry_).value }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: SnapshotTableKey_ValueType_NoKeyData) -> *const ValueType {
        &raw const (*key.entry_).value
    }
}

impl SnapshotTable_OpIndex_VariableData {
    // Returns the value associated to {key} in its {predecessor_index}th
    // predecessor (where "predecessor" refers to the predecessors that were
    // passed to StartNewSnapshot when creating the current snapshot).
    // This function should only be used if the snapshot was started with a merge
    // function.
    // If {key} wasn't merged but was Set in the current snapshot, then
    // the newly set value will be returned rather than the predecessor value.
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, key: Variable, predecessor_index: i32) -> *const OpIndex {
        if (*key.entry_).merge_offset == Self::kNoMergeOffset {
            return Self::Get(this, key);
        }
        ZoneVector_OpIndex::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn GetPredecessorValue(
        this: *mut Self,
        key: SnapshotTableKey_ValueNode_ptr_NoKeyData,
        predecessor_index: i32,
    ) -> *const *mut ValueNode {
        if (*key.entry_).merge_offset == Self::kNoMergeOffset {
            return Self::Get(this, key);
        }
        ZoneVector_ValueNode_ptr::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn GetPredecessorValue(this: *mut Self, key: Key, predecessor_index: i32) -> *const *mut ValueNode {
        if (*key.entry_).merge_offset == Self::kNoMergeOffset {
            return Self::Get(this, key);
        }
        ZoneVector_ValueNode_ptr::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn GetPredecessorValue(
        this: *mut Self,
        key: SnapshotTableKey_ValueType_NoKeyData,
        predecessor_index: i32,
    ) -> *const ValueType {
        if (*key.entry_).merge_offset == Self::kNoMergeOffset {
            return Self::Get(this, key);
        }
        ZoneVector_ValueType::op_index(
            &raw mut (*this).merge_values_,
            (*key.entry_).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }
}

impl SnapshotTable_bool {
    // {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_bool_NoKeyData, new_value: bool) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_1897a::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_bool_LogEntry { table_entry: key.entry_, old_value: (*key.entry_).value, new_value },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: SnapshotTableKey_const_ValueNode_ptr_NoKeyData,
        new_value: *const ValueNode,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_212ce::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_const_ValueNode_ptr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_MapMaskAndOr_NoKeyData, new_value: MapMaskAndOr) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_fd50b::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_MapMaskAndOr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        new_value: OpIndex,
    ) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_a663a::push_back(
            &raw mut (*this).log_,
            &mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_c03b1::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_OpIndex_VariableData_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        new_value: OpIndex,
    ) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_56f03::push_back(
            &raw mut (*this).log_,
            &mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_0019, new_value: StoreObservability) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_f486b::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_8e6a_LogEntry { table_entry: key.entry_, old_value: (*key.entry_).value, new_value },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_Type_NoKeyData, new_value: Type) -> bool {
        if op_eq(&raw const (*key.entry_).value, &raw const new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_46761::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_Type_LogEntry { table_entry: key.entry_, old_value: (*key.entry_).value, new_value },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        key: SnapshotTableKey_ValueNode_ptr_NoKeyData,
        new_value: *mut ValueNode,
    ) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_6d7c2::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_ValueNode_ptr_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Key, new_value: *mut ValueNode) -> bool {
        if (*key.entry_).value == new_value {
            return false;
        }
        internal_ZoneVector_LogEntry_24ac9::push_back(
            &raw mut (*this).log_,
            &mut FieldValuesTable_LogEntry { table_entry: key.entry_, old_value: (*key.entry_).value, new_value },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_ValueType_NoKeyData, new_value: ValueType) -> bool {
        if (*key.entry_).value.op_eq(new_value) {
            return false;
        }
        internal_ZoneVector_LogEntry_c0bb4::push_back(
            &raw mut (*this).log_,
            &mut SnapshotTable_ValueType_LogEntry {
                table_entry: key.entry_,
                old_value: (*key.entry_).value,
                new_value,
            },
        );
        (*key.entry_).value = new_value;
        true
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_eb3f::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_8367f::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_1897a::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_7a02::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_bool::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_e5b56::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_bool_SnapshotData>());
        SnapshotTable_bool_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_69ce::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_3185c::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_212ce::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_4cd1::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_const_ValueNode_ptr::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_a275e::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_const_ValueNode_ptr_SnapshotData>());
        SnapshotTable_const_ValueNode_ptr_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_1c8e::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_e4855::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_fd50b::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_0286::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_MapMaskAndOr::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_64c37::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_MapMaskAndOr_SnapshotData>());
        SnapshotTable_MapMaskAndOr_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_32bc::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_1a2bc::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_a663a::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_8677::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_OpIndex::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_4be35::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(
            this,
            std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>(),
        );
        turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_4a01::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_62a7e::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_c03b1::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_2125::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_OpIndex::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_37c1f::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>());
        SnapshotTable_OpIndex_VariableData_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_a9d7::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_b5596::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_56f03::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_ae0c::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_OpIndex::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_ec6e5::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(
            this,
            std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>(),
        );
        turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_14d2::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_eb041::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_f486b::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_d6ac::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_StoreObservability::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_43f88::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_8e6a_SnapshotData>());
        SnapshotTable_8e6a_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_83f3::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_4eb4e::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_46761::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_c56a::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_Type::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_9144b::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_Type_SnapshotData>());
        SnapshotTable_Type_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_4e85::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_fc52f::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_6d7c2::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_d679::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_ValueNode_ptr::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_bbcaf::new((*this).zone_);
        (*this).root_snapshot_ =
            Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_ValueNode_ptr_SnapshotData>());
        SnapshotTable_ValueNode_ptr_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_fb3d::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_050a7::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_24ac9::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_5c76::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_ValueNode_ptr::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_1bd21::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<FieldValuesTable_SnapshotData>());
        FieldValuesTable_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).table_ = ZoneDeque_24b1::new((*this).zone_);
        (*this).snapshots_ = internal_ZoneDeque_SnapshotData_cbfbb::new((*this).zone_);
        (*this).log_ = internal_ZoneVector_LogEntry_c0bb4::new((*this).zone_);
        (*this).merging_entries_ = ZoneVector_5647::new((*this).zone_);
        (*this).merge_values_ = ZoneVector_ValueType::new((*this).zone_);
        (*this).path_ = internal_ZoneVector_SnapshotData_ptr_de3f9::new((*this).zone_);
        (*this).root_snapshot_ = Self::NewSnapshot(this, std::ptr::null_mut::<SnapshotTable_ValueType_SnapshotData>());
        SnapshotTable_ValueType_SnapshotData::Seal((*this).root_snapshot_, 0);
        (*this).current_snapshot_ = (*this).root_snapshot_;
    }
}

impl SnapshotTable_bool {
    // The initial value is independent of the snapshot mechanism. Creating a key
    // with a certain initial value later has the same effect as creating the key
    // before all modifications to the table.
    // Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: bool,
    ) -> SnapshotTableKey_bool_NoKeyData {
        SnapshotTableKey_bool_NoKeyData::new(deque_6134::emplace_back_4c76(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_bool_NoKeyData::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: *const ValueNode,
    ) -> SnapshotTableKey_const_ValueNode_ptr_NoKeyData {
        SnapshotTableKey_const_ValueNode_ptr_NoKeyData::new(deque_e3a6::emplace_back_7fee(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: MapMaskAndOr,
    ) -> SnapshotTableKey_MapMaskAndOr_NoKeyData {
        SnapshotTableKey_MapMaskAndOr_NoKeyData::new(deque_d88b::emplace_back_60c9(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_MapMaskAndOr_NoKeyData::new(initial_value, data),
        ))
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
            deque_180c::emplace_back_ee42(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1::new(initial_value, data),
            ),
        )
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(deque_b10c::emplace_back_65eb(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_OpIndex_VariableData::new(initial_value, data),
        ))
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
            deque_d7d8::emplace_back_4ab4(
                &raw mut (*this).table_.base,
                &mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b::new(initial_value, data),
            ),
        )
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: MaybeRedundantStoresKeyData,
        initial_value: StoreObservability,
    ) -> SnapshotTableKey_0019 {
        SnapshotTableKey_0019::new(deque_93ed::emplace_back_0eb3(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_9c35::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: Type,
    ) -> SnapshotTableKey_Type_NoKeyData {
        SnapshotTableKey_Type_NoKeyData::new(deque_d498::emplace_back_00a9(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_Type_NoKeyData::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: *mut ValueNode,
    ) -> SnapshotTableKey_ValueNode_ptr_NoKeyData {
        SnapshotTableKey_ValueNode_ptr_NoKeyData::new_SnapshotTableEntry_ValueNode_ptr_NoKeyData_ref(
            deque_5871::emplace_back_3499(
                &raw mut (*this).table_.base,
                &mut SnapshotTableEntry_ValueNode_ptr_NoKeyData::new(initial_value, data),
            ),
        )
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: ObjectField, initial_value: *mut ValueNode) -> Key {
        Key::new_SnapshotTableEntry_ValueNode_ptr_ObjectField_ref(deque_3aec::emplace_back_e213(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_ValueNode_ptr_ObjectField::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn NewKey_NoKeyData(
        this: *mut Self,
        data: NoKeyData,
        initial_value: ValueType,
    ) -> SnapshotTableKey_ValueType_NoKeyData {
        SnapshotTableKey_ValueType_NoKeyData::new(deque_536b::emplace_back_e1a7(
            &raw mut (*this).table_.base,
            &mut SnapshotTableEntry_ValueType_NoKeyData::new(initial_value, data),
        ))
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: bool) -> SnapshotTableKey_bool_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        initial_value: *const ValueNode,
    ) -> SnapshotTableKey_const_ValueNode_ptr_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: MapMaskAndOr) -> SnapshotTableKey_MapMaskAndOr_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: Type) -> SnapshotTableKey_Type_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: *mut ValueNode) -> SnapshotTableKey_ValueNode_ptr_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, initial_value: ValueType) -> SnapshotTableKey_ValueType_NoKeyData {
        Self::NewKey_NoKeyData(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    // Returns true if {current_snapshot_} is sealed.
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_const_ValueNode_ptr_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_OpIndex_VariableData_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_8e6a_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_Type_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        SnapshotTable_ValueNode_ptr_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn IsSealed(this: *mut Self) -> bool {
        FieldValuesTable_SnapshotData::IsSealed((*this).current_snapshot_)
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_bool_SnapshotData,
    ) -> *mut SnapshotTable_bool_SnapshotData {
        deque_SnapshotData_afd0::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_1897a::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        deque_SnapshotData_7069::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_212ce::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        deque_SnapshotData_a200::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_fd50b::size(&raw const (*this).log_),
        )
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        deque_SnapshotData_c65f::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_a663a::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        deque_SnapshotData_bcc7::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_c03b1::size(&raw const (*this).log_),
        )
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        deque_SnapshotData_50f3::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_56f03::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_8e6a_SnapshotData,
    ) -> *mut SnapshotTable_8e6a_SnapshotData {
        deque_SnapshotData_881b::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_f486b::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_Type_SnapshotData,
    ) -> *mut SnapshotTable_Type_SnapshotData {
        deque_SnapshotData_46ac::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_46761::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        deque_SnapshotData_e104::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_6d7c2::size(&raw const (*this).log_),
        )
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut FieldValuesTable_SnapshotData,
    ) -> *mut FieldValuesTable_SnapshotData {
        deque_SnapshotData_5019::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_24ac9::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn NewSnapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTable_ValueType_SnapshotData,
    ) -> *mut SnapshotTable_ValueType_SnapshotData {
        deque_SnapshotData_be82::emplace_back_SnapshotData_ptr_ref_usize(
            &raw mut (*this).snapshots_.base,
            &raw mut parent,
            &mut internal_ZoneVector_LogEntry_c0bb4::size(&raw const (*this).log_),
        )
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn LogEntries(this: *mut Self, s: *mut SnapshotTable_bool_SnapshotData) -> base_Vector_LogEntry_7f1f9 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_399a2(
            internal_ZoneVector_LogEntry_1897a::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> base_Vector_LogEntry_4080d {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_241d4(
            internal_ZoneVector_LogEntry_212ce::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> base_Vector_LogEntry_77ca8 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_ea7ec(
            internal_ZoneVector_LogEntry_fd50b::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> base_Vector_LogEntry_004ae {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_1bdab(
            internal_ZoneVector_LogEntry_a663a::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> base_Vector_LogEntry_f0939 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7f0b8(
            internal_ZoneVector_LogEntry_c03b1::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> base_Vector_LogEntry_e5094 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_54852(
            internal_ZoneVector_LogEntry_56f03::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn LogEntries(this: *mut Self, s: *mut SnapshotTable_8e6a_SnapshotData) -> base_Vector_LogEntry_7e473 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_d636e(
            internal_ZoneVector_LogEntry_f486b::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn LogEntries(this: *mut Self, s: *mut SnapshotTable_Type_SnapshotData) -> base_Vector_LogEntry_09994 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_55405(
            internal_ZoneVector_LogEntry_46761::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> base_Vector_LogEntry_c2350 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f97dc(
            internal_ZoneVector_LogEntry_6d7c2::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn LogEntries(this: *mut Self, s: *mut FieldValuesTable_SnapshotData) -> base_Vector_LogEntry_bf215 {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7e810(
            internal_ZoneVector_LogEntry_24ac9::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn LogEntries(
        this: *mut Self,
        s: *mut SnapshotTable_ValueType_SnapshotData,
    ) -> base_Vector_LogEntry_1c4ff {
        base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f4797(
            internal_ZoneVector_LogEntry_c0bb4::op_index(&raw mut (*this).log_, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(begin_1, end_1)
        {
            let entry: *const SnapshotTable_bool_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_d0c3c::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_aa854(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6a734 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6a734 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_c191d(begin_1, end_1)
        {
            let entry: *const SnapshotTable_const_ValueNode_ptr_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6a734::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_d7557(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_77b56(begin_1, end_1)
        {
            let entry: *const SnapshotTable_MapMaskAndOr_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_2cbdd::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e2e72(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 = begin_1.op_deref();
            ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_da5d8::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f7f06(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_da5d8::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_92a94(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_da5d8::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9daa1(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f7a26(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_414a4(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_bdcba(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_69fe0(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e464a(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_6596e(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_0e716(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_044ec(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_61047(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e295c(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_fd6a3(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a8e57(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_d810f(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_d9e82(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bb4e(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_1047a(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_bac2f(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_dfdfc(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9af7d(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_87285(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a3600(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_09a42(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_db659(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9e51c(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_15fd0(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_2fcbd(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_63ced(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b6843(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_12f7f(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_85e1b(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(begin_1, end_1)
        {
            let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
            ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_18057(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = begin_1.op_deref();
            ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_a85ba::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_63b69(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_a85ba::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_4b0a6(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(begin_1, end_1)
        {
            let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_a85ba::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_be951(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a(begin_1, end_1)
        {
            let entry: *const SnapshotTable_8e6a_LogEntry = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c::call(
                change_callback,
                SnapshotTableKey_0019::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_562bf::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }

    #[inline]
    pub unsafe fn turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e983e(
        this: *mut Self,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a(begin_1, end_1)
        {
            let entry: *const SnapshotTable_8e6a_LogEntry = begin_1.op_deref();
            turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d::call(
                change_callback,
                SnapshotTableKey_0019::new((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_562bf::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(begin_1, end_1)
        {
            let entry: *const SnapshotTable_Type_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_b48ea::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_51389(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_9e59e = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_9e59e = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_a4c87(begin_1, end_1)
        {
            let entry: *const SnapshotTable_ValueNode_ptr_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_9e59e::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_105bb(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_8ceda = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_8ceda = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_17221(begin_1, end_1)
        {
            let entry: *const FieldValuesTable_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_8ceda::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn RevertCurrentSnapshot_const_NoChangeCallback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::LogEntries(this, (*this).current_snapshot_);
        let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_199a0(log_entries);
        let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_db257 = range_1.begin();
        let end_1: __Cr_reverse_iterator_LogEntry_ptr_db257 = range_1.end();
        while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_ba155(begin_1, end_1)
        {
            let entry: *const SnapshotTable_ValueType_LogEntry = begin_1.op_deref();
            (*(*entry).table_entry).value = (*entry).old_value;
            __Cr_reverse_iterator_LogEntry_ptr_db257::op_inc(&raw mut begin_1);
        }
        (*this).current_snapshot_ = (*(*this).current_snapshot_).parent;
    }
}

impl SnapshotTable_bool {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_bool_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_MapMaskAndOr {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_1fc15(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f8405(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_94497(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e5d0a(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0fbcf(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f30c7(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_3a7f7(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6c4c7(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c484e(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a56e7(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0b01d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_971d3(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4521e(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_89ca0(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c45ad(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_68a5e(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_d1870(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8f871(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_33370(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e3c2d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ac2bf(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_39214(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_70cf3(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_7324e(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_70e4d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0f39c(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_83c13(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_65b1f(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8642b(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0eb1d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a176f(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a6c05(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_b9e68(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8677d(
        this: *mut Self,
        snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda::call(
                change_callback,
                Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_71af8(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_9b1bd(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_d36d3(
        this: *mut Self,
        snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb::call(
                change_callback,
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_8e6a {
    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ef168(
        this: *mut Self,
        snapshot: *mut SnapshotTable_8e6a_SnapshotData,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c::call(
                change_callback,
                SnapshotTableKey_0019::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }

    #[inline]
    pub unsafe fn turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_5e57b(
        this: *mut Self,
        snapshot: *mut SnapshotTable_8e6a_SnapshotData,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d::call(
                change_callback,
                SnapshotTableKey_0019::new((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_Type {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_Type_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_ValueNode_ptr {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut FieldValuesTable_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_ValueType {
    #[inline]
    pub unsafe fn ReplaySnapshot_const_NoChangeCallback(
        this: *mut Self,
        snapshot: *mut SnapshotTable_ValueType_SnapshotData,
        change_callback: *const NoChangeCallback,
    ) {
        let range_1 = Self::LogEntries(this, snapshot);
        for entry in rt::each(range_1.begin(), range_1.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot_ = snapshot;
    }
}

impl SnapshotTable_bool {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_const_ValueNode_ptr {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_MapMaskAndOr {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_OpIndex_VariableData {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_8e6a {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_Type {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_ValueNode_ptr {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl FieldValuesTable {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_ValueType {
    pub const kNoMergeOffset: u32 = u32::MAX;
}

impl SnapshotTable_bool {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_const_ValueNode_ptr {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_MapMaskAndOr {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_OpIndex_VariableData {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_8e6a {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_Type {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_ValueNode_ptr {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl FieldValuesTable {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

impl SnapshotTable_ValueType {
    pub const kNoMergedPredecessor: u32 = u32::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_bool_NoKeyData,
    pub old_value: bool,
    pub new_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_const_ValueNode_ptr_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    pub old_value: *const ValueNode,
    pub new_value: *const ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_MapMaskAndOr_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    pub old_value: MapMaskAndOr,
    pub new_value: MapMaskAndOr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
    pub table_entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    pub old_value: OpIndex,
    pub new_value: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_OpIndex_VariableData_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_OpIndex_VariableData,
    pub old_value: OpIndex,
    pub new_value: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
    pub table_entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    pub old_value: OpIndex,
    pub new_value: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_8e6a_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_9c35,
    pub old_value: StoreObservability,
    pub new_value: StoreObservability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_Type_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_Type_NoKeyData,
    pub old_value: Type,
    pub new_value: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueNode_ptr_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    pub old_value: *mut ValueNode,
    pub new_value: *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTable_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    pub old_value: *mut ValueNode,
    pub new_value: *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueType_LogEntry {
    pub table_entry: *mut SnapshotTableEntry_ValueType_NoKeyData,
    pub old_value: ValueType,
    pub new_value: ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_bool_SnapshotData {
    pub parent: *mut SnapshotTable_bool_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_const_ValueNode_ptr_SnapshotData {
    pub parent: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_MapMaskAndOr_SnapshotData {
    pub parent: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    pub parent: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_OpIndex_VariableData_SnapshotData {
    pub parent: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    pub parent: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_8e6a_SnapshotData {
    pub parent: *mut SnapshotTable_8e6a_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_Type_SnapshotData {
    pub parent: *mut SnapshotTable_Type_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueNode_ptr_SnapshotData {
    pub parent: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTable_SnapshotData {
    pub parent: *mut FieldValuesTable_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable_ValueType_SnapshotData {
    pub parent: *mut SnapshotTable_ValueType_SnapshotData,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
}

impl SnapshotTable_bool_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_const_ValueNode_ptr_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_MapMaskAndOr_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_OpIndex_VariableData_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_8e6a_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_Type_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_ValueNode_ptr_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl FieldValuesTable_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_ValueType_SnapshotData {
    pub const kInvalidOffset: usize = usize::MAX;
}

impl SnapshotTable_bool_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_const_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_MapMaskAndOr_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_OpIndex_VariableData_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_8e6a_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_Type_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl FieldValuesTable_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_ValueType_SnapshotData {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: Self::kInvalidOffset };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }
}

impl SnapshotTable_bool_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_const_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_MapMaskAndOr_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_OpIndex_VariableData_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_8e6a_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_Type_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl FieldValuesTable_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_ValueType_SnapshotData {
    #[inline]
    pub unsafe fn CommonAncestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }
}

impl SnapshotTable_bool_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_const_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_MapMaskAndOr_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_OpIndex_VariableData_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_8e6a_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_Type_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl FieldValuesTable_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_ValueType_SnapshotData {
    #[inline]
    pub unsafe fn Seal(this: *mut Self, end: usize) { (*this).log_end = end; }
}

impl SnapshotTable_const_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl SnapshotTable_OpIndex_VariableData_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl SnapshotTable_8e6a_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl SnapshotTable_Type_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl SnapshotTable_ValueNode_ptr_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl FieldValuesTable_SnapshotData {
    #[inline]
    pub unsafe fn IsSealed(this: *const Self) -> bool { (*this).log_end != Self::kInvalidOffset }
}

impl SnapshotTable_bool {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_bool_NoKeyData,
        value: *const bool,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_bool::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_bool::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_7a02::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_bool::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_bool::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_bool::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_MapMaskAndOr {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        value: *const MapMaskAndOr,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_MapMaskAndOr::size(&raw const (*this).merge_values_)
                    .wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_MapMaskAndOr::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_0286::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_MapMaskAndOr::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_MapMaskAndOr::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_MapMaskAndOr::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        value: *const OpIndex,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_OpIndex::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_OpIndex::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_8677::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_OpIndex::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_OpIndex::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_OpIndex::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_OpIndex_VariableData {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_OpIndex_VariableData,
        value: *const OpIndex,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_OpIndex::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_OpIndex::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_2125::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_OpIndex::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_OpIndex::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_OpIndex::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        value: *const OpIndex,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_OpIndex::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_OpIndex::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_ae0c::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_OpIndex::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_OpIndex::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_OpIndex::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_8e6a {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_9c35,
        value: *const StoreObservability,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_StoreObservability::size(&raw const (*this).merge_values_)
                    .wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_StoreObservability::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_d6ac::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_StoreObservability::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_StoreObservability::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_StoreObservability::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_Type {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_Type_NoKeyData,
        value: *const Type,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_Type::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_Type::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_c56a::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_Type::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_Type::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_Type::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_ValueNode_ptr {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        value: *const *mut ValueNode,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_ValueNode_ptr::size(&raw const (*this).merge_values_)
                    .wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_ValueNode_ptr::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_d679::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_ValueNode_ptr::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_ValueNode_ptr::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_ValueNode_ptr::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl FieldValuesTable {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        value: *const *mut ValueNode,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_ValueNode_ptr::size(&raw const (*this).merge_values_)
                    .wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_ValueNode_ptr::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_5c76::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_ValueNode_ptr::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_ValueNode_ptr::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_ValueNode_ptr::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_ValueType {
    pub unsafe fn RecordMergeValue(
        this: *mut Self,
        entry: *mut SnapshotTableEntry_ValueType_NoKeyData,
        value: *const ValueType,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == Self::kNoMergeOffset {
            let _cmp = CmpLEImpl_usize_u32(
                ZoneVector_ValueType::size(&raw const (*this).merge_values_).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector_ValueType::size(&raw const (*this).merge_values_) as u32;
            ZoneVector_5647::push_back(&raw mut (*this).merging_entries_, &mut { entry });
            ZoneVector_ValueType::insert(
                &raw mut (*this).merge_values_,
                ZoneVector_ValueType::end(&raw mut (*this).merge_values_),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector_ValueType::op_index(
            &raw mut (*this).merge_values_,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable_bool {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_bool_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_bool_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_16db9 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_bool_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_bool_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_e5b56::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_e5b56::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_d2113(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 = range_2.end();
        while op_ne_0734(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_bool_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_const_ValueNode_ptr {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_08047,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_const_ValueNode_ptr_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_08047 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_const_ValueNode_ptr_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_const_ValueNode_ptr_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_a275e::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_a275e::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_e4432(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 = range_2.end();
        while op_ne_5c5d(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_MapMaskAndOr {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_MapMaskAndOr_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_413f4 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_MapMaskAndOr_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_MapMaskAndOr_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_64c37::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_64c37::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_c2c88(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 = range_2.end();
        while op_ne_0986(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_MapMaskAndOr_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_b59d7(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_e95c6 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e2e72(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_4be35::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_4be35::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_62dd5(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.end();
        while op_ne_bb2e(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_1fc15(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_8eeef(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_e95c6 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f7f06(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_4be35::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_4be35::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_62dd5(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.end();
        while op_ne_bb2e(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f8405(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_9fa89(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_e95c6 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_92a94(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_4be35::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_4be35::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_62dd5(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d = range_2.end();
        while op_ne_bb2e(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_94497(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_OpIndex_VariableData {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f91c1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9daa1(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e5d0a(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_94fba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_f7a26(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0fbcf(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_dff91(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_414a4(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_f30c7(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_30d2a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_bdcba(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_3a7f7(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_57036(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_69fe0(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_6c4c7(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3c9dd(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e464a(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c484e(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b13(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_6596e(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a56e7(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f3caf(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_0e716(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0b01d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0e459(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_044ec(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_971d3(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_cae72(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_61047(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_4521e(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_c71e6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e295c(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_89ca0(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_171fb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_fd6a3(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_c45ad(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_64d7c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a8e57(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_68a5e(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_881f8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_d810f(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_d1870(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5cac2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_d9e82(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8f871(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_1870a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_5bb4e(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_33370(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_2dd16(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_1047a(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_e3c2d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5ad94(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_bac2f(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ac2bf(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_28837(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_dfdfc(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_39214(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0cb4d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9af7d(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_70cf3(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_44e15(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_87285(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_7324e(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_18836(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_a3600(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_70e4d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_579d1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_09a42(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0f39c(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f009f(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_db659(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_83c13(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3d727(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_9e51c(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_65b1f(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_f6bb6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_15fd0(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8642b(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_0f411(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_2fcbd(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_0eb1d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_16eb0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_63ced(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a176f(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_39289(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_b6843(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_a6c05(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_3a7ee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_12f7f(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_b9e68(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_76140(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_d349a = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor =
                    SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_OpIndex_VariableData_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_85e1b(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_37c1f::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_37c1f::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 = range_2.end();
        while op_ne_5d13(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_8677d(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_23b60(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_c0b00 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_18057(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_ec6e5::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_ec6e5::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_8236d(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.end();
        while op_ne_31a8(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_71af8(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_11a29(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_c0b00 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_63b69(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_ec6e5::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_ec6e5::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_8236d(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.end();
        while op_ne_31a8(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_9b1bd(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_a1718(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        let mut common_ancestor = std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_c0b00 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
                    common_ancestor,
                    s.data_,
                );
            }
        }
        let go_back_to = turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db::CommonAncestor(
            common_ancestor,
            (*this).current_snapshot_,
        );
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_4b0a6(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_ec6e5::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_ec6e5::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_8236d(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = range_2.end();
        while op_ne_31a8(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_d36d3(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db =
            Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_8e6a {
    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_5671d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) -> *mut SnapshotTable_8e6a_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_8e6a_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_7996d = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_8e6a_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_8e6a_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_be951(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_43f88::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_43f88::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_32b3d(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 = range_2.end();
        while op_ne_12c8(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_ef168(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_8e6a_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }

    pub unsafe fn turboshaft_MoveToNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_428_8961e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) -> *mut SnapshotTable_8e6a_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_8e6a_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_7996d = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_8e6a_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_8e6a_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::turboshaft_RevertCurrentSnapshot_const_Lambda_Lambda_ref_300_e983e(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_43f88::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_43f88::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_32b3d(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 = range_2.end();
        while op_ne_12c8(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::turboshaft_ReplaySnapshot_const_Lambda_SnapshotData_ptr_Lambda_ref_314_5e57b(
                this,
                s,
                change_callback,
            );
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_8e6a_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_Type {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_Type_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_Type_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_dcefe = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_Type_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = SnapshotTable_Type_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_9144b::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_9144b::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_7513a(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea = range_2.end();
        while op_ne_48ea(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_Type_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_ValueNode_ptr {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_ValueNode_ptr_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_f9634 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_ValueNode_ptr_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_ValueNode_ptr_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_bbcaf::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_bbcaf::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_73378(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de = range_2.end();
        while op_ne_7f70(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_ValueNode_ptr_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl FieldValuesTable {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        change_callback: *const NoChangeCallback,
    ) -> *mut FieldValuesTable_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<FieldValuesTable_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_df2df = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = FieldValuesTable_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to = FieldValuesTable_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_1bd21::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_1bd21::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_09425(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 = range_2.end();
        while op_ne_242d(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut FieldValuesTable_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_ValueType {
    pub unsafe fn MoveToNewSnapshot_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTable_ValueType_SnapshotData {
        let mut common_ancestor = std::ptr::null_mut::<SnapshotTable_ValueType_SnapshotData>();
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot_;
        } else {
            common_ancestor = (*predecessors.front()).data_;
            let range_1: base_Vector_const_Snapshot_215e4 = predecessors.SubVectorFrom(1);
            for s in rt::values(range_1.begin(), range_1.end()) {
                common_ancestor = SnapshotTable_ValueType_SnapshotData::CommonAncestor(common_ancestor, s.data_);
            }
        }
        let go_back_to =
            SnapshotTable_ValueType_SnapshotData::CommonAncestor(common_ancestor, (*this).current_snapshot_);
        while (*this).current_snapshot_ != go_back_to {
            Self::RevertCurrentSnapshot_const_NoChangeCallback(this, change_callback);
        }
        // Replay to common_ancestor.
        internal_ZoneVector_SnapshotData_ptr_de3f9::clear(&raw mut (*this).path_);
        let mut s = common_ancestor;
        while s != go_back_to {
            internal_ZoneVector_SnapshotData_ptr_de3f9::push_back(&raw mut (*this).path_, &raw const s);
            s = (*s).parent;
        }
        let range_2 =
            base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_dc0d7(&raw mut (*this).path_);
        let mut begin_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 = range_2.begin();
        let end_2: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 = range_2.end();
        while op_ne_f294(begin_2, end_2) {
            let mut s = *begin_2.op_deref();
            Self::ReplaySnapshot_const_NoChangeCallback(this, s, change_callback);
            __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9::op_inc(&raw mut begin_2);
        }
        let new_snapshot: *mut SnapshotTable_ValueType_SnapshotData = Self::NewSnapshot(this, common_ancestor);
        (*this).current_snapshot_ = new_snapshot;
        new_snapshot
    }
}

impl SnapshotTable_bool {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_fd03d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_d0c3c::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_7a02::begin(&raw mut (*this).merging_entries_),
            ZoneVector_7a02::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_807::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_ee6f1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_d0c3c::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_7a02::begin(&raw mut (*this).merging_entries_),
            ZoneVector_7a02::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_807::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b12d9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_d0c3c::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_7a02::begin(&raw mut (*this).merging_entries_),
            ZoneVector_7a02::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_672::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_314bc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_16db9,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_d0c3c = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_bool_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_d0c3c::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_7a02::begin(&raw mut (*this).merging_entries_),
            ZoneVector_7a02::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_bool_NoKeyData::new(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_672::call(
                merge_fun,
                key,
                VectorOf_const_bool(
                    ZoneVector_bool::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl SnapshotTable_MapMaskAndOr {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_b4930(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_d7557(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_77b56(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_MapMaskAndOr_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_2cbdd::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_0286::begin(&raw mut (*this).merging_entries_),
            ZoneVector_0286::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_MapMaskAndOr_NoKeyData::new(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_821::call(
                merge_fun,
                key,
                VectorOf_const_MapMaskAndOr(
                    ZoneVector_MapMaskAndOr::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_637ea(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_413f4,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_d7557(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_2cbdd = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_77b56(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_MapMaskAndOr_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_2cbdd::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_0286::begin(&raw mut (*this).merging_entries_),
            ZoneVector_0286::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_MapMaskAndOr_NoKeyData::new(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_821::call(
                merge_fun,
                key,
                VectorOf_const_MapMaskAndOr(
                    ZoneVector_MapMaskAndOr::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8e663(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(
                    begin_1, end_1,
                ) {
                    let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_da5d8::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_8677::begin(&raw mut (*this).merging_entries_),
            ZoneVector_8677::end(&raw mut (*this).merging_entries_),
        ) {
            let key =
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_efc83(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_da5d8 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(
                    begin_1, end_1,
                ) {
                    let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_da5d8::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_8677::begin(&raw mut (*this).merging_entries_),
            ZoneVector_8677::end(&raw mut (*this).merging_entries_),
        ) {
            let key =
                turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new_SnapshotTableEntry_OpIndex_KeyData_ref(entry);
            let value = LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl SnapshotTable_OpIndex_VariableData {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1b88d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_572b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_572b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e9668(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_e806_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a55c2(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_2da5_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_cf397(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9f3b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_9f3b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_1cc32(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c558_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_c558_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a221a(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_96cb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_96cb_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c7476(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e5dd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_e5dd_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_324ec(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1f75_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_1f75_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_33e73(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_6376_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_18b07(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b19b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_b19b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_635f8(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdbf_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_fdbf_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_ead1e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_3786_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_3786_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_c485b(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_71aa_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2da70(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c1ac_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_c1ac_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_391f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_072c_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_072c_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_572ba(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_78fd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_78fd_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_3554d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8b38_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_8b38_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_09906(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_17bd_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a22d5(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_5b8f_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_5b8f_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_5122d(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0ec2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_0ec2_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_9125e(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_506b_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_506b_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_814b3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_f019_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_f019_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2fbe6(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_60fb_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7e9ee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_554e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_554e_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f9cbc(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdf2_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_fdf2_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_7d502(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7ccb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_7ccb_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_e1e23(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2ee4_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_2ee4_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_2854c(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_32cb_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_32cb_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_faefb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7d8e_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_7d8e_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_8cb75(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
        change_callback: *const ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_6c167 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_OpIndex_VariableData_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_6c167::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_2125::begin(&raw mut (*this).merging_entries_),
            ZoneVector_2125::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Variable::new_SnapshotTableEntry_OpIndex_VariableData_ref(entry);
            let value = VariableReducer_44b5_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl turboshaft_SnapshotTable_OpIndex_KeyData_219c9 {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_948f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(
                    begin_1, end_1,
                ) {
                    let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_a85ba::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_ae0c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_ae0c::end(&raw mut (*this).merging_entries_),
        ) {
            let key =
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_97ca9(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_a85ba = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(
                    begin_1, end_1,
                ) {
                    let entry: *const turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_a85ba::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_ae0c::begin(&raw mut (*this).merging_entries_),
            ZoneVector_ae0c::end(&raw mut (*this).merging_entries_),
        ) {
            let key =
                turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new_SnapshotTableEntry_OpIndex_KeyData_ref(entry);
            let value = WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691::call(
                merge_fun,
                key,
                VectorOf_const_OpIndex(
                    ZoneVector_OpIndex::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl SnapshotTable_8e6a {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_a19ae(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_8e6a_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_562bf::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_d6ac::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d6ac::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_0019::new(entry);
            let value = MaybeRedundantStoresTable_BeginBlock_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_StoreObservability(
                    ZoneVector_StoreObservability::op_index(
                        &raw mut (*this).merge_values_,
                        (*entry).merge_offset as usize,
                    ),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_469_f67f0(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
        change_callback: *const turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_562bf = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_8e6a_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_562bf::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_d6ac::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d6ac::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_0019::new(entry);
            let value = MaybeRedundantStoresTable_Seal_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_StoreObservability(
                    ZoneVector_StoreObservability::op_index(
                        &raw mut (*this).merge_values_,
                        (*entry).merge_offset as usize,
                    ),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::Set(this, key, value) {
                turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl SnapshotTable_Type {
    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_179f3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_0_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_Type_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_b48ea::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_c56a::begin(&raw mut (*this).merging_entries_),
            ZoneVector_c56a::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new(entry);
            let value = TypeInferenceAnalysis_ProcessBlock_0_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_Type(
                    ZoneVector_Type::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_635e1(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceAnalysis_ProcessBlock_1_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_Type_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_b48ea::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_c56a::begin(&raw mut (*this).merging_entries_),
            ZoneVector_c56a::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new(entry);
            let value = TypeInferenceAnalysis_ProcessBlock_1_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_Type(
                    ZoneVector_Type::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_d02ef(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_5838_Bind_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_Type_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_b48ea::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_c56a::begin(&raw mut (*this).merging_entries_),
            ZoneVector_c56a::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new(entry);
            let value = TypeInferenceReducer_5838_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_Type(
                    ZoneVector_Type::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }

    pub unsafe fn turboshaft_MergePredecessors_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_e6798(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_dcefe,
        merge_fun: *const TypeInferenceReducer_7c92_Bind_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_b48ea = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_Type_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_b48ea::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_c56a::begin(&raw mut (*this).merging_entries_),
            ZoneVector_c56a::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_Type_NoKeyData::new(entry);
            let value = TypeInferenceReducer_7c92_Bind_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_Type(
                    ZoneVector_Type::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl SnapshotTable_ValueNode_ptr {
    pub unsafe fn MergePredecessors_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_f9634,
        merge_fun: *const MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_51389(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_9e59e = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_9e59e = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_a4c87(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_ValueNode_ptr_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_9e59e::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_d679::begin(&raw mut (*this).merging_entries_),
            ZoneVector_d679::end(&raw mut (*this).merging_entries_),
        ) {
            let key =
                SnapshotTableKey_ValueNode_ptr_NoKeyData::new_SnapshotTableEntry_ValueNode_ptr_NoKeyData_ref(entry);
            let value = MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829::call(
                merge_fun,
                key,
                VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr(
                    ZoneVector_ValueNode_ptr::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl FieldValuesTable {
    pub unsafe fn MergePredecessors_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_df2df,
        merge_fun: *const FieldValuesTracker_CreateSnapshotFor_Lambda_1033,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_105bb(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_8ceda = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_8ceda = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_17221(
                    begin_1, end_1,
                ) {
                    let entry: *const FieldValuesTable_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_8ceda::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_5c76::begin(&raw mut (*this).merging_entries_),
            ZoneVector_5c76::end(&raw mut (*this).merging_entries_),
        ) {
            let key = Key::new_SnapshotTableEntry_ValueNode_ptr_ObjectField_ref(entry);
            let value = FieldValuesTracker_CreateSnapshotFor_Lambda_1033::call(
                merge_fun,
                key,
                VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr(
                    ZoneVector_ValueNode_ptr::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

impl SnapshotTable_ValueType {
    pub unsafe fn MergePredecessors_Lambda_NoChangeCallback(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        merge_fun: *const WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = CmpLEImpl_usize_u32(predecessors.size(), u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        let common_ancestor = (*(*this).current_snapshot_).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.op_index(i as usize)).data_;
            while predecessor != common_ancestor {
                let log_entries = Self::LogEntries(this, predecessor);
                let range_1 = base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_199a0(log_entries);
                let mut begin_1: __Cr_reverse_iterator_LogEntry_ptr_db257 = range_1.begin();
                let end_1: __Cr_reverse_iterator_LogEntry_ptr_db257 = range_1.end();
                while __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_ba155(
                    begin_1, end_1,
                ) {
                    let entry: *const SnapshotTable_ValueType_LogEntry = begin_1.op_deref();
                    Self::RecordMergeValue(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    __Cr_reverse_iterator_LogEntry_ptr_db257::op_inc(&raw mut begin_1);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector_5647::begin(&raw mut (*this).merging_entries_),
            ZoneVector_5647::end(&raw mut (*this).merging_entries_),
        ) {
            let key = SnapshotTableKey_ValueType_NoKeyData::new(entry);
            let value = WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda::call(
                merge_fun,
                key,
                VectorOf_const_ValueType(
                    ZoneVector_ValueType::op_index(&raw mut (*this).merge_values_, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            if Self::Set(this, key, value) {}
        }
    }
}

// ChangeTrackingSnapshotTable extends SnapshotTable by automatically invoking
// OnNewKey and OnValueChange on the subclass whenever the table state changes.
// This makes it easy to maintain consistent additional tables for faster lookup
// of the state of the snapshot table, similar to how secondary indices can
// speed-up lookups in database tables.
// For example usage, see TEST_F(SnapshotTableTest, ChangeTrackingSnapshotTable)
// in test/unittests/compiler/turboshaft/snapshot-table-unittest.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_eb02 {
    pub base: SnapshotTable_8e6a,
}

impl ChangeTrackingSnapshotTable_eb02 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_8e6a::ctor(this as *mut SnapshotTable_8e6a, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotTable_8e6a::dtor(this as *mut SnapshotTable_8e6a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_24f2 {
    pub base: turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::ctor(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            p1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::dtor(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_2643 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_2643 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_4a28 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ad6a {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_db39 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_db39 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_cca1 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ec9e {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_801d {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_801d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_8d08 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a88b {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_2a62 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_76bf {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_da33 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_da33 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_688f {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_688f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_0662 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_0662 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_35ce {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bacf {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_4206 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_4206 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_937e {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_937e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ca29 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_9f26 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_b62e {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bf93 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_bf93 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a790 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_a790 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_f16b {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_23fe {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_88c8 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_88c8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_7b85 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_c906 {
    pub base: SnapshotTable_OpIndex_VariableData,
}

impl ChangeTrackingSnapshotTable_VariableTable_c906 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        SnapshotTable_OpIndex_VariableData::ctor(this as *mut SnapshotTable_OpIndex_VariableData, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SnapshotTable_OpIndex_VariableData::dtor(this as *mut SnapshotTable_OpIndex_VariableData);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_cc27 {
    pub base: turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Zone) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::ctor(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            p1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::dtor(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
        );
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_68b41(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, &ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_30d89(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, &ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_152_79ca5(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, &ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_cc27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_bacf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_24f2,
}

impl ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        MemoryContentTable::OnValueChange((*this).this_ as *mut MemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_8b38_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_8b38_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::OnValueChange((*this).this_ as *mut WasmMemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn StartNewSnapshot_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_0004d,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_6dc1e(predecessors),
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn StartNewSnapshot_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_cb2d3,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_86f20(predecessors),
        );
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn StartNewSnapshot_initializer_list_Snapshot(
        this: *mut Self,
        predecessors: std__initializer_list_Snapshot_25195,
    ) {
        Self::StartNewSnapshot_Vector_const_Snapshot(
            this,
            base_VectorOf_Snapshot_initializer_list_Snapshot_265_9e729(predecessors),
        );
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn StartNewSnapshot(this: *mut Self, parent: turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086) {
        Self::StartNewSnapshot_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_0004d {
                __begin_: &[parent] as *const [turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086; 1]
                    as *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
                __size_: 1,
            },
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn StartNewSnapshot(this: *mut Self, parent: SnapshotTable_OpIndex_VariableData_Snapshot) {
        Self::StartNewSnapshot_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_cb2d3 {
                __begin_: &[parent] as *const [SnapshotTable_OpIndex_VariableData_Snapshot; 1]
                    as *const SnapshotTable_OpIndex_VariableData_Snapshot,
                __size_: 1,
            },
        );
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn StartNewSnapshot(this: *mut Self, parent: turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172) {
        Self::StartNewSnapshot_initializer_list_Snapshot(
            this,
            std__initializer_list_Snapshot_25195 {
                __begin_: &[parent] as *const [turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172; 1]
                    as *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
                __size_: 1,
            },
        );
    }
}

impl ChangeTrackingSnapshotTable_eb02 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_241bb(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_BeginBlock_Lambda,
    ) {
        SnapshotTable_8e6a::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_325f6(this as *mut SnapshotTable_8e6a, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c { this_: this });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_7e680(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_7996d,
        merge_fun: *const MaybeRedundantStoresTable_Seal_Lambda,
    ) {
        SnapshotTable_8e6a::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_f08cc(this as *mut SnapshotTable_8e6a, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a9aee(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_1_Lambda_847,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c1832(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37 { this_: this });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_a85c3(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_e95c6,
        merge_fun: *const LateLoadEliminationAnalyzer_BeginBlock_0_Lambda_847,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_40ce8(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82 { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2643 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_9f3b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_30bcd(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_78fd_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a4719(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_17bd_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_3a01e(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_db39 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c558_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_18fab(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_1f75_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e84d9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_3786_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d97f1(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2ee4_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e66b2(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_801d {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdf2_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b5a9f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_5b8f_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e8ff7(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_0ec2_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_389db(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_60fb_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_e9e7a(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_2da5_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7c5cb(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_da33 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_6376_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_ab33b(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_688f {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_96cb_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a6142(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0662 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7d8e_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a199f(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_072c_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5a1e1(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_8b38_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_280ff(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4206 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_fdbf_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_b8241(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_937e {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e806_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_9e756(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_506b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_223ed(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_f019_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c6c6d(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_44b5_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_c28f6(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bf93 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_32cb_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5ffc1(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_572b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_6d7c9(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a790 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_554e_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_12847(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_e5dd_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_5d4e5(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_71aa_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_0d8a4(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_88c8 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_7ccb_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_a5db7(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_c1ac_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_eb424(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_c906 {
    #[inline]
    pub unsafe fn StartNewSnapshot_Lambda(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_d349a,
        merge_fun: *const VariableReducer_b19b_Bind_Lambda,
    ) {
        SnapshotTable_OpIndex_VariableData::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_22c67(this as *mut SnapshotTable_OpIndex_VariableData, predecessors, merge_fun, &ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda { this_: this });
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_d8db4(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_1_Lambda_691,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_7a411(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb { this_: this });
    }

    #[inline]
    pub unsafe fn turboshaft_StartNewSnapshot_Lambda_Vector_const_Snapshot_Lambda_ref_538_bbd89(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_c0b00,
        merge_fun: *const WasmLoadEliminationAnalyzer_BeginBlock_0_Lambda_691,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::turboshaft_StartNewSnapshot_Lambda_Lambda_Vector_const_Snapshot_Lambda_ref_Lambda_ref_177_d08ff(this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9, predecessors, merge_fun, &turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_c906,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_a790,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f {
    pub this_: *mut ChangeTrackingSnapshotTable_cc27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb {
    pub this_: *mut ChangeTrackingSnapshotTable_cc27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_0ed4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_d2b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_88c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_76bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_2a62,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_9f26,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_35ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_688f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_bacf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_23fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_ec9e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_ca29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_bf93,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_da33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_2643,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_7b85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_937e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_0662,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_f16b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_a88b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_8d08,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_b62e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_801d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_4a28,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_4206,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_cca1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82 {
    pub this_: *mut ChangeTrackingSnapshotTable_24f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37 {
    pub this_: *mut ChangeTrackingSnapshotTable_24f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_db39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda {
    pub this_: *mut ChangeTrackingSnapshotTable_VariableTable_ad6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c {
    pub this_: *mut ChangeTrackingSnapshotTable_eb02,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d {
    pub this_: *mut ChangeTrackingSnapshotTable_eb02,
}

impl turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_9f39c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_0019,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        MaybeRedundantStoresTable::OnValueChange(
            (*this).this_ as *mut MaybeRedundantStoresTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_eb02_StartNewSnapshot_Lambda_Lambda_544_8d13d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_0019,
        old_value: StoreObservability,
        new_value: StoreObservability,
    ) {
        MaybeRedundantStoresTable::OnValueChange(
            (*this).this_ as *mut MaybeRedundantStoresTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_bea82 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        MemoryContentTable::OnValueChange((*this).this_ as *mut MemoryContentTable, key, old_value, new_value);
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_24f2_StartNewSnapshot_Lambda_Lambda_544_f2d37 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        MemoryContentTable::OnValueChange((*this).this_ as *mut MemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2643_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_9f3b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_9f3b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_78fd_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_78fd_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_17bd_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_17bd_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_db39_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_c558_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_c558_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_1f75_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_1f75_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_3786_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_3786_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_2ee4_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_2ee4_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_801d_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_fdf2_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_fdf2_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_5b8f_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_5b8f_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_0ec2_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_0ec2_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_60fb_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_60fb_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_2da5_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_2da5_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_da33_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_6376_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_6376_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_688f_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_96cb_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_96cb_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0662_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_7d8e_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_7d8e_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_072c_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_072c_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_8b38_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_8b38_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4206_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_fdbf_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_fdbf_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_937e_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_e806_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_e806_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_506b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_506b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_f019_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_f019_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_44b5_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_44b5_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bf93_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_32cb_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_32cb_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_572b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_572b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a790_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_554e_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_554e_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_e5dd_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_e5dd_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_71aa_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_71aa_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_88c8_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_7ccb_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_7ccb_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_c1ac_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_c1ac_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_c906_StartNewSnapshot_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: Variable, old_value: OpIndex, new_value: OpIndex) {
        VariableReducer_b19b_VariableTable::OnValueChange(
            (*this).this_ as *mut VariableReducer_b19b_VariableTable,
            key,
            old_value,
            new_value,
        );
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_82d4f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::OnValueChange((*this).this_ as *mut WasmMemoryContentTable, key, old_value, new_value);
    }
}

impl turboshaft_ChangeTrackingSnapshotTable_cc27_StartNewSnapshot_Lambda_Lambda_544_50adb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        old_value: OpIndex,
        new_value: OpIndex,
    ) {
        WasmMemoryContentTable::OnValueChange((*this).this_ as *mut WasmMemoryContentTable, key, old_value, new_value);
    }
}

impl ChangeTrackingSnapshotTable_eb02 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: SnapshotTableKey_0019, new_value: StoreObservability) {
        let old_value = *SnapshotTable_8e6a::Get(this as *const SnapshotTable_8e6a, key);
        if SnapshotTable_8e6a::Set(this as *mut SnapshotTable_8e6a, key, new_value) {
            MaybeRedundantStoresTable::OnValueChange(
                this as *mut MaybeRedundantStoresTable,
                key,
                old_value,
                *SnapshotTable_8e6a::Get(this as *const SnapshotTable_8e6a, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, new_value: OpIndex) {
        let old_value = *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Get(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            key,
        );
        if turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            key,
            new_value,
        ) {
            MemoryContentTable::OnValueChange(
                this as *mut MemoryContentTable,
                key,
                old_value,
                *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Get(
                    this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
                    key,
                ),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2643 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_9f3b_VariableTable::OnValueChange(
                this as *mut VariableReducer_9f3b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_78fd_VariableTable::OnValueChange(
                this as *mut VariableReducer_78fd_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_17bd_VariableTable::OnValueChange(
                this as *mut VariableReducer_17bd_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_db39 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_c558_VariableTable::OnValueChange(
                this as *mut VariableReducer_c558_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_1f75_VariableTable::OnValueChange(
                this as *mut VariableReducer_1f75_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_3786_VariableTable::OnValueChange(
                this as *mut VariableReducer_3786_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_2ee4_VariableTable::OnValueChange(
                this as *mut VariableReducer_2ee4_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_801d {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_fdf2_VariableTable::OnValueChange(
                this as *mut VariableReducer_fdf2_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_5b8f_VariableTable::OnValueChange(
                this as *mut VariableReducer_5b8f_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_0ec2_VariableTable::OnValueChange(
                this as *mut VariableReducer_0ec2_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_60fb_VariableTable::OnValueChange(
                this as *mut VariableReducer_60fb_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_2da5_VariableTable::OnValueChange(
                this as *mut VariableReducer_2da5_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_da33 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_6376_VariableTable::OnValueChange(
                this as *mut VariableReducer_6376_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_688f {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_96cb_VariableTable::OnValueChange(
                this as *mut VariableReducer_96cb_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0662 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_7d8e_VariableTable::OnValueChange(
                this as *mut VariableReducer_7d8e_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_072c_VariableTable::OnValueChange(
                this as *mut VariableReducer_072c_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_8b38_VariableTable::OnValueChange(
                this as *mut VariableReducer_8b38_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4206 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_fdbf_VariableTable::OnValueChange(
                this as *mut VariableReducer_fdbf_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_937e {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_e806_VariableTable::OnValueChange(
                this as *mut VariableReducer_e806_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_506b_VariableTable::OnValueChange(
                this as *mut VariableReducer_506b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_f019_VariableTable::OnValueChange(
                this as *mut VariableReducer_f019_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_44b5_VariableTable::OnValueChange(
                this as *mut VariableReducer_44b5_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bf93 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_32cb_VariableTable::OnValueChange(
                this as *mut VariableReducer_32cb_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_572b_VariableTable::OnValueChange(
                this as *mut VariableReducer_572b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a790 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_554e_VariableTable::OnValueChange(
                this as *mut VariableReducer_554e_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_e5dd_VariableTable::OnValueChange(
                this as *mut VariableReducer_e5dd_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_71aa_VariableTable::OnValueChange(
                this as *mut VariableReducer_71aa_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_88c8 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_7ccb_VariableTable::OnValueChange(
                this as *mut VariableReducer_7ccb_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_c1ac_VariableTable::OnValueChange(
                this as *mut VariableReducer_c1ac_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_c906 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: Variable, new_value: OpIndex) {
        let old_value =
            *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key);
        if SnapshotTable_OpIndex_VariableData::Set(this as *mut SnapshotTable_OpIndex_VariableData, key, new_value) {
            VariableReducer_b19b_VariableTable::OnValueChange(
                this as *mut VariableReducer_b19b_VariableTable,
                key,
                old_value,
                *SnapshotTable_OpIndex_VariableData::Get(this as *const SnapshotTable_OpIndex_VariableData, key),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, new_value: OpIndex) {
        let old_value = *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Get(
            this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            key,
        );
        if turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            key,
            new_value,
        ) {
            WasmMemoryContentTable::OnValueChange(
                this as *mut WasmMemoryContentTable,
                key,
                old_value,
                *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Get(
                    this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
                    key,
                ),
            );
        }
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn SetNoNotify(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        new_value: OpIndex,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            key,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn SetNoNotify(
        this: *mut Self,
        key: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        new_value: OpIndex,
    ) {
        turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Set(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            key,
            new_value,
        );
    }
}

impl ChangeTrackingSnapshotTable_eb02 {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: MaybeRedundantStoresKeyData,
        initial_value: StoreObservability,
    ) -> SnapshotTableKey_0019 {
        let key = SnapshotTable_8e6a::NewKey(this as *mut SnapshotTable_8e6a, data, initial_value);
        key
    }
}

impl ChangeTrackingSnapshotTable_24f2 {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 {
        let key = turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::NewKey(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
            data,
            initial_value,
        );
        MemoryContentTable::OnNewKey(
            this as *mut MemoryContentTable,
            key,
            *turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b::Get(
                this as *const turboshaft_SnapshotTable_OpIndex_KeyData_c8e9b,
                key,
            ),
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2643 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4a28 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ad6a {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_db39 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_cca1 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ec9e {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0ed4 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_801d {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_8d08 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a88b {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_2a62 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_76bf {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_da33 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_688f {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_0662 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_35ce {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_bacf {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_4206 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_937e {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_ca29 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_9f26 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_b62e {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_d2b5 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_a790 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_f16b {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_23fe {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_88c8 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_7b85 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_VariableTable_c906 {
    #[inline]
    pub unsafe fn NewKey(this: *mut Self, data: VariableData, initial_value: OpIndex) -> Variable {
        let key = SnapshotTable_OpIndex_VariableData::NewKey(
            this as *mut SnapshotTable_OpIndex_VariableData,
            data,
            initial_value,
        );
        key
    }
}

impl ChangeTrackingSnapshotTable_cc27 {
    #[inline]
    pub unsafe fn NewKey(
        this: *mut Self,
        data: crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
        initial_value: OpIndex,
    ) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 {
        let key = turboshaft_SnapshotTable_OpIndex_KeyData_219c9::NewKey(
            this as *mut turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
            data,
            initial_value,
        );
        WasmMemoryContentTable::OnNewKey(
            this as *mut WasmMemoryContentTable,
            key,
            *turboshaft_SnapshotTable_OpIndex_KeyData_219c9::Get(
                this as *const turboshaft_SnapshotTable_OpIndex_KeyData_219c9,
                key,
            ),
        );
        key
    }
}
