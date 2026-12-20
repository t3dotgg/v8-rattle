//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_0d1d, _AllocatorDestroyRangeReverse_0e3e, _AllocatorDestroyRangeReverse_1254,
    _AllocatorDestroyRangeReverse_13b5, _AllocatorDestroyRangeReverse_1f3a, _AllocatorDestroyRangeReverse_25e3,
    _AllocatorDestroyRangeReverse_28cc, _AllocatorDestroyRangeReverse_2a0f, _AllocatorDestroyRangeReverse_2c07,
    _AllocatorDestroyRangeReverse_2fbb, _AllocatorDestroyRangeReverse_3032, _AllocatorDestroyRangeReverse_3108,
    _AllocatorDestroyRangeReverse_3624, _AllocatorDestroyRangeReverse_362c, _AllocatorDestroyRangeReverse_3b88,
    _AllocatorDestroyRangeReverse_3f28, _AllocatorDestroyRangeReverse_41dc, _AllocatorDestroyRangeReverse_42b3,
    _AllocatorDestroyRangeReverse_44dd, _AllocatorDestroyRangeReverse_54c5, _AllocatorDestroyRangeReverse_5547,
    _AllocatorDestroyRangeReverse_5dbb, _AllocatorDestroyRangeReverse_62fe, _AllocatorDestroyRangeReverse_6399,
    _AllocatorDestroyRangeReverse_6a84, _AllocatorDestroyRangeReverse_70a9, _AllocatorDestroyRangeReverse_734f,
    _AllocatorDestroyRangeReverse_7606, _AllocatorDestroyRangeReverse_767f, _AllocatorDestroyRangeReverse_7c97,
    _AllocatorDestroyRangeReverse_8016, _AllocatorDestroyRangeReverse_8336, _AllocatorDestroyRangeReverse_84db,
    _AllocatorDestroyRangeReverse_8871, _AllocatorDestroyRangeReverse_906b, _AllocatorDestroyRangeReverse_939f,
    _AllocatorDestroyRangeReverse_9405, _AllocatorDestroyRangeReverse_96f7, _AllocatorDestroyRangeReverse_98d5,
    _AllocatorDestroyRangeReverse_9ea0, _AllocatorDestroyRangeReverse_a3b7, _AllocatorDestroyRangeReverse_a5f8,
    _AllocatorDestroyRangeReverse_a9c7, _AllocatorDestroyRangeReverse_ae76, _AllocatorDestroyRangeReverse_aee9,
    _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr, _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr,
    _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr,
    _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr, _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr,
    _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr, _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr,
    _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr, _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr,
    _AllocatorDestroyRangeReverse_b2be, _AllocatorDestroyRangeReverse_b4e1, _AllocatorDestroyRangeReverse_b52f,
    _AllocatorDestroyRangeReverse_b8e0, _AllocatorDestroyRangeReverse_bb55, _AllocatorDestroyRangeReverse_be29,
    _AllocatorDestroyRangeReverse_bf10, _AllocatorDestroyRangeReverse_c8b2, _AllocatorDestroyRangeReverse_d407,
    _AllocatorDestroyRangeReverse_d4e8, _AllocatorDestroyRangeReverse_d753, _AllocatorDestroyRangeReverse_d94d,
    _AllocatorDestroyRangeReverse_dd4f, _AllocatorDestroyRangeReverse_dd73, _AllocatorDestroyRangeReverse_e20c,
    _AllocatorDestroyRangeReverse_e4d4, _AllocatorDestroyRangeReverse_e708, _AllocatorDestroyRangeReverse_e735,
    _AllocatorDestroyRangeReverse_e867, _AllocatorDestroyRangeReverse_ed30, _AllocatorDestroyRangeReverse_f189,
    _AllocatorDestroyRangeReverse_f265, _AllocatorDestroyRangeReverse_f658, _AllocatorDestroyRangeReverse_f7b5,
    _AllocatorDestroyRangeReverse_fb76, _AllocatorDestroyRangeReverse_fb8e, _AllocatorDestroyRangeReverse_fd7b,
    __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074,
    __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3,
    __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_0113c,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_15574,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_23425,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c22e,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c760,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_44980,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_47904,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_48c85,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_59839,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_63e96,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_6f639,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_8866c,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_aa25e,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_b5e64,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_bc92d,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_c930d,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_cf52b,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_d5e37,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e3adb,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e6f1a,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_ea75c,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_f917a, __uninitialized_copy_0f78_Lambda,
    __uninitialized_copy_CallTarget_c2f3_Lambda, __uninitialized_copy_Case_Case_ptr_0dd4_Lambda,
    __uninitialized_copy_Instr_Instr_ptr_4dd5_Lambda, __uninitialized_copy_LiftoffVarState_a329_Lambda,
    __uninitialized_copy_MachineType_18a0_Lambda, __uninitialized_copy_Node_ptr_67f6_Lambda,
    __uninitialized_copy_OpIndex_5812_Lambda, __uninitialized_copy_OpIndex_705d_Lambda,
    __uninitialized_copy_OpIndex_ae80_Lambda, __uninitialized_copy_ShuffleWindow_1590_Lambda,
    __uninitialized_copy_ValueNode_ptr_7af7_Lambda, __uninitialized_copy_ValueNode_ptr_c271_Lambda,
    __uninitialized_copy_ValueType_7442_Lambda, __uninitialized_copy_ValueType_8ee4_Lambda,
    __uninitialized_copy_ValueType_94ba_Lambda, __uninitialized_copy_Value_0ec6_Lambda,
    __uninitialized_copy_Value_755b_Lambda, __uninitialized_copy_const_Block_ptr_a1c5_Lambda,
    __uninitialized_copy_e282_Lambda, __uninitialized_copy_u16_8e64_Lambda,
    __uninitialized_copy_u32_u32_ptr_407f_Lambda, __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9_Lambda,
    __uninitialized_default_construct_4d53_Lambda, __uninitialized_default_construct_9e82_Lambda,
    __uninitialized_default_construct_Handle_Object_68ed_Lambda,
    __uninitialized_default_construct_Interval_853e_Lambda, __uninitialized_default_construct_JsonProperty_aeb0_Lambda,
    __uninitialized_default_construct_Name_Name_ptr_Name_ptr_Lambda,
    __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr_Lambda,
    __uninitialized_default_construct_ValueType_55a1_Lambda,
    __uninitialized_default_construct_Vector_const_u8_8630_Lambda, __uninitialized_fill_OpIndex_1eba_Lambda,
    __uninitialized_fill_UntaggingKind_916d_Lambda, __uninitialized_fill_ValueNode_ptr_8a32_Lambda,
    __uninitialized_fill_bool_bool_ptr_bool_ptr_bool_Lambda, __uninitialized_fill_i32_i32_ptr_i32_ptr_i32_Lambda,
    __uninitialized_fill_n_BlockState_a3ec_Lambda, __uninitialized_fill_n_ContextScopeInfo_c322_Lambda,
    __uninitialized_fill_n_ValueNode_ptr_cf99_Lambda, __uninitialized_fill_n_usize_usize_ptr_usize_usize_Lambda,
    __uninitialized_move_0898_Lambda, __uninitialized_move_092e_Lambda, __uninitialized_move_18ea_Lambda,
    __uninitialized_move_1a0e_Lambda, __uninitialized_move_2875_Lambda, __uninitialized_move_2c7c_Lambda,
    __uninitialized_move_306e_Lambda, __uninitialized_move_354f_Lambda, __uninitialized_move_37f2_Lambda,
    __uninitialized_move_3d69_Lambda, __uninitialized_move_4c0c_Lambda, __uninitialized_move_4d5e_Lambda,
    __uninitialized_move_4fbf_Lambda, __uninitialized_move_5d5a_Lambda, __uninitialized_move_6124_Lambda,
    __uninitialized_move_73a7_Lambda, __uninitialized_move_757b_Lambda, __uninitialized_move_8522_Lambda,
    __uninitialized_move_8f4b_Lambda, __uninitialized_move_98b9_Lambda, __uninitialized_move_AddressRegion_79bb_Lambda,
    __uninitialized_move_AddressRegion_d533_Lambda, __uninitialized_move_BasicBlock_ptr_82eb_Lambda,
    __uninitialized_move_BasicBlock_ptr_88bf_Lambda, __uninitialized_move_Block_ptr_60d5_Lambda,
    __uninitialized_move_Block_ptr_e66a_Lambda, __uninitialized_move_CallTarget_c4e0_Lambda,
    __uninitialized_move_Case_Case_ptr_68ef_Lambda, __uninitialized_move_CharacterRange_caf4_Lambda,
    __uninitialized_move_ControlNode_ptr_5787_Lambda, __uninitialized_move_DotCandidate_67c4_Lambda,
    __uninitialized_move_Edge_Edge_ptr_2c4d_Lambda, __uninitialized_move_ExportClauseData_aad4_Lambda,
    __uninitialized_move_FrameSummary_c92a_Lambda, __uninitialized_move_Handle_Map_89c1_Lambda,
    __uninitialized_move_Handle_Object_9f8f_Lambda, __uninitialized_move_Instr_Instr_ptr_3d04_Lambda,
    __uninitialized_move_Instruction_ptr_57f8_Lambda, __uninitialized_move_Interval_5a16_Lambda,
    __uninitialized_move_JsonProperty_59b7_Lambda, __uninitialized_move_Label_ptr_62d1_Lambda,
    __uninitialized_move_LeafNode_ptr_3319_Lambda, __uninitialized_move_LeafNode_ptr_6da6_Lambda,
    __uninitialized_move_LeafNode_ptr_c95a_Lambda, __uninitialized_move_LeafNode_ptr_ce71_Lambda,
    __uninitialized_move_LeafNode_ptr_e430_Lambda, __uninitialized_move_LeafNode_ptr_ecd8_Lambda,
    __uninitialized_move_LiftoffRegister_8f1d_Lambda, __uninitialized_move_LiftoffVarState_1ddc_Lambda,
    __uninitialized_move_LocalHeap_ptr_a724_Lambda, __uninitialized_move_MachineType_988d_Lambda,
    __uninitialized_move_MapRef_598c_Lambda, __uninitialized_move_MapRef_fac9_Lambda,
    __uninitialized_move_Move_Move_ptr_52cc_Lambda, __uninitialized_move_Name_Name_ptr_019f_Lambda,
    __uninitialized_move_Node_ptr_444d_Lambda, __uninitialized_move_OpIndex_d2e7_Lambda,
    __uninitialized_move_OpIndex_de4a_Lambda, __uninitialized_move_ParallelItem_ptr_4cbd_Lambda,
    __uninitialized_move_RangeUseCount_8623_Lambda, __uninitialized_move_ReplacementPart_1fcd_Lambda,
    __uninitialized_move_ScriptData_72ab_Lambda, __uninitialized_move_ShuffleWindow_f546_Lambda,
    __uninitialized_move_Slot_Slot_ptr_497b_Lambda, __uninitialized_move_Snapshot_0754_Lambda,
    __uninitialized_move_Snapshot_c3f5_Lambda, __uninitialized_move_Tagged_Map_72fc_Lambda,
    __uninitialized_move_Tagged_String__2115_Lambda, __uninitialized_move_Tagged_String__c3f9_Lambda,
    __uninitialized_move_TranslatedFrame_4cb4_Lambda, __uninitialized_move_TranslatedValue_383f_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda, __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_6ab6_Lambda, __uninitialized_move_TreeNodeBase_ptr_9389_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda, __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda,
    __uninitialized_move_Tree_ptr_66ce_Lambda, __uninitialized_move_Type_Type_ptr_a497_Lambda,
    __uninitialized_move_UntaggingKind_5c2b_Lambda, __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda,
    __uninitialized_move_V_BigInt_a04e_Lambda, __uninitialized_move_V_Boolean_c299_Lambda,
    __uninitialized_move_V_Float64_7c9a_Lambda, __uninitialized_move_V_HeapObject_fbf8_Lambda,
    __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda, __uninitialized_move_V_Number_ee65_Lambda,
    __uninitialized_move_V_Object_5942_Lambda, __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda,
    __uninitialized_move_V_String__c91e_Lambda, __uninitialized_move_V_WasmFuncRef_81f7_Lambda,
    __uninitialized_move_V_Word32_f28a_Lambda, __uninitialized_move_V_Word64_2ccc_Lambda,
    __uninitialized_move_ValueNode_ptr_1952_Lambda, __uninitialized_move_ValueNode_ptr_456e_Lambda,
    __uninitialized_move_ValueType_eb35_Lambda, __uninitialized_move_Value_Value_ptr_08b4_Lambda,
    __uninitialized_move_Value_Value_ptr_1670_Lambda, __uninitialized_move_Value_Value_ptr_c59e_Lambda,
    __uninitialized_move_Vector_const_u8_0f99_Lambda, __uninitialized_move_a141_Lambda,
    __uninitialized_move_acb0_Lambda, __uninitialized_move_bbd6_Lambda, __uninitialized_move_bool_bool_ptr_defd_Lambda,
    __uninitialized_move_c54e_Lambda, __uninitialized_move_c90d_Lambda, __uninitialized_move_cce6_Lambda,
    __uninitialized_move_const_Block_ptr_9a18_Lambda, __uninitialized_move_d667_Lambda,
    __uninitialized_move_d71b_Lambda, __uninitialized_move_dc3d_Lambda, __uninitialized_move_dd57_Lambda,
    __uninitialized_move_e184_Lambda, __uninitialized_move_e61d_Lambda, __uninitialized_move_e808_Lambda,
    __uninitialized_move_f32_f32_ptr_8481_Lambda, __uninitialized_move_f5b2_Lambda,
    __uninitialized_move_f64_f64_ptr_c268_Lambda, __uninitialized_move_i32_2679_Lambda,
    __uninitialized_move_i32_i32_ptr_f0d2_Lambda, __uninitialized_move_i8_i8_ptr_i8_ptr_c3af_Lambda,
    __uninitialized_move_u32_u32_ptr_8f25_Lambda, __uninitialized_move_u8_u8_ptr_u8_ptr_ee34_Lambda,
    __uninitialized_move_usize_usize_ptr_3e91_Lambda, __uninitialized_value_construct_n_3266_Lambda,
    __uninitialized_value_construct_n_4c7f_Lambda,
};
use crate::lib::__vector::vector::{vector_pair_string_string___destroy_vector, vector_string___destroy_vector};
use crate::src::copies::lib::__hash_table::{
    __hash_table_4119___copy_construct_Lambda, __hash_table_Builtin_9c68___copy_construct_Lambda,
    __hash_table_a41f___copy_construct_Lambda,
};
use crate::src::copies::lib::__vector::vector::{
    PinnedObjects___destroy_vector, ProfileStackTrace___destroy_vector, SpaceStates___destroy_vector,
    __Cr_vector_BasicBlock_ptr___destroy_vector_76232, __Cr_vector_Entry___destroy_vector_67069,
    __Cr_vector_Entry___destroy_vector_bc125, __Cr_vector_Node_ptr___destroy_vector_0366e,
    __Cr_vector_Variable_ptr___destroy_vector_da054, __Cr_vector_pair_fn_void_ptr___destroy_vector_d9dd5,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_30242,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_51a7c,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_708b7,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_941db,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_ba4d1,
    __Cr_vector_pair_span_const_u8_member___destroy_vector_cfd58, __Cr_vector_u16___destroy_vector_bc3d8,
    __Cr_vector_u16___destroy_vector_e7d20, vector_1435___destroy_vector, vector_87f0___destroy_vector,
    vector_Allocation___destroy_vector, vector_BuiltinLookupEntry___destroy_vector, vector_CaseInfo___destroy_vector,
    vector_CoverageBlock___destroy_vector, vector_CpuProfileDeoptFrame___destroy_vector,
    vector_DeoptimizationLiteral___destroy_vector, vector_DirectHandleUnchecked_Object___destroy_vector,
    vector_ICInfo___destroy_vector, vector_LayoutDescription___destroy_vector, vector_LiftoffVarState___destroy_vector,
    vector_LineTick___destroy_vector, vector_LocalUnchecked_Message___destroy_vector,
    vector_LocalUnchecked_Module___destroy_vector, vector_LocalUnchecked_Value___destroy_vector,
    vector_MachineRepresentation___destroy_vector, vector_MeasureUnit___destroy_vector,
    vector_ModuleTypeIndex___destroy_vector, vector_MutablePage_ptr___destroy_vector,
    vector_PatternItem___destroy_vector, vector_PatternMap___destroy_vector,
    vector_PropertyDescriptor___destroy_vector, vector_SerializeEmbedderFieldsCallback___destroy_vector,
    vector_SmallVector_OpIndex_2___destroy_vector, vector_String16___destroy_vector,
    vector_Tagged_Context___destroy_vector, vector_Type___destroy_vector, vector_UnicodeString___destroy_vector,
    vector_UniqueArray_i8___destroy_vector, vector_ValueType___destroy_vector, vector_WasmCode_ptr___destroy_vector,
    vector_WasmExport___destroy_vector, vector_WellKnownImport___destroy_vector, vector_a11f___destroy_vector,
    vector_bd4b___destroy_vector, vector_c426___destroy_vector,
    vector_const_CompilationDependency_ptr___destroy_vector, vector_const_i8_ptr___destroy_vector,
    vector_csub_match___destroy_vector, vector_d3c3___destroy_vector, vector_e9c6___destroy_vector,
    vector_f32___destroy_vector, vector_f64___destroy_vector, vector_fn___destroy_vector, vector_i16___destroy_vector,
    vector_i32___destroy_vector, vector_i8___destroy_vector, vector_isize___destroy_vector,
    vector_pair_span_const_u8_span_const_u8___destroy_vector, vector_pair_u32_u32___destroy_vector,
    vector_pair_usize_const_i8_ptr___destroy_vector, vector_shared_ptr_Global_Value___destroy_vector,
    vector_shared_ptr_StackFrame___destroy_vector, vector_u32___destroy_vector, vector_u8___destroy_vector,
    vector_vector_Node_ptr___destroy_vector, vector_vector_ValueType___destroy_vector,
    vector_vector_u16___destroy_vector, vector_vector_u8___destroy_vector,
};
use crate::src::copies::lib::deque::deque_pair_Tagged_String__i32___add_back_capacity_Lambda;
use crate::src::copies::lib::string::{
    string___init_with_sentinel_31e3_Lambda, string___init_with_sentinel_43d2_Lambda,
    string___init_with_sentinel_const_i8_ptr_const_i8_ptr_Lambda, string___init_with_sentinel_e99f_Lambda,
    string___init_with_size_cd14_Lambda, string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda,
    string___init_with_size_db41_Lambda, u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda,
    u16string___init_with_size_u16_ptr_u16_ptr_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4c569 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_85d65 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_08569 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_915d9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_18237 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f8925 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_1008b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a7e57 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_dcd5a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c89e7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4e4d8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_49605 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_bfe42 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_47306 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e6029 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4c065 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_ba5be {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5909f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_9f34b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4704c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_664bb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_43616 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_36a82 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_36dca {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_80fec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3a1f7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_27f0f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a0634 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_ba44e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_bdf9c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_60af0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_156df {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_dfe65 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b69e5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_079f7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_47f1c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_51a01 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0f611 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e0735 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0d831 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a6954 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_cfcfa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e3b9f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_62ce1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_04824 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_efb70 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_6f709 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3173b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8025b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_101cd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b3a8e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_54f7b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b26ba {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3616c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_85eb9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_90835 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_efd3f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_44b9f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3668b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7b330 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e9fa6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_2a86f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_777dd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8b76c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_26b3d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_448b7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d0270 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_54b9c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_df3b5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_81409 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3a16c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_15521 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_269ce {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b1b67 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4a6f9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3b8f5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4f5a3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_fca3d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_1508f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a4ddd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7c3a2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e4b1f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_020ed {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b37fb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d40e3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_53c37 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_df606 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_74f58 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_640d7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0f590 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_575c8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_83668 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_25334 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_11f34 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3e812 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3c775 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5626e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_ee818 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a3f10 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a2a3b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_867d9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d4d7b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_647ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8628c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_119a5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e79fa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_67824 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_58c26 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_96e4d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_17d14 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_71dc3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d6e15 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d7a0e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c3e70 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0f3b8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_027c1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_15e14 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_73ce5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_ddd07 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_69049 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_98bde {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_01af0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7f991 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_741fb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e0e8f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_66519 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b1f96 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_6d048 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d62b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_91618 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_48464 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3f34a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_37528 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_393c1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_86118 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_13bfe {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5c93f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_9aaf4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_52af6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_fcf30 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a6882 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_71b9f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_eb258 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a5b6a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a8e0d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_860a1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f16b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b9e94 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a8790 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8b5dd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f5fe9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5a386 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_fad83 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_82a6d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_73065 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_6ba94 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_70525 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_9ea8d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d47a2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_da31f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_70f6d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_2eb8a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_cea3a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_35a7a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a36ed {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_42424 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f1783 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_47a94 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_567b1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_2a07d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b981c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_dc059 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_38a4b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_1f674 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a5bd3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_321bb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_afaaa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_192be {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_175fa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5ac33 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c563d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a5f09 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_fd8a5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7f8f6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_571ef {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_b1bb0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_84a75 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_10699 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_ed993 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_af40f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_2770f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4a609 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8df7c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_726c0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c1e83 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_60878 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_3b5b2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_92412 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_86a94 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7f7e2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f9268 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8de3d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8cbd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b160 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3d20 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4f79 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_cafe {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e8ac {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fe4a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c7ba {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9e1a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c95c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_19c7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fdfd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_35df {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1ca3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c162 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3aaf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_81a8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d2d9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a2db {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_58a7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_018f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6604 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ab8e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6ad7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_55dc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4cea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f608 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_dd38 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1b82 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f0af {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_cc1c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a555 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_59f0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1131 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_64f1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d46c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4ad5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7b08 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a4f5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a84c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_df64 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_eff9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4a0b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3fb7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b9a3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9356 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1c89 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_db9f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d2ce {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e55a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_22ad {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a05c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3991 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4664 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_28ba {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9a24 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_321f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8762 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0ae0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6d64 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2f67 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b74b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_88ac {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fc3e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ade1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d8ae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_969e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fadc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f733 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6ffd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c52f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c8e0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_390d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_47ca {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6a3e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2107 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3dec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c0d2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e8f6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bf9c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_305e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_21f9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e5c4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a98e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_45b9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c7d1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ad4ae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_395af {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_48bb5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_443d4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b2a77 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_0416c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_57d77 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_675dd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_99f3c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_30469 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_68196 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_30861 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8d8d4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_172bf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_24b39 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3d1af {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_10967 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6faa3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_39243 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2232a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5c1d3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c8184 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8b157 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_32e77 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_295e6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b4a1f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_954e7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dc623 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e5883 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2c209 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e30bc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7df6d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_48a37 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7a29d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9df9f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_cc52a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_99c06 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6d70d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_eae69 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3f74f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_64a89 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_bde6d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ca28a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_31c66 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_429ec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_acff5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_872ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ab507 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_66e4a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4bb67 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_65bba {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9da7f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d346e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7cb69 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1d6b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_70847 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_30298 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_562b5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_24b27 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_833ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_27acd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_0d852 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b2cb9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_67a22 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b5e37 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e94f2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4590e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f6db0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dd453 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_79f3b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_31f2d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9d198 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9e9a4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c2720 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_bd3bd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ebabc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_65fde {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dd7cb {
    pub __completed_: bool,
}

impl __Cr___exception_guard_noexceptions_Lambda_08569 {
    #[inline]
    pub unsafe fn new(p1: __hash_table_4119___copy_construct_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4c569 {
    #[inline]
    pub unsafe fn new(p1: __hash_table_a41f___copy_construct_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_85d65 {
    #[inline]
    pub unsafe fn new(p1: __hash_table_Builtin_9c68___copy_construct_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_1008b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_bool_bool_ptr_bool_ptr_bool_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_915d9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_ValueNode_ptr_8a32_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_18237 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_UntaggingKind_916d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a7e57 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_OpIndex_1eba_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f8925 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_i32_i32_ptr_i32_ptr_i32_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c89e7 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_n_ValueNode_ptr_cf99_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_49605 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_n_BlockState_a3ec_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4e4d8 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_n_usize_usize_ptr_usize_usize_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_dcd5a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_n_ContextScopeInfo_c322_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_ba5be {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_Vector_const_u8_8630_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_e6029 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_Name_Name_ptr_Name_ptr_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_47306 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_4d53_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_bfe42 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_JsonProperty_aeb0_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_4704c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_9e82_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5909f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_Handle_Object_68ed_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_9f34b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_4c065 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_ValueType_55a1_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_664bb {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_Interval_853e_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_cfcfa {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_d5e37) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_3a1f7 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c760) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_b69e5 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_c930d) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_36a82 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_bc92d) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_a0634 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_59839) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_80fec {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_value_construct_n_4c7f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_60af0 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_b5e64) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_36dca {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_ea75c) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_a6954 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_47904) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_04824 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e6f1a) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_27f0f {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_aa25e) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_0d831 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_6f639) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_e3b9f {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_8866c) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f611 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_value_construct_n_3266_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_62ce1 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e3adb) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0735 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c22e) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_43616 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_44980) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_51a01 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_cf52b) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_079f7 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_f917a) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_47f1c {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_15574) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_156df {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_23425) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_bdf9c {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_63e96) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_dfe65 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_0113c) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_ba44e {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_48c85) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_15521 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Label_ptr_62d1_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_98bde {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Float64_7c9a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f991 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Vector_const_u8_0f99_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f1783 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ReplacementPart_1fcd_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_96e4d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_6124_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_37528 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ValueNode_ptr_1952_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b3a8e {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_8f4b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_69049 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_String__c91e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_90835 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_u8_u8_ptr_u8_ptr_ee34_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5b6a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Snapshot_c3f5_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4a6f9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LiftoffVarState_1ddc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_efb70 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_2875_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_393c1 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_8522_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d4d7b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_5d5a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3e812 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TranslatedValue_383f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_01af0 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Node_ptr_444d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_13bfe {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_i32_2679_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_020ed {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Slot_Slot_ptr_497b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_e4b1f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Word32_f28a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_741fb {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TranslatedFrame_4cb4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_2eb8a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_9389_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_e79fa {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_MachineType_988d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a3f10 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_2c7c_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b9e94 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_i8_i8_ptr_i8_ptr_c3af_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_25334 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_BasicBlock_ptr_82eb_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_101cd {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Value_Value_ptr_1670_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_9aaf4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Value_Value_ptr_c59e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5c93f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_OpIndex_d2e7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_53c37 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_c95a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8628c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_cce6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_73065 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_f64_f64_ptr_c268_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1f96 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_18ea_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_17d14 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_4fbf_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_1508f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_BasicBlock_ptr_88bf_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_df3b5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_73a7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_567b1 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_AddressRegion_79bb_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d40e3 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_e808_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_73ce5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_CallTarget_c4e0_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b37fb {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ControlNode_ptr_5787_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_6f709 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ScriptData_72ab_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_82a6d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_bbd6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_fca3d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_306e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_52af6 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Handle_Map_89c1_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_42424 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ExportClauseData_aad4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_9ea8d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_11f34 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_092e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3f34a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Word64_2ccc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f5fe9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_d71b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_54f7b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a36ed {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_usize_usize_ptr_3e91_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_71b9f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_BigInt_a04e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3a16c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_const_Block_ptr_9a18_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_83668 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LocalHeap_ptr_a724_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_867d9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_DotCandidate_67c4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a4ddd {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Handle_Object_9f8f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_26b3d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_d667_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_54b9c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_f32_f32_ptr_8481_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_66519 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_WasmFuncRef_81f7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_48464 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_e184_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_da31f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_CharacterRange_caf4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d6e15 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Number_ee65_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3b8f5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_85eb9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_ce71_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_448b7 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_ecd8_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8025b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ValueNode_ptr_456e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_df606 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_MapRef_598c_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d62b4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_JsonProperty_59b7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_efd3f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ShuffleWindow_f546_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d0270 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_4c0c_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3173b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3616c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_UntaggingKind_5c2b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_70525 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f3b8 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_1a0e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8b76c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_OpIndex_de4a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a6882 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Edge_Edge_ptr_2c4d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_67824 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_HeapObject_fbf8_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_eb258 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Tagged_String__c3f9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_35a7a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_f5b2_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_ee818 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_c54e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_74f58 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Name_Name_ptr_019f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_fad83 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_e61d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d47a2 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Object_5942_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_47a94 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Block_ptr_60d5_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5626e {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ValueType_eb35_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_860a1 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_AddressRegion_d533_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f16b4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Tree_ptr_66ce_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_71dc3 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_757b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4f5a3 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Interval_5a16_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_91618 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_bool_bool_ptr_defd_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_027c1 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Type_Type_ptr_a497_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a2a3b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_u32_u32_ptr_8f25_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8b5dd {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Move_Move_ptr_52cc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_777dd {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_354f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7b330 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_6da6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7c3a2 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_V_Boolean_c299_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_6d048 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_FrameSummary_c92a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3c775 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_37f2_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_6ba94 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Value_Value_ptr_08b4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_2a86f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_e430_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_e9fa6 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_3319_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_640d7 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Instr_Instr_ptr_3d04_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b26ba {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_RangeUseCount_8623_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_119a5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Tagged_Map_72fc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_cea3a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_i32_i32_ptr_f0d2_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a8e0d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_4d5e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_81409 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Instruction_ptr_57f8_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_575c8 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_98b9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_fcf30 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Tagged_String__2115_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_70f6d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_44b9f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_6ab6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_ddd07 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_dc3d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_58c26 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Case_Case_ptr_68ef_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_269ce {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f590 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LiftoffRegister_8f1d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_647ea {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_c90d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_3668b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_acb0_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d7a0e {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_dd57_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_15e14 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_MapRef_fac9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1b67 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_3d69_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_86118 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_ParallelItem_ptr_4cbd_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5a386 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_0898_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c3e70 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Block_ptr_e66a_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0e8f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Snapshot_0754_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a8790 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_a141_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c563d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_u32_u32_ptr_407f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4a609 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_Node_ptr_67f6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_dc059 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_Value_0ec6_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5ac33 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5f09 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ValueType_94ba_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_84a75 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_0f78_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_571ef {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ValueNode_ptr_7af7_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_175fa {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ValueNode_ptr_c271_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_af40f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_Case_Case_ptr_0dd4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5bd3 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_OpIndex_705d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_10699 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_Instr_Instr_ptr_4dd5_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b981c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_Value_755b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_2a07d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_MachineType_18a0_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_ed993 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ValueType_7442_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_192be {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_e282_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1bb0 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_LiftoffVarState_a329_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_fd8a5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_u16_8e64_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_38a4b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_CallTarget_c2f3_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f8f6 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ShuffleWindow_1590_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_321bb {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_const_Block_ptr_a1c5_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_1f674 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_OpIndex_ae80_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_afaaa {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_OpIndex_5812_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_2770f {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_ValueType_8ee4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8df7c {
    #[inline]
    pub unsafe fn new(p1: deque_pair_Tagged_String__i32___add_back_capacity_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_3b5b2 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_sentinel_31e3_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_726c0 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_sentinel_e99f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_60878 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_sentinel_const_i8_ptr_const_i8_ptr_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_c1e83 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_sentinel_43d2_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f7e2 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_8de3d {
    #[inline]
    pub unsafe fn new(p1: string___init_with_size_db41_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f9268 {
    #[inline]
    pub unsafe fn new(p1: string___init_with_size_cd14_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_86a94 {
    #[inline]
    pub unsafe fn new(p1: u16string___init_with_size_u16_ptr_u16_ptr_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_92412 {
    #[inline]
    pub unsafe fn new(p1: u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_8cbd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d407) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b160 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3d20 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3f28) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4f79 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_906b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_cafe {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5547) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e8ac {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1254) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fe4a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_62fe) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c7ba {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_9e1a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_c95c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e735) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_19c7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fdfd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3032) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_35df {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9ea0) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1ca3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d94d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c162 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d753) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3aaf {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6399) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_81a8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_96f7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d2d9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7c97) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a2db {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f189) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_58a7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8871) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_018f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_be29) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6604 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3b88) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ab8e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_17d7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6ad7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_fd7b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_55dc {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_fb8e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4cea {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_734f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f608 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0d1d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_dd38 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3108) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1b82 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_70a9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f0af {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_aee9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_cc1c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_767f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a555 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_dd73) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_59f0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2fbb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1131 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_string_string_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_64f1 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c8b2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d46c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_bf10) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4ad5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_54c5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7b08 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7606) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a4f5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d4e8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a84c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8336) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_df64 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_eff9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_fb76) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4a0b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f658) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3fb7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_13b5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b9a3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2a0f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9356 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6a84) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1c89 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f7b5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_db9f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_41dc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d2ce {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_e55a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2c07) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_22ad {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3624) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a05c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a5f8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3991 {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_4664 {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_28ba {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b4e1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9a24 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_44dd) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_321f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1f3a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8762 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0e3e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0ae0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8016) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6d64 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ed30) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2f67 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_939f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b74b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b2be) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_88ac {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_98d5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fc3e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a3b7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ade1 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_bb55) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d8ae {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_969e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e20c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fadc {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_362c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f733 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_dd4f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6ffd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9405) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c52f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_c8e0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e708) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_390d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_47ca {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_25e3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6a3e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e867) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2107 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b8e0) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3dec {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5dbb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c0d2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ae76) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e8f6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_42b3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bf9c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a9c7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_305e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b52f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_21f9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_84db) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e5c4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f265) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a98e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_45b9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_28cc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c7d1 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e4d4) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_395af {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Entry___destroy_vector_67069) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ad4ae {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Entry___destroy_vector_bc125) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48bb5 {
    #[inline]
    pub unsafe fn new(p1: vector_i8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_443d4 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_u16___destroy_vector_bc3d8) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b2a77 {
    #[inline]
    pub unsafe fn new(p1: vector_const_i8_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0416c {
    #[inline]
    pub unsafe fn new(p1: vector_const_CompilationDependency_ptr___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57d77 {
    #[inline]
    pub unsafe fn new(p1: SpaceStates___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_675dd {
    #[inline]
    pub unsafe fn new(p1: vector_f64___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_99f3c {
    #[inline]
    pub unsafe fn new(p1: vector_f32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30469 {
    #[inline]
    pub unsafe fn new(p1: vector_MeasureUnit___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_68196 {
    #[inline]
    pub unsafe fn new(p1: vector_UnicodeString___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30861 {
    #[inline]
    pub unsafe fn new(p1: vector_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8d8d4 {
    #[inline]
    pub unsafe fn new(p1: vector_isize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_172bf {
    #[inline]
    pub unsafe fn new(p1: vector_i16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_24b39 {
    #[inline]
    pub unsafe fn new(p1: vector_e9c6___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3d1af {
    #[inline]
    pub unsafe fn new(p1: vector_87f0___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_10967 {
    #[inline]
    pub unsafe fn new(p1: vector_csub_match___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6faa3 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_span_const_u8_span_const_u8___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_39243 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_30242) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2232a {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_708b7) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5c1d3 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_cfd58) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c8184 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_51a7c) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8b157 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_ba4d1) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32e77 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_span_const_u8_member___destroy_vector_941db) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_295e6 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_string_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4a1f {
    #[inline]
    pub unsafe fn new(p1: vector_pair_u32_u32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_954e7 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_usize_const_i8_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dc623 {
    #[inline]
    pub unsafe fn new(p1: vector_1435___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e5883 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_pair_fn_void_ptr___destroy_vector_d9dd5) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2c209 {
    #[inline]
    pub unsafe fn new(p1: vector_shared_ptr_Global_Value___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e30bc {
    #[inline]
    pub unsafe fn new(p1: vector_shared_ptr_StackFrame___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7df6d {
    #[inline]
    pub unsafe fn new(p1: vector_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48a37 {
    #[inline]
    pub unsafe fn new(p1: vector_c426___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7a29d {
    #[inline]
    pub unsafe fn new(p1: vector_a11f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9df9f {
    #[inline]
    pub unsafe fn new(p1: vector_vector_u8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_cc52a {
    #[inline]
    pub unsafe fn new(p1: vector_vector_u16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_99c06 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_Node_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6d70d {
    #[inline]
    pub unsafe fn new(p1: vector_vector_ValueType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eae69 {
    #[inline]
    pub unsafe fn new(p1: vector_u8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3f74f {
    #[inline]
    pub unsafe fn new(p1: vector_u32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_64a89 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_u16___destroy_vector_e7d20) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bde6d {
    #[inline]
    pub unsafe fn new(p1: vector_Allocation___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca28a {
    #[inline]
    pub unsafe fn new(p1: vector_CpuProfileDeoptFrame___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31c66 {
    #[inline]
    pub unsafe fn new(p1: vector_LineTick___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_429ec {
    #[inline]
    pub unsafe fn new(p1: vector_SmallVector_OpIndex_2___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acff5 {
    #[inline]
    pub unsafe fn new(p1: vector_UniqueArray_i8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_872ea {
    #[inline]
    pub unsafe fn new(p1: vector_PatternItem___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ab507 {
    #[inline]
    pub unsafe fn new(p1: vector_PatternMap___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    #[inline]
    pub unsafe fn new(p1: ProfileStackTrace___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_66e4a {
    #[inline]
    pub unsafe fn new(p1: vector_CoverageBlock___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4bb67 {
    #[inline]
    pub unsafe fn new(p1: vector_DeoptimizationLiteral___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_65bba {
    #[inline]
    pub unsafe fn new(p1: vector_d3c3___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9da7f {
    #[inline]
    pub unsafe fn new(p1: vector_DirectHandleUnchecked_Object___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d346e {
    #[inline]
    pub unsafe fn new(p1: vector_bd4b___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7cb69 {
    #[inline]
    pub unsafe fn new(p1: vector_BuiltinLookupEntry___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1d6b4 {
    #[inline]
    pub unsafe fn new(p1: vector_LayoutDescription___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_70847 {
    #[inline]
    pub unsafe fn new(p1: vector_ICInfo___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30298 {
    #[inline]
    pub unsafe fn new(p1: vector_LocalUnchecked_Message___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_562b5 {
    #[inline]
    pub unsafe fn new(p1: vector_LocalUnchecked_Module___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_24b27 {
    #[inline]
    pub unsafe fn new(p1: vector_LocalUnchecked_Value___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_833ea {
    #[inline]
    pub unsafe fn new(p1: vector_MachineRepresentation___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_27acd {
    #[inline]
    pub unsafe fn new(p1: vector_MutablePage_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0d852 {
    #[inline]
    pub unsafe fn new(p1: PinnedObjects___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b2cb9 {
    #[inline]
    pub unsafe fn new(p1: vector_PropertyDescriptor___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_67a22 {
    #[inline]
    pub unsafe fn new(p1: vector_SerializeEmbedderFieldsCallback___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b5e37 {
    #[inline]
    pub unsafe fn new(p1: vector_Tagged_Context___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e94f2 {
    #[inline]
    pub unsafe fn new(p1: vector_CaseInfo___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4590e {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Node_ptr___destroy_vector_0366e) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f6db0 {
    #[inline]
    pub unsafe fn new(p1: vector_Type___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd453 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_BasicBlock_ptr___destroy_vector_76232) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_79f3b {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Variable_ptr___destroy_vector_da054) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31f2d {
    #[inline]
    pub unsafe fn new(p1: vector_LiftoffVarState___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9d198 {
    #[inline]
    pub unsafe fn new(p1: vector_ModuleTypeIndex___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e9a4 {
    #[inline]
    pub unsafe fn new(p1: vector_ValueType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c2720 {
    #[inline]
    pub unsafe fn new(p1: vector_WasmCode_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bd3bd {
    #[inline]
    pub unsafe fn new(p1: vector_WasmExport___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ebabc {
    #[inline]
    pub unsafe fn new(p1: vector_WellKnownImport___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_65fde {
    #[inline]
    pub unsafe fn new(p1: vector_String16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd7cb {
    #[inline]
    pub unsafe fn new(p1: vector_fn___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4c569 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_85d65 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_08569 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_915d9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_18237 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f8925 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_1008b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a7e57 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_dcd5a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c89e7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4e4d8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_49605 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_bfe42 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_47306 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e6029 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4c065 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_ba5be {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5909f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_9f34b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4704c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_664bb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_43616 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_36a82 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_36dca {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_80fec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3a1f7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_27f0f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a0634 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_ba44e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_bdf9c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_60af0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_156df {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_dfe65 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b69e5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_079f7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_47f1c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_51a01 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f611 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0735 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0d831 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a6954 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_cfcfa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e3b9f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_62ce1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_04824 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_efb70 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_6f709 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3173b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8025b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_101cd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b3a8e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_54f7b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b26ba {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3616c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_85eb9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_90835 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_efd3f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_44b9f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3668b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7b330 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e9fa6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_2a86f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_777dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8b76c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_26b3d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_448b7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d0270 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_54b9c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_df3b5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_81409 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3a16c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_15521 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_269ce {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1b67 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4a6f9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3b8f5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4f5a3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_fca3d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_1508f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a4ddd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7c3a2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e4b1f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_020ed {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b37fb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d40e3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_53c37 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_df606 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_74f58 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_640d7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f590 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_575c8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_83668 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_25334 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_11f34 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3e812 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3c775 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5626e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_ee818 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a3f10 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a2a3b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_867d9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d4d7b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_647ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8628c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_119a5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e79fa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_67824 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_58c26 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_96e4d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_17d14 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_71dc3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d6e15 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d7a0e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c3e70 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0f3b8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_027c1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_15e14 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_73ce5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_ddd07 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_69049 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_98bde {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_01af0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f991 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_741fb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0e8f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_66519 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1f96 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_6d048 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d62b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_91618 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_48464 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3f34a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_37528 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_393c1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_86118 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_13bfe {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5c93f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_9aaf4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_52af6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_fcf30 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a6882 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_71b9f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_eb258 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5b6a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a8e0d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_860a1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f16b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b9e94 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a8790 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8b5dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f5fe9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5a386 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_fad83 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_82a6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_73065 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_6ba94 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_70525 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_9ea8d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d47a2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_da31f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_70f6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_2eb8a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_cea3a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_35a7a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a36ed {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_42424 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f1783 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_47a94 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_567b1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_2a07d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b981c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_dc059 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_38a4b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_1f674 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5bd3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_321bb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_afaaa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_192be {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_175fa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5ac33 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c563d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a5f09 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_fd8a5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f8f6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_571ef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_b1bb0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_84a75 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_10699 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_ed993 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_af40f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_2770f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4a609 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8df7c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_726c0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c1e83 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_60878 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_3b5b2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_92412 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_86a94 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f7e2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f9268 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8de3d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8cbd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b160 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3d20 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4f79 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_cafe {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e8ac {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fe4a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c7ba {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9e1a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c95c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_19c7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fdfd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_35df {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1ca3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c162 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3aaf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_81a8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d2d9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a2db {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_58a7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_018f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6604 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ab8e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6ad7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_55dc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4cea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f608 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_dd38 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1b82 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f0af {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_cc1c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a555 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_59f0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1131 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_64f1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d46c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4ad5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7b08 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a4f5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a84c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_df64 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_eff9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4a0b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3fb7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b9a3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9356 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1c89 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_db9f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d2ce {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e55a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_22ad {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a05c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3991 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4664 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_28ba {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9a24 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_321f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8762 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0ae0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6d64 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2f67 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b74b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_88ac {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fc3e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ade1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d8ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_969e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fadc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f733 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6ffd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c52f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c8e0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_390d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_47ca {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6a3e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2107 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3dec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c0d2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e8f6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bf9c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_305e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_21f9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e5c4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a98e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_45b9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c7d1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ad4ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_395af {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48bb5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_443d4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b2a77 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0416c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57d77 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_675dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_99f3c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30469 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_68196 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30861 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8d8d4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_172bf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_24b39 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3d1af {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_10967 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6faa3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_39243 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2232a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5c1d3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c8184 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8b157 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32e77 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_295e6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4a1f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_954e7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dc623 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e5883 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2c209 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e30bc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7df6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_48a37 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7a29d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9df9f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_cc52a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_99c06 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6d70d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eae69 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3f74f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_64a89 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bde6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca28a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31c66 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_429ec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acff5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_872ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ab507 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_66e4a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4bb67 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_65bba {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9da7f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d346e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7cb69 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1d6b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_70847 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_30298 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_562b5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_24b27 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_833ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_27acd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0d852 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b2cb9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_67a22 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b5e37 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e94f2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4590e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f6db0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd453 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_79f3b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31f2d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9d198 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e9a4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c2720 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bd3bd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ebabc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_65fde {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dd7cb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_cdc54(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4c569,
    __rollback: __hash_table_a41f___copy_construct_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4c569::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_33745(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_85d65,
    __rollback: __hash_table_Builtin_9c68___copy_construct_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_85d65::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0c37a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_08569,
    __rollback: __hash_table_4119___copy_construct_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_08569::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_468ef(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_915d9,
    __rollback: __uninitialized_fill_ValueNode_ptr_8a32_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_915d9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_429c5(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_18237,
    __rollback: __uninitialized_fill_UntaggingKind_916d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_18237::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b90e1(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f8925,
    __rollback: __uninitialized_fill_i32_i32_ptr_i32_ptr_i32_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f8925::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_61b27(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_1008b,
    __rollback: __uninitialized_fill_bool_bool_ptr_bool_ptr_bool_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_1008b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_141f8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a7e57,
    __rollback: __uninitialized_fill_OpIndex_1eba_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a7e57::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a9666(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_dcd5a,
    __rollback: __uninitialized_fill_n_ContextScopeInfo_c322_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_dcd5a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5ae21(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c89e7,
    __rollback: __uninitialized_fill_n_ValueNode_ptr_cf99_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c89e7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_30d9c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4e4d8,
    __rollback: __uninitialized_fill_n_usize_usize_ptr_usize_usize_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4e4d8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ce4e5(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_49605,
    __rollback: __uninitialized_fill_n_BlockState_a3ec_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_49605::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_12e95(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_bfe42,
    __rollback: __uninitialized_default_construct_JsonProperty_aeb0_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_bfe42::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_77afb(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_47306,
    __rollback: __uninitialized_default_construct_4d53_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_47306::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1ecc7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e6029,
    __rollback: __uninitialized_default_construct_Name_Name_ptr_Name_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e6029::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7aab3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4c065,
    __rollback: __uninitialized_default_construct_ValueType_55a1_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4c065::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4fdc1(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_ba5be,
    __rollback: __uninitialized_default_construct_Vector_const_u8_8630_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_ba5be::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7ece6(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5909f,
    __rollback: __uninitialized_default_construct_Handle_Object_68ed_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5909f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_572dd(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_9f34b,
    __rollback: __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_9f34b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9d048(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4704c,
    __rollback: __uninitialized_default_construct_9e82_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4704c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_01093(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_664bb,
    __rollback: __uninitialized_default_construct_Interval_853e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_664bb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_8e645(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_43616,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_44980,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_43616::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_45167(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_36a82,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_bc92d,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_36a82::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_390b7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_36dca,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_ea75c,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_36dca::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5e0b3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_80fec,
    __rollback: __uninitialized_value_construct_n_4c7f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_80fec::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c5af1(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3a1f7,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c760,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3a1f7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_82b66(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_27f0f,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_aa25e,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_27f0f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f8fba(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a0634,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_59839,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a0634::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7a493(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_ba44e,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_48c85,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_ba44e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f2977(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_bdf9c,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_63e96,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_bdf9c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4935d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_60af0,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_b5e64,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_60af0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_97240(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_156df,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_23425,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_156df::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3633d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_dfe65,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_0113c,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_dfe65::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_470bb(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b69e5,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_c930d,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b69e5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a187b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_079f7,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_f917a,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_079f7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d5f79(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_47f1c,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_15574,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_47f1c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_66c2c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_51a01,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_cf52b,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_51a01::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_cd9a3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0f611,
    __rollback: __uninitialized_value_construct_n_3266_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0f611::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_84686(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e0735,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_2c22e,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e0735::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_41206(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0d831,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_6f639,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0d831::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c88dd(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a6954,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_47904,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a6954::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9919a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_cfcfa,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_d5e37,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_cfcfa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4b717(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e3b9f,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_8866c,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e3b9f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_61500(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_62ce1,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e3adb,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_62ce1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d8c24(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_04824,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_e6f1a,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_04824::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3e49b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_efb70,
    __rollback: __uninitialized_move_2875_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_efb70::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1962e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_6f709,
    __rollback: __uninitialized_move_ScriptData_72ab_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_6f709::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_88282(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3173b,
    __rollback: __uninitialized_move_V_Map_V_Map_ptr_c8f6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3173b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5b2d5(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8025b,
    __rollback: __uninitialized_move_ValueNode_ptr_456e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8025b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ae65b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_101cd,
    __rollback: __uninitialized_move_Value_Value_ptr_1670_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_101cd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a6dda(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b3a8e,
    __rollback: __uninitialized_move_8f4b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b3a8e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_2a984(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_54f7b,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_2dca_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_54f7b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_02868(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b26ba,
    __rollback: __uninitialized_move_RangeUseCount_8623_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b26ba::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_69c16(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3616c,
    __rollback: __uninitialized_move_UntaggingKind_5c2b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3616c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1bc94(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_85eb9,
    __rollback: __uninitialized_move_LeafNode_ptr_ce71_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_85eb9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_2bfae(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_90835,
    __rollback: __uninitialized_move_u8_u8_ptr_u8_ptr_ee34_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_90835::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1ee4e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_efd3f,
    __rollback: __uninitialized_move_ShuffleWindow_f546_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_efd3f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_784ca(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_44b9f,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_6ab6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_44b9f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_31765(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3668b,
    __rollback: __uninitialized_move_acb0_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3668b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9671b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7b330,
    __rollback: __uninitialized_move_LeafNode_ptr_6da6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7b330::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_bee1b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e9fa6,
    __rollback: __uninitialized_move_LeafNode_ptr_3319_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e9fa6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c01d8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_2a86f,
    __rollback: __uninitialized_move_LeafNode_ptr_e430_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_2a86f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_73983(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_777dd,
    __rollback: __uninitialized_move_354f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_777dd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_95dd8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8b76c,
    __rollback: __uninitialized_move_OpIndex_de4a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8b76c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b7847(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_26b3d,
    __rollback: __uninitialized_move_d667_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_26b3d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5dd7c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_448b7,
    __rollback: __uninitialized_move_LeafNode_ptr_ecd8_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_448b7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_97f9c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d0270,
    __rollback: __uninitialized_move_4c0c_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d0270::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7dbfb(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_54b9c,
    __rollback: __uninitialized_move_f32_f32_ptr_8481_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_54b9c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5b342(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_df3b5,
    __rollback: __uninitialized_move_73a7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_df3b5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_65601(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_81409,
    __rollback: __uninitialized_move_Instruction_ptr_57f8_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_81409::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7ac30(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3a16c,
    __rollback: __uninitialized_move_const_Block_ptr_9a18_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3a16c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_efe86(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_15521,
    __rollback: __uninitialized_move_Label_ptr_62d1_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_15521::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d6574(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_269ce,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_31cc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_269ce::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9b216(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b1b67,
    __rollback: __uninitialized_move_3d69_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b1b67::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_02f43(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4a6f9,
    __rollback: __uninitialized_move_LiftoffVarState_1ddc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4a6f9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3928b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3b8f5,
    __rollback: __uninitialized_move_V_Any_V_Any_ptr_67b7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3b8f5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_01215(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4f5a3,
    __rollback: __uninitialized_move_Interval_5a16_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4f5a3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4035e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_fca3d,
    __rollback: __uninitialized_move_306e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_fca3d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5ae5c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_1508f,
    __rollback: __uninitialized_move_BasicBlock_ptr_88bf_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_1508f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e448e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a4ddd,
    __rollback: __uninitialized_move_Handle_Object_9f8f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a4ddd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f54fd(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7c3a2,
    __rollback: __uninitialized_move_V_Boolean_c299_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7c3a2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d7a18(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e4b1f,
    __rollback: __uninitialized_move_V_Word32_f28a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e4b1f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_da011(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_020ed,
    __rollback: __uninitialized_move_Slot_Slot_ptr_497b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_020ed::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a9f2c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b37fb,
    __rollback: __uninitialized_move_ControlNode_ptr_5787_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b37fb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_98635(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d40e3,
    __rollback: __uninitialized_move_e808_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d40e3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c1177(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_53c37,
    __rollback: __uninitialized_move_LeafNode_ptr_c95a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_53c37::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_6c2e3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_df606,
    __rollback: __uninitialized_move_MapRef_598c_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_df606::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_baeb8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_74f58,
    __rollback: __uninitialized_move_Name_Name_ptr_019f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_74f58::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a4a3a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_640d7,
    __rollback: __uninitialized_move_Instr_Instr_ptr_3d04_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_640d7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ef6d7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0f590,
    __rollback: __uninitialized_move_LiftoffRegister_8f1d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0f590::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ae050(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_575c8,
    __rollback: __uninitialized_move_98b9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_575c8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a1942(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_83668,
    __rollback: __uninitialized_move_LocalHeap_ptr_a724_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_83668::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d2924(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_25334,
    __rollback: __uninitialized_move_BasicBlock_ptr_82eb_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_25334::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0c936(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_11f34,
    __rollback: __uninitialized_move_092e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_11f34::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_70d69(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3e812,
    __rollback: __uninitialized_move_TranslatedValue_383f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3e812::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_2d0d0(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3c775,
    __rollback: __uninitialized_move_37f2_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3c775::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_8cfca(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5626e,
    __rollback: __uninitialized_move_ValueType_eb35_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5626e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_55fac(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_ee818,
    __rollback: __uninitialized_move_c54e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_ee818::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_60314(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a3f10,
    __rollback: __uninitialized_move_2c7c_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a3f10::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_330d2(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a2a3b,
    __rollback: __uninitialized_move_u32_u32_ptr_8f25_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a2a3b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9e7b4(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_867d9,
    __rollback: __uninitialized_move_DotCandidate_67c4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_867d9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e7f75(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d4d7b,
    __rollback: __uninitialized_move_5d5a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d4d7b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ff86d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_647ea,
    __rollback: __uninitialized_move_c90d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_647ea::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_dc852(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8628c,
    __rollback: __uninitialized_move_cce6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8628c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1d2a4(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_119a5,
    __rollback: __uninitialized_move_Tagged_Map_72fc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_119a5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_66a12(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e79fa,
    __rollback: __uninitialized_move_MachineType_988d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e79fa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ac350(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_67824,
    __rollback: __uninitialized_move_V_HeapObject_fbf8_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_67824::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_476b5(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_58c26,
    __rollback: __uninitialized_move_Case_Case_ptr_68ef_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_58c26::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b92e6(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_96e4d,
    __rollback: __uninitialized_move_6124_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_96e4d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c024c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_17d14,
    __rollback: __uninitialized_move_4fbf_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_17d14::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f6034(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_71dc3,
    __rollback: __uninitialized_move_757b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_71dc3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_edfab(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d6e15,
    __rollback: __uninitialized_move_V_Number_ee65_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d6e15::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5d672(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d7a0e,
    __rollback: __uninitialized_move_dd57_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d7a0e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b39c3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c3e70,
    __rollback: __uninitialized_move_Block_ptr_e66a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c3e70::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_da51b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0f3b8,
    __rollback: __uninitialized_move_1a0e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0f3b8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_69850(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_027c1,
    __rollback: __uninitialized_move_Type_Type_ptr_a497_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_027c1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e3ebb(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_15e14,
    __rollback: __uninitialized_move_MapRef_fac9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_15e14::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_54922(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_73ce5,
    __rollback: __uninitialized_move_CallTarget_c4e0_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_73ce5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9725b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_ddd07,
    __rollback: __uninitialized_move_dc3d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_ddd07::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ee9fb(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_69049,
    __rollback: __uninitialized_move_V_String__c91e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_69049::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_31bb6(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_98bde,
    __rollback: __uninitialized_move_V_Float64_7c9a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_98bde::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a0117(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_01af0,
    __rollback: __uninitialized_move_Node_ptr_444d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_01af0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_13c60(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7f991,
    __rollback: __uninitialized_move_Vector_const_u8_0f99_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7f991::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_16e1e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_741fb,
    __rollback: __uninitialized_move_TranslatedFrame_4cb4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_741fb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_03b52(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e0e8f,
    __rollback: __uninitialized_move_Snapshot_0754_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e0e8f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_efe68(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_66519,
    __rollback: __uninitialized_move_V_WasmFuncRef_81f7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_66519::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b43b2(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b1f96,
    __rollback: __uninitialized_move_18ea_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b1f96::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ff8f6(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_6d048,
    __rollback: __uninitialized_move_FrameSummary_c92a_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_6d048::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7ed1d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d62b4,
    __rollback: __uninitialized_move_JsonProperty_59b7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d62b4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1e0d7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_91618,
    __rollback: __uninitialized_move_bool_bool_ptr_defd_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_91618::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_fdbc8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_48464,
    __rollback: __uninitialized_move_e184_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_48464::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_7c636(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3f34a,
    __rollback: __uninitialized_move_V_Word64_2ccc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3f34a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c52b5(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_37528,
    __rollback: __uninitialized_move_ValueNode_ptr_1952_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_37528::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_91645(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_393c1,
    __rollback: __uninitialized_move_8522_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_393c1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_fb13a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_86118,
    __rollback: __uninitialized_move_ParallelItem_ptr_4cbd_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_86118::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_8f313(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_13bfe,
    __rollback: __uninitialized_move_i32_2679_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_13bfe::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1d17a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5c93f,
    __rollback: __uninitialized_move_OpIndex_d2e7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5c93f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f237f(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_9aaf4,
    __rollback: __uninitialized_move_Value_Value_ptr_c59e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_9aaf4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f2b3b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_52af6,
    __rollback: __uninitialized_move_Handle_Map_89c1_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_52af6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_21a44(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_fcf30,
    __rollback: __uninitialized_move_Tagged_String__2115_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_fcf30::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b203c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a6882,
    __rollback: __uninitialized_move_Edge_Edge_ptr_2c4d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a6882::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_bf553(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_71b9f,
    __rollback: __uninitialized_move_V_BigInt_a04e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_71b9f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f5758(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_eb258,
    __rollback: __uninitialized_move_Tagged_String__c3f9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_eb258::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_023cc(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a5b6a,
    __rollback: __uninitialized_move_Snapshot_c3f5_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a5b6a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_022a2(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a8e0d,
    __rollback: __uninitialized_move_4d5e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a8e0d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4f8b0(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_860a1,
    __rollback: __uninitialized_move_AddressRegion_d533_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_860a1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_5b1e3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f16b4,
    __rollback: __uninitialized_move_Tree_ptr_66ce_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f16b4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9769e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b9e94,
    __rollback: __uninitialized_move_i8_i8_ptr_i8_ptr_c3af_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b9e94::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f714e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a8790,
    __rollback: __uninitialized_move_a141_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a8790::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d918e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8b5dd,
    __rollback: __uninitialized_move_Move_Move_ptr_52cc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8b5dd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c968e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f5fe9,
    __rollback: __uninitialized_move_d71b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f5fe9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_216b7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5a386,
    __rollback: __uninitialized_move_0898_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5a386::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_6fecc(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_fad83,
    __rollback: __uninitialized_move_e61d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_fad83::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_559e9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_82a6d,
    __rollback: __uninitialized_move_bbd6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_82a6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a8bed(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_73065,
    __rollback: __uninitialized_move_f64_f64_ptr_c268_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_73065::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f5e66(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_6ba94,
    __rollback: __uninitialized_move_Value_Value_ptr_08b4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_6ba94::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_db734(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_70525,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_baa3_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_70525::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f372f(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_9ea8d,
    __rollback: __uninitialized_move_V_Smi_V_Smi_ptr_28fe_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_9ea8d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ac5ef(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d47a2,
    __rollback: __uninitialized_move_V_Object_5942_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d47a2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_652b8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_da31f,
    __rollback: __uninitialized_move_CharacterRange_caf4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_da31f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e7032(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_70f6d,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_b33e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_70f6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3930f(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_2eb8a,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_9389_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_2eb8a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_46467(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_cea3a,
    __rollback: __uninitialized_move_i32_i32_ptr_f0d2_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_cea3a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c581e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_35a7a,
    __rollback: __uninitialized_move_f5b2_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_35a7a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a52fc(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a36ed,
    __rollback: __uninitialized_move_usize_usize_ptr_3e91_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a36ed::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ebb7b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_42424,
    __rollback: __uninitialized_move_ExportClauseData_aad4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_42424::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e00e9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f1783,
    __rollback: __uninitialized_move_ReplacementPart_1fcd_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f1783::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3c8aa(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_47a94,
    __rollback: __uninitialized_move_Block_ptr_60d5_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_47a94::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d6848(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_567b1,
    __rollback: __uninitialized_move_AddressRegion_79bb_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_567b1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_70b65(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_2a07d,
    __rollback: __uninitialized_copy_MachineType_18a0_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_2a07d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1fb40(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b981c,
    __rollback: __uninitialized_copy_Value_755b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b981c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f1e4b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_dc059,
    __rollback: __uninitialized_copy_Value_0ec6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_dc059::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_06ecd(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_38a4b,
    __rollback: __uninitialized_copy_CallTarget_c2f3_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_38a4b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_74580(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_1f674,
    __rollback: __uninitialized_copy_OpIndex_ae80_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_1f674::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_94995(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a5bd3,
    __rollback: __uninitialized_copy_OpIndex_705d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a5bd3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_733b8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_321bb,
    __rollback: __uninitialized_copy_const_Block_ptr_a1c5_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_321bb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_bbf2c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_afaaa,
    __rollback: __uninitialized_copy_OpIndex_5812_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_afaaa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_debdc(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_192be,
    __rollback: __uninitialized_copy_e282_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_192be::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_2df04(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_175fa,
    __rollback: __uninitialized_copy_ValueNode_ptr_c271_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_175fa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a5ae8(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5ac33,
    __rollback: __uninitialized_copy_u8_u8_ptr_u8_ptr_b2d9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5ac33::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_bdbcc(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c563d,
    __rollback: __uninitialized_copy_u32_u32_ptr_407f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c563d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b8e4f(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a5f09,
    __rollback: __uninitialized_copy_ValueType_94ba_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a5f09::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_896d9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_fd8a5,
    __rollback: __uninitialized_copy_u16_8e64_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_fd8a5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_05b06(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7f8f6,
    __rollback: __uninitialized_copy_ShuffleWindow_1590_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7f8f6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c63e4(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_571ef,
    __rollback: __uninitialized_copy_ValueNode_ptr_7af7_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_571ef::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b3f05(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_b1bb0,
    __rollback: __uninitialized_copy_LiftoffVarState_a329_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_b1bb0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_49d4d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_84a75,
    __rollback: __uninitialized_copy_0f78_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_84a75::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d6d44(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_10699,
    __rollback: __uninitialized_copy_Instr_Instr_ptr_4dd5_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_10699::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_8ce0b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_ed993,
    __rollback: __uninitialized_copy_ValueType_7442_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_ed993::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0db7b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_af40f,
    __rollback: __uninitialized_copy_Case_Case_ptr_0dd4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_af40f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_27523(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_2770f,
    __rollback: __uninitialized_copy_ValueType_8ee4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_2770f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_749f7(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4a609,
    __rollback: __uninitialized_copy_Node_ptr_67f6_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4a609::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d330b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8df7c,
    __rollback: deque_pair_Tagged_String__i32___add_back_capacity_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8df7c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c23cf(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_726c0,
    __rollback: string___init_with_sentinel_e99f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_726c0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_506f1(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c1e83,
    __rollback: string___init_with_sentinel_43d2_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c1e83::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1b1b9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_60878,
    __rollback: string___init_with_sentinel_const_i8_ptr_const_i8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_60878::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_14875(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_3b5b2,
    __rollback: string___init_with_sentinel_31e3_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_3b5b2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ceada(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_92412,
    __rollback: u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_92412::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0bd6b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_86a94,
    __rollback: u16string___init_with_size_u16_ptr_u16_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_86a94::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_6a157(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7f7e2,
    __rollback: string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7f7e2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_6c3bf(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f9268,
    __rollback: string___init_with_size_cd14_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f9268::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_4e858(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8de3d,
    __rollback: string___init_with_size_db41_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8de3d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e656(
    ret: *mut __exception_guard_noexceptions_8cbd,
    __rollback: _AllocatorDestroyRangeReverse_d407,
) {
    *ret = __exception_guard_noexceptions_8cbd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_dba3(
    ret: *mut __exception_guard_noexceptions_b160,
    __rollback: _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr,
) {
    *ret = __exception_guard_noexceptions_b160::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_bdf3(
    ret: *mut __exception_guard_noexceptions_3d20,
    __rollback: _AllocatorDestroyRangeReverse_3f28,
) {
    *ret = __exception_guard_noexceptions_3d20::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5781(
    ret: *mut __exception_guard_noexceptions_4f79,
    __rollback: _AllocatorDestroyRangeReverse_906b,
) {
    *ret = __exception_guard_noexceptions_4f79::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9040(
    ret: *mut __exception_guard_noexceptions_cafe,
    __rollback: _AllocatorDestroyRangeReverse_5547,
) {
    *ret = __exception_guard_noexceptions_cafe::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d0b1(
    ret: *mut __exception_guard_noexceptions_e8ac,
    __rollback: _AllocatorDestroyRangeReverse_1254,
) {
    *ret = __exception_guard_noexceptions_e8ac::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_917f(
    ret: *mut __exception_guard_noexceptions_fe4a,
    __rollback: _AllocatorDestroyRangeReverse_62fe,
) {
    *ret = __exception_guard_noexceptions_fe4a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6ff0(
    ret: *mut __exception_guard_noexceptions_c7ba,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr,
) {
    *ret = __exception_guard_noexceptions_c7ba::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_77a0(
    ret: *mut __exception_guard_noexceptions_9e1a,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr,
) {
    *ret = __exception_guard_noexceptions_9e1a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8e83(
    ret: *mut __exception_guard_noexceptions_c95c,
    __rollback: _AllocatorDestroyRangeReverse_e735,
) {
    *ret = __exception_guard_noexceptions_c95c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_70df(
    ret: *mut __exception_guard_noexceptions_19c7,
    __rollback: _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr,
) {
    *ret = __exception_guard_noexceptions_19c7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4112(
    ret: *mut __exception_guard_noexceptions_fdfd,
    __rollback: _AllocatorDestroyRangeReverse_3032,
) {
    *ret = __exception_guard_noexceptions_fdfd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9994(
    ret: *mut __exception_guard_noexceptions_35df,
    __rollback: _AllocatorDestroyRangeReverse_9ea0,
) {
    *ret = __exception_guard_noexceptions_35df::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5ae9(
    ret: *mut __exception_guard_noexceptions_1ca3,
    __rollback: _AllocatorDestroyRangeReverse_d94d,
) {
    *ret = __exception_guard_noexceptions_1ca3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_307d(
    ret: *mut __exception_guard_noexceptions_c162,
    __rollback: _AllocatorDestroyRangeReverse_d753,
) {
    *ret = __exception_guard_noexceptions_c162::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_416e(
    ret: *mut __exception_guard_noexceptions_3aaf,
    __rollback: _AllocatorDestroyRangeReverse_6399,
) {
    *ret = __exception_guard_noexceptions_3aaf::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e30a(
    ret: *mut __exception_guard_noexceptions_81a8,
    __rollback: _AllocatorDestroyRangeReverse_96f7,
) {
    *ret = __exception_guard_noexceptions_81a8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6294(
    ret: *mut __exception_guard_noexceptions_d2d9,
    __rollback: _AllocatorDestroyRangeReverse_7c97,
) {
    *ret = __exception_guard_noexceptions_d2d9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ee80(
    ret: *mut __exception_guard_noexceptions_a2db,
    __rollback: _AllocatorDestroyRangeReverse_f189,
) {
    *ret = __exception_guard_noexceptions_a2db::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9012(
    ret: *mut __exception_guard_noexceptions_58a7,
    __rollback: _AllocatorDestroyRangeReverse_8871,
) {
    *ret = __exception_guard_noexceptions_58a7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3966(
    ret: *mut __exception_guard_noexceptions_018f,
    __rollback: _AllocatorDestroyRangeReverse_be29,
) {
    *ret = __exception_guard_noexceptions_018f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a368(
    ret: *mut __exception_guard_noexceptions_6604,
    __rollback: _AllocatorDestroyRangeReverse_3b88,
) {
    *ret = __exception_guard_noexceptions_6604::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4698(
    ret: *mut __exception_guard_noexceptions_ab8e,
    __rollback: _AllocatorDestroyRangeReverse_17d7,
) {
    *ret = __exception_guard_noexceptions_ab8e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_bce6(
    ret: *mut __exception_guard_noexceptions_6ad7,
    __rollback: _AllocatorDestroyRangeReverse_fd7b,
) {
    *ret = __exception_guard_noexceptions_6ad7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_da63(
    ret: *mut __exception_guard_noexceptions_55dc,
    __rollback: _AllocatorDestroyRangeReverse_fb8e,
) {
    *ret = __exception_guard_noexceptions_55dc::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4e66(
    ret: *mut __exception_guard_noexceptions_4cea,
    __rollback: _AllocatorDestroyRangeReverse_734f,
) {
    *ret = __exception_guard_noexceptions_4cea::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_de8a(
    ret: *mut __exception_guard_noexceptions_f608,
    __rollback: _AllocatorDestroyRangeReverse_0d1d,
) {
    *ret = __exception_guard_noexceptions_f608::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cb12(
    ret: *mut __exception_guard_noexceptions_dd38,
    __rollback: _AllocatorDestroyRangeReverse_3108,
) {
    *ret = __exception_guard_noexceptions_dd38::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ce49(
    ret: *mut __exception_guard_noexceptions_1b82,
    __rollback: _AllocatorDestroyRangeReverse_70a9,
) {
    *ret = __exception_guard_noexceptions_1b82::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_338d(
    ret: *mut __exception_guard_noexceptions_f0af,
    __rollback: _AllocatorDestroyRangeReverse_aee9,
) {
    *ret = __exception_guard_noexceptions_f0af::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_10c3(
    ret: *mut __exception_guard_noexceptions_cc1c,
    __rollback: _AllocatorDestroyRangeReverse_767f,
) {
    *ret = __exception_guard_noexceptions_cc1c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_528a(
    ret: *mut __exception_guard_noexceptions_a555,
    __rollback: _AllocatorDestroyRangeReverse_dd73,
) {
    *ret = __exception_guard_noexceptions_a555::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e9ca(
    ret: *mut __exception_guard_noexceptions_59f0,
    __rollback: _AllocatorDestroyRangeReverse_2fbb,
) {
    *ret = __exception_guard_noexceptions_59f0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c713(
    ret: *mut __exception_guard_noexceptions_1131,
    __rollback: _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
) {
    *ret = __exception_guard_noexceptions_1131::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e8dd(
    ret: *mut __exception_guard_noexceptions_64f1,
    __rollback: _AllocatorDestroyRangeReverse_c8b2,
) {
    *ret = __exception_guard_noexceptions_64f1::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_46f1(
    ret: *mut __exception_guard_noexceptions_d46c,
    __rollback: _AllocatorDestroyRangeReverse_bf10,
) {
    *ret = __exception_guard_noexceptions_d46c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8a39(
    ret: *mut __exception_guard_noexceptions_4ad5,
    __rollback: _AllocatorDestroyRangeReverse_54c5,
) {
    *ret = __exception_guard_noexceptions_4ad5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b29c(
    ret: *mut __exception_guard_noexceptions_7b08,
    __rollback: _AllocatorDestroyRangeReverse_7606,
) {
    *ret = __exception_guard_noexceptions_7b08::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e696(
    ret: *mut __exception_guard_noexceptions_a4f5,
    __rollback: _AllocatorDestroyRangeReverse_d4e8,
) {
    *ret = __exception_guard_noexceptions_a4f5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a361(
    ret: *mut __exception_guard_noexceptions_a84c,
    __rollback: _AllocatorDestroyRangeReverse_8336,
) {
    *ret = __exception_guard_noexceptions_a84c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6ef1(
    ret: *mut __exception_guard_noexceptions_df64,
    __rollback: _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr,
) {
    *ret = __exception_guard_noexceptions_df64::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fe22(
    ret: *mut __exception_guard_noexceptions_eff9,
    __rollback: _AllocatorDestroyRangeReverse_fb76,
) {
    *ret = __exception_guard_noexceptions_eff9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_782b(
    ret: *mut __exception_guard_noexceptions_4a0b,
    __rollback: _AllocatorDestroyRangeReverse_f658,
) {
    *ret = __exception_guard_noexceptions_4a0b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a062(
    ret: *mut __exception_guard_noexceptions_3fb7,
    __rollback: _AllocatorDestroyRangeReverse_13b5,
) {
    *ret = __exception_guard_noexceptions_3fb7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_eac1(
    ret: *mut __exception_guard_noexceptions_b9a3,
    __rollback: _AllocatorDestroyRangeReverse_2a0f,
) {
    *ret = __exception_guard_noexceptions_b9a3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3af9(
    ret: *mut __exception_guard_noexceptions_9356,
    __rollback: _AllocatorDestroyRangeReverse_6a84,
) {
    *ret = __exception_guard_noexceptions_9356::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_64a0(
    ret: *mut __exception_guard_noexceptions_1c89,
    __rollback: _AllocatorDestroyRangeReverse_f7b5,
) {
    *ret = __exception_guard_noexceptions_1c89::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4112__AllocatorDestroyRangeReverse_41dc(
    ret: *mut __exception_guard_noexceptions_db9f,
    __rollback: _AllocatorDestroyRangeReverse_41dc,
) {
    *ret = __exception_guard_noexceptions_db9f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_17c1(
    ret: *mut __exception_guard_noexceptions_d2ce,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr,
) {
    *ret = __exception_guard_noexceptions_d2ce::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e80d(
    ret: *mut __exception_guard_noexceptions_e55a,
    __rollback: _AllocatorDestroyRangeReverse_2c07,
) {
    *ret = __exception_guard_noexceptions_e55a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fa60(
    ret: *mut __exception_guard_noexceptions_22ad,
    __rollback: _AllocatorDestroyRangeReverse_3624,
) {
    *ret = __exception_guard_noexceptions_22ad::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b68f(
    ret: *mut __exception_guard_noexceptions_a05c,
    __rollback: _AllocatorDestroyRangeReverse_a5f8,
) {
    *ret = __exception_guard_noexceptions_a05c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5e2b(
    ret: *mut __exception_guard_noexceptions_3991,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_03074,
) {
    *ret = __exception_guard_noexceptions_3991::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_bcca(
    ret: *mut __exception_guard_noexceptions_4664,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_c4cd3,
) {
    *ret = __exception_guard_noexceptions_4664::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e6f9(
    ret: *mut __exception_guard_noexceptions_28ba,
    __rollback: _AllocatorDestroyRangeReverse_b4e1,
) {
    *ret = __exception_guard_noexceptions_28ba::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1cc1(
    ret: *mut __exception_guard_noexceptions_9a24,
    __rollback: _AllocatorDestroyRangeReverse_44dd,
) {
    *ret = __exception_guard_noexceptions_9a24::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0aa1(
    ret: *mut __exception_guard_noexceptions_321f,
    __rollback: _AllocatorDestroyRangeReverse_1f3a,
) {
    *ret = __exception_guard_noexceptions_321f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f421(
    ret: *mut __exception_guard_noexceptions_8762,
    __rollback: _AllocatorDestroyRangeReverse_0e3e,
) {
    *ret = __exception_guard_noexceptions_8762::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ff2d(
    ret: *mut __exception_guard_noexceptions_0ae0,
    __rollback: _AllocatorDestroyRangeReverse_8016,
) {
    *ret = __exception_guard_noexceptions_0ae0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_961a(
    ret: *mut __exception_guard_noexceptions_6d64,
    __rollback: _AllocatorDestroyRangeReverse_ed30,
) {
    *ret = __exception_guard_noexceptions_6d64::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9875(
    ret: *mut __exception_guard_noexceptions_2f67,
    __rollback: _AllocatorDestroyRangeReverse_939f,
) {
    *ret = __exception_guard_noexceptions_2f67::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2437(
    ret: *mut __exception_guard_noexceptions_b74b,
    __rollback: _AllocatorDestroyRangeReverse_b2be,
) {
    *ret = __exception_guard_noexceptions_b74b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_139c(
    ret: *mut __exception_guard_noexceptions_88ac,
    __rollback: _AllocatorDestroyRangeReverse_98d5,
) {
    *ret = __exception_guard_noexceptions_88ac::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_76da(
    ret: *mut __exception_guard_noexceptions_fc3e,
    __rollback: _AllocatorDestroyRangeReverse_a3b7,
) {
    *ret = __exception_guard_noexceptions_fc3e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cb9f(
    ret: *mut __exception_guard_noexceptions_ade1,
    __rollback: _AllocatorDestroyRangeReverse_bb55,
) {
    *ret = __exception_guard_noexceptions_ade1::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b8eb(
    ret: *mut __exception_guard_noexceptions_d8ae,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9,
) {
    *ret = __exception_guard_noexceptions_d8ae::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4472(
    ret: *mut __exception_guard_noexceptions_969e,
    __rollback: _AllocatorDestroyRangeReverse_e20c,
) {
    *ret = __exception_guard_noexceptions_969e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8b37(
    ret: *mut __exception_guard_noexceptions_fadc,
    __rollback: _AllocatorDestroyRangeReverse_362c,
) {
    *ret = __exception_guard_noexceptions_fadc::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d89d(
    ret: *mut __exception_guard_noexceptions_f733,
    __rollback: _AllocatorDestroyRangeReverse_dd4f,
) {
    *ret = __exception_guard_noexceptions_f733::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d269(
    ret: *mut __exception_guard_noexceptions_6ffd,
    __rollback: _AllocatorDestroyRangeReverse_9405,
) {
    *ret = __exception_guard_noexceptions_6ffd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_91b4(
    ret: *mut __exception_guard_noexceptions_c52f,
    __rollback: _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr,
) {
    *ret = __exception_guard_noexceptions_c52f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b7ca(
    ret: *mut __exception_guard_noexceptions_c8e0,
    __rollback: _AllocatorDestroyRangeReverse_e708,
) {
    *ret = __exception_guard_noexceptions_c8e0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0d96(
    ret: *mut __exception_guard_noexceptions_390d,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr,
) {
    *ret = __exception_guard_noexceptions_390d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c69d(
    ret: *mut __exception_guard_noexceptions_47ca,
    __rollback: _AllocatorDestroyRangeReverse_25e3,
) {
    *ret = __exception_guard_noexceptions_47ca::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f2dd(
    ret: *mut __exception_guard_noexceptions_6a3e,
    __rollback: _AllocatorDestroyRangeReverse_e867,
) {
    *ret = __exception_guard_noexceptions_6a3e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e54b(
    ret: *mut __exception_guard_noexceptions_2107,
    __rollback: _AllocatorDestroyRangeReverse_b8e0,
) {
    *ret = __exception_guard_noexceptions_2107::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_785d(
    ret: *mut __exception_guard_noexceptions_3dec,
    __rollback: _AllocatorDestroyRangeReverse_5dbb,
) {
    *ret = __exception_guard_noexceptions_3dec::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0e5f(
    ret: *mut __exception_guard_noexceptions_c0d2,
    __rollback: _AllocatorDestroyRangeReverse_ae76,
) {
    *ret = __exception_guard_noexceptions_c0d2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a24e(
    ret: *mut __exception_guard_noexceptions_e8f6,
    __rollback: _AllocatorDestroyRangeReverse_42b3,
) {
    *ret = __exception_guard_noexceptions_e8f6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_adf3(
    ret: *mut __exception_guard_noexceptions_bf9c,
    __rollback: _AllocatorDestroyRangeReverse_a9c7,
) {
    *ret = __exception_guard_noexceptions_bf9c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_497d(
    ret: *mut __exception_guard_noexceptions_305e,
    __rollback: _AllocatorDestroyRangeReverse_b52f,
) {
    *ret = __exception_guard_noexceptions_305e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_be14(
    ret: *mut __exception_guard_noexceptions_21f9,
    __rollback: _AllocatorDestroyRangeReverse_84db,
) {
    *ret = __exception_guard_noexceptions_21f9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3025(
    ret: *mut __exception_guard_noexceptions_e5c4,
    __rollback: _AllocatorDestroyRangeReverse_f265,
) {
    *ret = __exception_guard_noexceptions_e5c4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b168(
    ret: *mut __exception_guard_noexceptions_a98e,
    __rollback: _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr,
) {
    *ret = __exception_guard_noexceptions_a98e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_29ef(
    ret: *mut __exception_guard_noexceptions_45b9,
    __rollback: _AllocatorDestroyRangeReverse_28cc,
) {
    *ret = __exception_guard_noexceptions_45b9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_aee1(
    ret: *mut __exception_guard_noexceptions_c7d1,
    __rollback: _AllocatorDestroyRangeReverse_e4d4,
) {
    *ret = __exception_guard_noexceptions_c7d1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_77c4d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ad4ae,
    __rollback: __Cr_vector_Entry___destroy_vector_bc125,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ad4ae::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ace85(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_395af,
    __rollback: __Cr_vector_Entry___destroy_vector_67069,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_395af::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1fa9c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_48bb5,
    __rollback: vector_i8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_48bb5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ea25e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_443d4,
    __rollback: __Cr_vector_u16___destroy_vector_bc3d8,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_443d4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e0f41(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b2a77,
    __rollback: vector_const_i8_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b2a77::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d9cf0(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_0416c,
    __rollback: vector_const_CompilationDependency_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_0416c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f2edc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_57d77,
    __rollback: SpaceStates___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_57d77::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_33d17(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_675dd,
    __rollback: vector_f64___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_675dd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5dc48(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_99f3c,
    __rollback: vector_f32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_99f3c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_64cad(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_30469,
    __rollback: vector_MeasureUnit___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_30469::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0b890(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_68196,
    __rollback: vector_UnicodeString___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_68196::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4dabf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_30861,
    __rollback: vector_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_30861::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_58012(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8d8d4,
    __rollback: vector_isize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8d8d4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ed862(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_172bf,
    __rollback: vector_i16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_172bf::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ee6e3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_24b39,
    __rollback: vector_e9c6___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_24b39::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_291d9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3d1af,
    __rollback: vector_87f0___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3d1af::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e0b7a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_10967,
    __rollback: vector_csub_match___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_10967::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_32276(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6faa3,
    __rollback: vector_pair_span_const_u8_span_const_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6faa3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0982f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_39243,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_30242,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_39243::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_48170(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2232a,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_708b7,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2232a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6fd00(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5c1d3,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_cfd58,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5c1d3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b9339(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c8184,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_51a7c,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c8184::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e33f9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8b157,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_ba4d1,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8b157::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3115a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_32e77,
    __rollback: __Cr_vector_pair_span_const_u8_member___destroy_vector_941db,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_32e77::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c0d79(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_295e6,
    __rollback: vector_pair_string_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_295e6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_505c8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b4a1f,
    __rollback: vector_pair_u32_u32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b4a1f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_21a2b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_954e7,
    __rollback: vector_pair_usize_const_i8_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_954e7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bee07(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dc623,
    __rollback: vector_1435___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dc623::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_402c1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e5883,
    __rollback: __Cr_vector_pair_fn_void_ptr___destroy_vector_d9dd5,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e5883::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_fd1d5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2c209,
    __rollback: vector_shared_ptr_Global_Value___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2c209::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7f776(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e30bc,
    __rollback: vector_shared_ptr_StackFrame___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e30bc::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7df6d,
    __rollback: vector_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7df6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ce9cf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_48a37,
    __rollback: vector_c426___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_48a37::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_fe3a7(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7a29d,
    __rollback: vector_a11f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7a29d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ddc38(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9df9f,
    __rollback: vector_vector_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9df9f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_100f0(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_cc52a,
    __rollback: vector_vector_u16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_cc52a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c4124(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_99c06,
    __rollback: vector_vector_Node_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_99c06::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8009e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6d70d,
    __rollback: vector_vector_ValueType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6d70d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_eae69,
    __rollback: vector_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_eae69::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_52396(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3f74f,
    __rollback: vector_u32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3f74f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4b946(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_64a89,
    __rollback: __Cr_vector_u16___destroy_vector_e7d20,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_64a89::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1f73b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_bde6d,
    __rollback: vector_Allocation___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_bde6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_69de9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ca28a,
    __rollback: vector_CpuProfileDeoptFrame___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ca28a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b12ac(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_31c66,
    __rollback: vector_LineTick___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_31c66::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_62855(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_429ec,
    __rollback: vector_SmallVector_OpIndex_2___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_429ec::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5434c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_acff5,
    __rollback: vector_UniqueArray_i8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_acff5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d5a8a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_872ea,
    __rollback: vector_PatternItem___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_872ea::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a2bc5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ab507,
    __rollback: vector_PatternMap___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ab507::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5daa3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9ff21,
    __rollback: ProfileStackTrace___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9ff21::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_16384(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_66e4a,
    __rollback: vector_CoverageBlock___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_66e4a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2cbf8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4bb67,
    __rollback: vector_DeoptimizationLiteral___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4bb67::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ac7cd(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_65bba,
    __rollback: vector_d3c3___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_65bba::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_be725(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9da7f,
    __rollback: vector_DirectHandleUnchecked_Object___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9da7f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_09a73(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d346e,
    __rollback: vector_bd4b___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d346e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c6815(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7cb69,
    __rollback: vector_BuiltinLookupEntry___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7cb69::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_443c9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1d6b4,
    __rollback: vector_LayoutDescription___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1d6b4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1f88d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_70847,
    __rollback: vector_ICInfo___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_70847::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c8184(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_30298,
    __rollback: vector_LocalUnchecked_Message___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_30298::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f88b0(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_562b5,
    __rollback: vector_LocalUnchecked_Module___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_562b5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d87ed(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_24b27,
    __rollback: vector_LocalUnchecked_Value___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_24b27::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c50ad(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_833ea,
    __rollback: vector_MachineRepresentation___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_833ea::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7488f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_27acd,
    __rollback: vector_MutablePage_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_27acd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_45007(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_0d852,
    __rollback: PinnedObjects___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_0d852::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c8795(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b2cb9,
    __rollback: vector_PropertyDescriptor___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b2cb9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_87008(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_67a22,
    __rollback: vector_SerializeEmbedderFieldsCallback___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_67a22::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7c7ed(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b5e37,
    __rollback: vector_Tagged_Context___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b5e37::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_76bdd(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e94f2,
    __rollback: vector_CaseInfo___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e94f2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_14336(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4590e,
    __rollback: __Cr_vector_Node_ptr___destroy_vector_0366e,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4590e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3cb68(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f6db0,
    __rollback: vector_Type___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f6db0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e952e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dd453,
    __rollback: __Cr_vector_BasicBlock_ptr___destroy_vector_76232,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dd453::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ddd0e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_79f3b,
    __rollback: __Cr_vector_Variable_ptr___destroy_vector_da054,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_79f3b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_120fe(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_31f2d,
    __rollback: vector_LiftoffVarState___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_31f2d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4f48f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9d198,
    __rollback: vector_ModuleTypeIndex___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9d198::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b496a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9e9a4,
    __rollback: vector_ValueType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9e9a4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_eaacc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c2720,
    __rollback: vector_WasmCode_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c2720::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_09380(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_bd3bd,
    __rollback: vector_WasmExport___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_bd3bd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_47cf8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ebabc,
    __rollback: vector_WellKnownImport___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ebabc::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_632d1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_65fde,
    __rollback: vector_String16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_65fde::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1c80c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dd7cb,
    __rollback: vector_fn___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dd7cb::new(__rollback);
}
