//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::lib::__vector::vector_bool::vector_bool___destroy_vector;
use crate::lib::future::__make_async_assoc_state_i32_3d77_Lambda;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Chunk___destroy_vector_b5a7d, vector_CustomSpaceIndex___destroy_vector,
    vector_DirectHandleUnchecked_String____destroy_vector, vector_MachineType___destroy_vector,
    vector_MemoryRange___destroy_vector, vector_NumberFormatSpan___destroy_vector,
    vector_Tagged_Object___destroy_vector, vector_Value___destroy_vector, vector_i8_ptr___destroy_vector,
    vector_pair_i32_i32___destroy_vector, vector_usize_StrongRootAllocator_usize___destroy_vector,
    vector_void_ptr___destroy_vector,
};
use crate::src::torque::copies::lib::__vector::vector::{
    vector_Symbol_ptr___destroy_vector, vector_vector_string___destroy_vector,
};
use crate::test_::shared::copies::lib::__vector::vector::{
    vector_HeapEntry_ptr___destroy_vector, vector_vector_i32___destroy_vector,
};
use crate::test_::unittests::copies::lib::__hash_table::__hash_table_89cd___copy_construct_Lambda;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_00c8, _AllocatorDestroyRangeReverse_0181, _AllocatorDestroyRangeReverse_02cd,
    _AllocatorDestroyRangeReverse_045f, _AllocatorDestroyRangeReverse_05d1, _AllocatorDestroyRangeReverse_0809,
    _AllocatorDestroyRangeReverse_0863, _AllocatorDestroyRangeReverse_0dd7, _AllocatorDestroyRangeReverse_0dd9,
    _AllocatorDestroyRangeReverse_0e1a, _AllocatorDestroyRangeReverse_0e41, _AllocatorDestroyRangeReverse_0efc,
    _AllocatorDestroyRangeReverse_10f5, _AllocatorDestroyRangeReverse_13d7, _AllocatorDestroyRangeReverse_1653,
    _AllocatorDestroyRangeReverse_1715, _AllocatorDestroyRangeReverse_1794, _AllocatorDestroyRangeReverse_1aa0,
    _AllocatorDestroyRangeReverse_1cd5, _AllocatorDestroyRangeReverse_1f30, _AllocatorDestroyRangeReverse_2159,
    _AllocatorDestroyRangeReverse_22c7, _AllocatorDestroyRangeReverse_2329, _AllocatorDestroyRangeReverse_23b1,
    _AllocatorDestroyRangeReverse_2d4f, _AllocatorDestroyRangeReverse_2f12, _AllocatorDestroyRangeReverse_3036,
    _AllocatorDestroyRangeReverse_340c, _AllocatorDestroyRangeReverse_35db, _AllocatorDestroyRangeReverse_38bb,
    _AllocatorDestroyRangeReverse_3c3c, _AllocatorDestroyRangeReverse_3c96, _AllocatorDestroyRangeReverse_4099,
    _AllocatorDestroyRangeReverse_40e2, _AllocatorDestroyRangeReverse_425d, _AllocatorDestroyRangeReverse_4c28,
    _AllocatorDestroyRangeReverse_4c2f, _AllocatorDestroyRangeReverse_4cb2, _AllocatorDestroyRangeReverse_4f51,
    _AllocatorDestroyRangeReverse_4fa2, _AllocatorDestroyRangeReverse_5183, _AllocatorDestroyRangeReverse_51b3,
    _AllocatorDestroyRangeReverse_5313, _AllocatorDestroyRangeReverse_5362, _AllocatorDestroyRangeReverse_5553,
    _AllocatorDestroyRangeReverse_5627, _AllocatorDestroyRangeReverse_57ae, _AllocatorDestroyRangeReverse_5c43,
    _AllocatorDestroyRangeReverse_5cbb, _AllocatorDestroyRangeReverse_5eb5, _AllocatorDestroyRangeReverse_5f20,
    _AllocatorDestroyRangeReverse_620e, _AllocatorDestroyRangeReverse_6314, _AllocatorDestroyRangeReverse_63d1,
    _AllocatorDestroyRangeReverse_63e7, _AllocatorDestroyRangeReverse_64bd, _AllocatorDestroyRangeReverse_68ab,
    _AllocatorDestroyRangeReverse_69c6, _AllocatorDestroyRangeReverse_6cb2, _AllocatorDestroyRangeReverse_6eb6,
    _AllocatorDestroyRangeReverse_7005, _AllocatorDestroyRangeReverse_719b, _AllocatorDestroyRangeReverse_765c,
    _AllocatorDestroyRangeReverse_76d9, _AllocatorDestroyRangeReverse_770f, _AllocatorDestroyRangeReverse_786a,
    _AllocatorDestroyRangeReverse_79dc, _AllocatorDestroyRangeReverse_7b51, _AllocatorDestroyRangeReverse_7c13,
    _AllocatorDestroyRangeReverse_7da3, _AllocatorDestroyRangeReverse_7eda, _AllocatorDestroyRangeReverse_8061,
    _AllocatorDestroyRangeReverse_8081, _AllocatorDestroyRangeReverse_812b, _AllocatorDestroyRangeReverse_8258,
    _AllocatorDestroyRangeReverse_832a, _AllocatorDestroyRangeReverse_83f7, _AllocatorDestroyRangeReverse_846c,
    _AllocatorDestroyRangeReverse_8853, _AllocatorDestroyRangeReverse_893e, _AllocatorDestroyRangeReverse_89c1,
    _AllocatorDestroyRangeReverse_89c6, _AllocatorDestroyRangeReverse_89f9, _AllocatorDestroyRangeReverse_8b8b,
    _AllocatorDestroyRangeReverse_8c1b, _AllocatorDestroyRangeReverse_8c5e, _AllocatorDestroyRangeReverse_8cfe,
    _AllocatorDestroyRangeReverse_8d33, _AllocatorDestroyRangeReverse_8f5f, _AllocatorDestroyRangeReverse_906e,
    _AllocatorDestroyRangeReverse_918c, _AllocatorDestroyRangeReverse_9195, _AllocatorDestroyRangeReverse_9321,
    _AllocatorDestroyRangeReverse_9335, _AllocatorDestroyRangeReverse_9365, _AllocatorDestroyRangeReverse_93da,
    _AllocatorDestroyRangeReverse_9491, _AllocatorDestroyRangeReverse_968f, _AllocatorDestroyRangeReverse_9776,
    _AllocatorDestroyRangeReverse_997f, _AllocatorDestroyRangeReverse_9a08, _AllocatorDestroyRangeReverse_9b48,
    _AllocatorDestroyRangeReverse_9b64, _AllocatorDestroyRangeReverse_9da7, _AllocatorDestroyRangeReverse_9e43,
    _AllocatorDestroyRangeReverse_9f2a, _AllocatorDestroyRangeReverse_a0bb, _AllocatorDestroyRangeReverse_a0cf,
    _AllocatorDestroyRangeReverse_a6d2, _AllocatorDestroyRangeReverse_a8a8, _AllocatorDestroyRangeReverse_ab69,
    _AllocatorDestroyRangeReverse_ab7a, _AllocatorDestroyRangeReverse_ae96,
    _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr,
    _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr, _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr,
    _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr, _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr,
    _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr,
    _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr, _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr,
    _AllocatorDestroyRangeReverse_allocator_State_State_ptr,
    _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr,
    _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr, _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr,
    _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr,
    _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr, _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr,
    _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr, _AllocatorDestroyRangeReverse_b003,
    _AllocatorDestroyRangeReverse_b2e8, _AllocatorDestroyRangeReverse_b35a, _AllocatorDestroyRangeReverse_b649,
    _AllocatorDestroyRangeReverse_b661, _AllocatorDestroyRangeReverse_b6c8, _AllocatorDestroyRangeReverse_b95e,
    _AllocatorDestroyRangeReverse_bc38, _AllocatorDestroyRangeReverse_bcf8, _AllocatorDestroyRangeReverse_beaa,
    _AllocatorDestroyRangeReverse_c25d, _AllocatorDestroyRangeReverse_c3e3, _AllocatorDestroyRangeReverse_c61f,
    _AllocatorDestroyRangeReverse_c810, _AllocatorDestroyRangeReverse_cda7, _AllocatorDestroyRangeReverse_ce5a,
    _AllocatorDestroyRangeReverse_cf76, _AllocatorDestroyRangeReverse_cf78, _AllocatorDestroyRangeReverse_d0c0,
    _AllocatorDestroyRangeReverse_d103, _AllocatorDestroyRangeReverse_d467, _AllocatorDestroyRangeReverse_d6ec,
    _AllocatorDestroyRangeReverse_d726, _AllocatorDestroyRangeReverse_d880, _AllocatorDestroyRangeReverse_d8c1,
    _AllocatorDestroyRangeReverse_d947, _AllocatorDestroyRangeReverse_d958, _AllocatorDestroyRangeReverse_d96f,
    _AllocatorDestroyRangeReverse_dbe7, _AllocatorDestroyRangeReverse_dc4d, _AllocatorDestroyRangeReverse_ded5,
    _AllocatorDestroyRangeReverse_df2c, _AllocatorDestroyRangeReverse_e26f, _AllocatorDestroyRangeReverse_e5d7,
    _AllocatorDestroyRangeReverse_e8bc, _AllocatorDestroyRangeReverse_e991, _AllocatorDestroyRangeReverse_eb5d,
    _AllocatorDestroyRangeReverse_ee22, _AllocatorDestroyRangeReverse_f5ad, _AllocatorDestroyRangeReverse_f755,
    _AllocatorDestroyRangeReverse_fe70, __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_45892,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_76d9c,
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_85c6d,
    __uninitialized_copy_NonTrivial_i32_53ae_Lambda, __uninitialized_copy_NonTrivial_i32_cb05_Lambda,
    __uninitialized_copy_i32_6b19_Lambda, __uninitialized_copy_i32_i32_ptr_1574_Lambda,
    __uninitialized_default_construct_NonTrivial_i32_b774_Lambda, __uninitialized_default_construct_eed9_Lambda,
    __uninitialized_fill_NonTrivial_i32_d4ce_Lambda, __uninitialized_move_86ef_Lambda,
    __uninitialized_move_Float32_c063_Lambda, __uninitialized_move_Float32_e9cc_Lambda,
    __uninitialized_move_GenericKind_6bd8_Lambda, __uninitialized_move_LeafNode_ptr_2e87_Lambda,
    __uninitialized_move_LeafNode_ptr_7036_Lambda, __uninitialized_move_LeafNode_ptr_7439_Lambda,
    __uninitialized_move_LeafNode_ptr_be0b_Lambda, __uninitialized_move_LeafNode_ptr_dc90_Lambda,
    __uninitialized_move_NonTrivial_i32_573f_Lambda, __uninitialized_move_NonTrivial_i32_c92f_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_101b_Lambda, __uninitialized_move_TreeNodeBase_ptr_31c4_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_a093_Lambda, __uninitialized_move_TreeNodeBase_ptr_b52d_Lambda,
    __uninitialized_move_TreeNodeBase_ptr_f9be_Lambda, __uninitialized_move_a2a8_Lambda,
    __uninitialized_move_c845_Lambda, __uninitialized_move_u32_738e_Lambda,
    __uninitialized_move_unique_ptr_i32_d71b_Lambda, __uninitialized_move_usize_a5cf_Lambda,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_SharedOperator___destroy_vector_4222f, __Cr_vector_SharedOperator___destroy_vector_78228,
    __Cr_vector_TestCase___destroy_vector_29e7c, __Cr_vector_TestCase___destroy_vector_4914d,
    __Cr_vector_TestCase___destroy_vector_a8df2, __Cr_vector_TestCase___destroy_vector_e8d2e,
    __Cr_vector_Value___destroy_vector_8f960, vector_00e3___destroy_vector, vector_0429___destroy_vector,
    vector_0d6f___destroy_vector, vector_0e9d___destroy_vector, vector_164e___destroy_vector,
    vector_165a___destroy_vector, vector_1f82___destroy_vector, vector_2619___destroy_vector,
    vector_27c8___destroy_vector, vector_2e1d___destroy_vector, vector_304f___destroy_vector,
    vector_3270___destroy_vector, vector_358e___destroy_vector, vector_479f___destroy_vector,
    vector_4e46___destroy_vector, vector_536b___destroy_vector, vector_542c___destroy_vector,
    vector_5554___destroy_vector, vector_59b6___destroy_vector, vector_70a6___destroy_vector,
    vector_7325___destroy_vector, vector_743c___destroy_vector, vector_7609___destroy_vector,
    vector_7d2a___destroy_vector, vector_7d3a___destroy_vector, vector_7d62___destroy_vector,
    vector_82ca___destroy_vector, vector_8556___destroy_vector, vector_891e___destroy_vector,
    vector_8c51___destroy_vector, vector_934a___destroy_vector, vector_957a___destroy_vector,
    vector_9887___destroy_vector, vector_9bb9___destroy_vector, vector_9c23___destroy_vector,
    vector_ASTNode___destroy_vector, vector_AddOrSub128___destroy_vector, vector_AddressType___destroy_vector,
    vector_AllocatedOperand___destroy_vector, vector_ArchShuffle___destroy_vector,
    vector_BinaryOperation___destroy_vector, vector_BoundedLoop___destroy_vector,
    vector_BoundedPartialLoop___destroy_vector, vector_BreakPoint___destroy_vector,
    vector_BreakpointValues___destroy_vector, vector_CompileType___destroy_vector,
    vector_ConstantOperand___destroy_vector, vector_CopyableAny___destroy_vector,
    vector_DebugSideTableEntry___destroy_vector, vector_DefaultExportKind___destroy_vector,
    vector_DictionaryEntry_string___destroy_vector, vector_DictionaryEntry_vector_i32___destroy_vector,
    vector_DictionaryEntry_vector_u16___destroy_vector, vector_DictionaryEntry_vector_u8___destroy_vector,
    vector_DriverActionKind___destroy_vector, vector_EdgeKind___destroy_vector, vector_Edge___destroy_vector,
    vector_ElementAccess___destroy_vector, vector_ElementOfImplCorpusType___destroy_vector,
    vector_FieldType___destroy_vector, vector_FlagAndName___destroy_vector, vector_Flag___destroy_vector,
    vector_Float32Type___destroy_vector, vector_Float64Type___destroy_vector, vector_FunctionId___destroy_vector,
    vector_FuzzExtMulPairwiseTree___destroy_vector, vector_GenerationLimit___destroy_vector,
    vector_GenericKind___destroy_vector, vector_Global_Function___destroy_vector,
    vector_Handle_JSArray___destroy_vector, vector_IRObject___destroy_vector,
    vector_InstructionOperand___destroy_vector, vector_LastEdgeAndCounter___destroy_vector,
    vector_LoadWithToInt64Extension___destroy_vector, vector_LocalUnchecked_FixedArray___destroy_vector,
    vector_Local_String____destroy_vector, vector_MachInst2___destroy_vector, vector_Matcher_Node_ptr___destroy_vector,
    vector_MemoryAccess___destroy_vector, vector_MicrotaskQueueTestConfig___destroy_vector,
    vector_Node_ptr___destroy_vector, vector_Nullability___destroy_vector, vector_ObjectRequest___destroy_vector,
    vector_OldLimit___destroy_vector, vector_OpKind___destroy_vector, vector_OverflowBinopOp___destroy_vector,
    vector_ParameterType___destroy_vector, vector_PropertyDetails___destroy_vector,
    vector_PureOperator___destroy_vector, vector_RecursionGroup___destroy_vector, vector_ScopeType___destroy_vector,
    vector_SharedFlag___destroy_vector, vector_ShuffleWithZeroInput___destroy_vector,
    vector_SnapshotScopeId___destroy_vector, vector_StateTransition___destroy_vector, vector_State___destroy_vector,
    vector_SubType___destroy_vector, vector_SwizzleConstants___destroy_vector,
    vector_SyntheticModuleKind___destroy_vector, vector_TestCaseData___destroy_vector,
    vector_TestClass1___destroy_vector, vector_ThenSettleKind___destroy_vector, vector_ThreadId___destroy_vector,
    vector_TracedReference_Object___destroy_vector, vector_TrapHandlerStyle___destroy_vector,
    vector_ValType___destroy_vector, vector_WasmCodeRange___destroy_vector, vector_WasmOpcode___destroy_vector,
    vector_WasmValue___destroy_vector, vector_Word32Type___destroy_vector, vector_Word64Type___destroy_vector,
    vector_Wrapped_574a___destroy_vector, vector_WrapperKind___destroy_vector,
    vector_WriteBarrierKind___destroy_vector, vector_YoungLimit___destroy_vector, vector_a206___destroy_vector,
    vector_a416___destroy_vector, vector_a57f___destroy_vector, vector_a654___destroy_vector,
    vector_a928___destroy_vector, vector_array_f32_16___destroy_vector, vector_array_f32_8___destroy_vector,
    vector_array_f64_8___destroy_vector, vector_array_i16_16___destroy_vector, vector_array_i32_4___destroy_vector,
    vector_array_i8_32___destroy_vector, vector_array_u16_16___destroy_vector, vector_array_u8_16___destroy_vector,
    vector_array_u8_32___destroy_vector, vector_array_usize_12___destroy_vector, vector_array_usize_4___destroy_vector,
    vector_array_usize_8___destroy_vector, vector_b57b___destroy_vector, vector_c082___destroy_vector,
    vector_d124___destroy_vector, vector_e284___destroy_vector, vector_e2f6___destroy_vector,
    vector_e374___destroy_vector, vector_e52f___destroy_vector, vector_e5dc___destroy_vector,
    vector_e717___destroy_vector, vector_ef34___destroy_vector, vector_ef39___destroy_vector,
    vector_f5f1___destroy_vector, vector_f70f___destroy_vector, vector_f974___destroy_vector,
    vector_fd53___destroy_vector, vector_ff05___destroy_vector, vector_i32_RecyclingZoneAllocator_i32___destroy_vector,
    vector_i32_ZoneIntAllocator___destroy_vector, vector_i8___destroy_vector, vector_list_CopyableAny___destroy_vector,
    vector_list_ElementOfImplCorpusType___destroy_vector, vector_list_i32___destroy_vector,
    vector_list_tuple_i8___destroy_vector, vector_list_tuple_string_CopyableAny___destroy_vector,
    vector_map_i32_i32___destroy_vector, vector_optional_i32___destroy_vector,
    vector_pair_const_UseCounterFeature_i32___destroy_vector, vector_pair_const_i8_ptr_const_i8_ptr___destroy_vector,
    vector_pair_f64_usize___destroy_vector, vector_pair_string_ByteSize___destroy_vector,
    vector_pair_string_usize___destroy_vector, vector_pair_vector_i32_vector_i32___destroy_vector,
    vector_tuple_CopyableAny_CopyableAny___destroy_vector, vector_tuple_CopyableAny___destroy_vector,
    vector_tuple_ElementOfImplCorpusType___destroy_vector, vector_tuple_ElementOfImplCorpusType_u8___destroy_vector,
    vector_tuple_array_i32_4___destroy_vector, vector_tuple_bool___destroy_vector,
    vector_tuple_const_i8_ptr_i32___destroy_vector, vector_tuple_f64___destroy_vector,
    vector_tuple_i32___destroy_vector, vector_tuple_i32_i32_tuple_i32___destroy_vector,
    vector_tuple_i32_i32_vector_u8___destroy_vector, vector_tuple_i32_i32_vector_u8_bool___destroy_vector,
    vector_tuple_i8___destroy_vector, vector_tuple_list_CopyableAny___destroy_vector,
    vector_tuple_list_i32_list_i32___destroy_vector, vector_tuple_string_CopyableAny___destroy_vector,
    vector_tuple_string___destroy_vector, vector_tuple_string_string___destroy_vector,
    vector_tuple_tuple_CopyableAny___destroy_vector, vector_tuple_u32___destroy_vector,
    vector_tuple_u8_ElementOfImplCorpusType___destroy_vector, vector_tuple_variant_Flag_Flag___destroy_vector,
    vector_tuple_vector_i32_i32___destroy_vector, vector_unique_ptr_MutexTestThread___destroy_vector,
    vector_variant_Flag_Flag___destroy_vector, vector_vector_Edge___destroy_vector,
    vector_vector_LastEdgeAndCounter___destroy_vector, vector_vector_bool___destroy_vector,
};
use crate::test_::unittests::copies::lib::string::{
    string___init_with_sentinel_9ec9_Lambda, string___init_with_size_5457_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f1deb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_a2de2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_77319 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_6062b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0dfed {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_0cc20 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c12a8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_08f16 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_8798b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_7f7d5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5803d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_cd2e4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_de67c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_dad5b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c2295 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_4684a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_93a28 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_90be8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_799aa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_eeae3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_569b5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_494f4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_69f6d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f8eca {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_05ebd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_c63b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_d4246 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_91e41 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_e0ed9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f0dca {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_f0793 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_df39d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_79ec0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_318ee {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions_Lambda_5d39a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_643f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2dac {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_15ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_63c6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3f78 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_72ef {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_36d0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6b28 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9b39 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bc31 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_cfef {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0a6b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6d42 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ca45 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2047 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ae02 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3a3b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4f26 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_93a5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2cc0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a6a4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_64f9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f11e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b7d2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_370f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f9c2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2b9c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5463 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9e48 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_33b9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9e78 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0b01 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b929 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6c67 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_84bd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_be10 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_13be {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f21d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_72d3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a5e5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0113 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_34f5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ea48 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7006 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9bdb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e8eb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6fe8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fe1c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ca4b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f888 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_60b3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_80e0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6343 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f075 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_692d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_03ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e884 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0ecb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_27e3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1be5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4219 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3b70 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_44ea {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ac9a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_190e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4bfd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bf26 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8d8b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1739 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3964 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5064 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7563 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_09ac {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e7a9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_df5d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7968 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2dc7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b3c6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2756 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8e91 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_90d6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fae8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_301c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c7cb {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9b6b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_89ac {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_56f3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_451c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_450e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1873 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f5df {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1a9e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e5c2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1fd0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6965 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f57b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a6c4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f950 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7ffa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1413 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fa26 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_c777 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7cd8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_845b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_808a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0d6c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0176 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_281a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2e54 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ce6b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b3f8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a7f8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_893d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e289 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_afbd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_673b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6621 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e56d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bf52 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f785 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_099a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6237 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ed18 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d830 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4f1b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4db7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4265 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3f32 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_139b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1adc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3130 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_2448 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_78cc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7bc8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_611f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_10db {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_9ec0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1431 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1bbf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_295d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b5f1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a4fe {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_d5cf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_782c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_dbf2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a4cd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_f7f6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b21e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_61ef {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_87f3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_bd33 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_e5c5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_3775 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7a02 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_b55d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_7b8b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_8abd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_af5c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0267 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_51c1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5fb6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_6eee {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_79ae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a00a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_4952 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_10e6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_29fd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_ef10 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_5b7d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_53ad {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_37a4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_1efe {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_0320 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_a175 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_08f93 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b4a0d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_83b83 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e12e9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_92111 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6e1a1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_fb14f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e6878 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a3591 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d1195 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f5692 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e81b4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8fe00 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_0fffe {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3e7b3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7e82e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_49e07 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_96713 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_17d99 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5b2d1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_eec05 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3d86a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4cbee {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f2f8c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_df0ff {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3b17a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_07a3d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e8291 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7da86 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a555e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e075c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7b7db {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2cc51 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ff58c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_72470 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c148d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2020d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_06dd1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f88f6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8c3d2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_17865 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_82237 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_40c13 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_11a9a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_51dab {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_57da0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8f001 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_74a36 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4f212 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2f09a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_53123 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c478b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ca2c6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6cc21 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_897c2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_2d31d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3b457 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_22404 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1339e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_75a7d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7d2bd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dca2c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_af53a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d5e88 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c19fa {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_182bd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f2b9b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6feef {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_40098 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_80c24 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a7dc7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_bfb79 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_aa326 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5be18 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7a1b3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6e8e9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e79e2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e3db7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_013f3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3675d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6bab2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9049f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1c1a0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1ec2c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_acde7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c3de4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_8db7e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d27ce {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b0d8e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d975e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1a5a2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3c4c6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_823b8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_35608 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_40444 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ff921 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d1e9e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9e703 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7eba1 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d6398 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f56bf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_516dc {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1b87e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c0b40 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f8e26 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_26174 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1c2c8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1dfe8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5839e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_95ad6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7ec7d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d94dd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b4c34 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_49a76 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_28721 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_bbfe0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c5c12 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7c4a0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_32bec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6673d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_85e01 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f0e2b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ab8d4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7597b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1cebd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d5ae4 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f045b {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_50704 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_478a6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e79c6 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a806a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_68675 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_c789d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_01c5d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_dc432 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6463a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_337e7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_19b35 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_50a39 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ccbae {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3c6c0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ff7b7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ec948 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_85c43 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d1d1d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_011f7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a14ff {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_16840 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_36438 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_52111 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ca708 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_218b7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5184a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a9342 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f0bf9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6a379 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_41073 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4533c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7ffd9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7634c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ac65a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_67d60 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_186a5 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_76887 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_21828 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b41fd {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3fc35 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_0eded {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e0113 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d652c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ff654 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_55d1d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_aaf37 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_04410 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_bf39e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d8975 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7f89d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7cd2e {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a6fe3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d9bde {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f87ba {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_438da {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e3be9 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_5e756 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_97e08 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_50e95 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_167b8 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6eda2 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_b97ec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_36741 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_fdb35 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4168f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_97504 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_66f67 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_f4c0d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_702a3 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_3a191 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_36112 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_ed24c {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_d8f9a {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_a14f7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_7adad {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_6ad27 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_72d17 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_32286 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_4ab38 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_e0f81 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_908a0 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_54b15 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_20b8d {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_03a80 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_31aec {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_053af {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_1d40f {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_noexceptions___destroy_vector_424a8 {
    pub __completed_: bool,
}

impl __Cr___exception_guard_noexceptions_Lambda_f1deb {
    #[inline]
    pub unsafe fn new(p1: __hash_table_89cd___copy_construct_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_a2de2 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_fill_NonTrivial_i32_d4ce_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_6062b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_NonTrivial_i32_b774_Lambda) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_77319 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_default_construct_eed9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c12a8 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_76d9c) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_0cc20 {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_85c6d) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_0dfed {
    #[inline]
    pub unsafe fn new(p1: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_45892) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions_Lambda_799aa {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Float32_e9cc_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_90be8 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_86ef_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c2295 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_2e87_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_4684a {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_dc90_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f8eca {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_usize_a5cf_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_dad5b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_NonTrivial_i32_573f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_cd2e4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_31c4_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_05ebd {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_101b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_494f4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_u32_738e_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_93a28 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_7439_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_de67c {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_be0b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_08f16 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_GenericKind_6bd8_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_69f6d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_f9be_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5803d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_Float32_c063_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_c63b4 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_NonTrivial_i32_c92f_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_eeae3 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_a2a8_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f7d5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_a093_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_91e41 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_unique_ptr_i32_d71b_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_8798b {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_c845_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_d4246 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_LeafNode_ptr_7036_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_569b5 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_move_TreeNodeBase_ptr_b52d_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f0dca {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_NonTrivial_i32_cb05_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_df39d {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_i32_i32_ptr_1574_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0ed9 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_NonTrivial_i32_53ae_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f0793 {
    #[inline]
    pub unsafe fn new(p1: __uninitialized_copy_i32_6b19_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_79ec0 {
    #[inline]
    pub unsafe fn new(p1: __make_async_assoc_state_i32_3d77_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_318ee {
    #[inline]
    pub unsafe fn new(p1: string___init_with_sentinel_9ec9_Lambda) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_5d39a {
    #[inline]
    pub unsafe fn new(p1: string___init_with_size_5457_Lambda) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_643f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_3f78 {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_63c6 {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_15ea {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_2dac {
    #[inline]
    pub unsafe fn new(p1: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_72ef {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_69c6) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_36d0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6b28 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_9b39 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7b51) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bc31 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5f20) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_cfef {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_dbe7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0a6b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4cb2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6d42 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1715) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ca45 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ee22) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2047 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4f51) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ae02 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_812b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3a3b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d96f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4f26 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b6c8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_93a5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3c3c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2cc0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_22c7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a6a4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_40e2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_64f9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_f11e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8258) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b7d2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_State_State_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_370f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_f9c2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_2b9c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_5463 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_9e48 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4c28) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_33b9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_83f7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9e78 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_0b01 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ae96) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b929 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_719b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6c67 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_57ae) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_84bd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ab69) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_be10 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b2e8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_13be {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8cfe) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f21d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a6d2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_72d3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0863) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a5e5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b661) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0113 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_eb5d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_34f5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_bc38) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ea48 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b95e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7006 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a8a8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9bdb {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9f2a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e8eb {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_cda7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6fe8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a0bb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fe1c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8c5e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ca4b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8853) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f888 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7005) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_60b3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e991) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_80e0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_23b1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6343 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3036) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f075 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_692d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1f30) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_03ea {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_89f9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e884 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_89c1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0ecb {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f755) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_27e3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_620e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1be5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c61f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4219 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ce5a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3b70 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7eda) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_44ea {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8b8b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ac9a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_51b3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_190e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5553) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4bfd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0dd9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bf26 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d467) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8d8b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_10f5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1739 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_dc4d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3964 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1aa0) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_5064 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d0c0) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7563 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9776) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_09ac {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9365) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e7a9 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9b48) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_df5d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_64bd) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7968 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9e43) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2dc7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7da3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b3c6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_7c13) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2756 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2f12) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8e91 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8081) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_90d6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_13d7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fae8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b003) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_301c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9335) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c7cb {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2d4f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9b6b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_beaa) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_89ac {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e8bc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_56f3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4c2f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_451c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d8c1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_450e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_906e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1873 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1cd5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f5df {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1794) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1a9e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_f5ad) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e5c2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8c1b) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1fd0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d103) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6965 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_893e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f57b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_63e7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a6c4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9321) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f950 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_00c8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7ffa {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5cbb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1413 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_63d1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_fa26 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d6ec) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_c777 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_846c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7cd8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0e1a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_845b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c3e3) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_808a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_68ab) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0d6c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ab7a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0176 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2329) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_281a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4fa2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2e54 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5c43) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ce6b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6314) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b3f8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d947) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a7f8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8d33) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_893d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8f5f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e289 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_35db) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_afbd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_1653) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_673b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_2159) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6621 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_786a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e56d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_918c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bf52 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5313) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f785 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5183) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_099a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0e41) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6237 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_fe70) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ed18 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_ded5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d830 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_770f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4f1b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_340c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4db7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6eb6) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4265 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e5d7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3f32 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c810) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_139b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_df2c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1adc {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d880) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3130 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_c25d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_2448 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_76d9) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_78cc {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_425d) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7bc8 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_bcf8) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_611f {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b35a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_10db {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5627) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_9ec0 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_cf78) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1431 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_997f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1bbf {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_79dc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_295d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_38bb) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b5f1 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_89c6) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a4fe {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_02cd) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_d5cf {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_968f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_782c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_e26f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_dbf2 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_765c) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a4cd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9a08) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_f7f6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_93da) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b21e {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9491) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_61ef {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0181) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_87f3 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0809) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_bd33 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_4099) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_e5c5 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_832a) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_3775 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5362) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7a02 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_a0cf) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_b55d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d726) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_7b8b {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0dd7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_8abd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_b649) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_af5c {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_045f) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_0267 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_51c1 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_5fb6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_6cb2) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_6eee {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9da7) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_79ae {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_05d1) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a00a {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_0efc) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_4952 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_d958) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_10e6 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_29fd {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9b64) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_ef10 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_3c96) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_5b7d {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_9195) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_53ad {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_cf76) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_37a4 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_5eb5) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_1efe {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_0320 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_8061) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_a175 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_08f93 {
    #[inline]
    pub unsafe fn new(p1: vector_GenerationLimit___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4a0d {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Value___destroy_vector_8f960) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_83b83 {
    #[inline]
    pub unsafe fn new(p1: vector_LastEdgeAndCounter___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e12e9 {
    #[inline]
    pub unsafe fn new(p1: vector_OldLimit___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fb14f {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_TestCase___destroy_vector_29e7c) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6e1a1 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_TestCase___destroy_vector_e8d2e) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_92111 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_TestCase___destroy_vector_4914d) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e6878 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_TestCase___destroy_vector_a8df2) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a3591 {
    #[inline]
    pub unsafe fn new(p1: vector_Wrapped_574a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1195 {
    #[inline]
    pub unsafe fn new(p1: vector_YoungLimit___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f5692 {
    #[inline]
    pub unsafe fn new(p1: vector_bool___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e81b4 {
    #[inline]
    pub unsafe fn new(p1: vector_i8_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8fe00 {
    #[inline]
    pub unsafe fn new(p1: vector_CustomSpaceIndex___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0fffe {
    #[inline]
    pub unsafe fn new(p1: vector_2e1d___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3e7b3 {
    #[inline]
    pub unsafe fn new(p1: vector_9c23___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7e82e {
    #[inline]
    pub unsafe fn new(p1: vector_f5f1___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_49e07 {
    #[inline]
    pub unsafe fn new(p1: vector_00e3___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_96713 {
    #[inline]
    pub unsafe fn new(p1: vector_f70f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_17d99 {
    #[inline]
    pub unsafe fn new(p1: vector_f974___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5b2d1 {
    #[inline]
    pub unsafe fn new(p1: vector_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eec05 {
    #[inline]
    pub unsafe fn new(p1: vector_DictionaryEntry_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3d86a {
    #[inline]
    pub unsafe fn new(p1: vector_DictionaryEntry_vector_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4cbee {
    #[inline]
    pub unsafe fn new(p1: vector_DictionaryEntry_vector_u8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f2f8c {
    #[inline]
    pub unsafe fn new(p1: vector_DictionaryEntry_vector_u16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_df0ff {
    #[inline]
    pub unsafe fn new(p1: vector_ElementOfImplCorpusType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3b17a {
    #[inline]
    pub unsafe fn new(p1: vector_Edge___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_07a3d {
    #[inline]
    pub unsafe fn new(p1: vector_State___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e8291 {
    #[inline]
    pub unsafe fn new(p1: vector_StateTransition___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7da86 {
    #[inline]
    pub unsafe fn new(p1: vector_ASTNode___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a555e {
    #[inline]
    pub unsafe fn new(p1: vector_IRObject___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e075c {
    #[inline]
    pub unsafe fn new(p1: vector_i32_RecyclingZoneAllocator_i32___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7b7db {
    #[inline]
    pub unsafe fn new(p1: vector_i32_ZoneIntAllocator___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2cc51 {
    #[inline]
    pub unsafe fn new(p1: vector_i8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff58c {
    #[inline]
    pub unsafe fn new(p1: vector_array_f64_8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_72470 {
    #[inline]
    pub unsafe fn new(p1: vector_array_f32_16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c148d {
    #[inline]
    pub unsafe fn new(p1: vector_array_f32_8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2020d {
    #[inline]
    pub unsafe fn new(p1: vector_array_i32_4___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_06dd1 {
    #[inline]
    pub unsafe fn new(p1: vector_array_i16_16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f88f6 {
    #[inline]
    pub unsafe fn new(p1: vector_array_i8_32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8c3d2 {
    #[inline]
    pub unsafe fn new(p1: vector_array_u8_16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_17865 {
    #[inline]
    pub unsafe fn new(p1: vector_array_u8_32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_82237 {
    #[inline]
    pub unsafe fn new(p1: vector_array_usize_12___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40c13 {
    #[inline]
    pub unsafe fn new(p1: vector_array_usize_4___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_11a9a {
    #[inline]
    pub unsafe fn new(p1: vector_array_usize_8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_51dab {
    #[inline]
    pub unsafe fn new(p1: vector_array_u16_16___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57da0 {
    #[inline]
    pub unsafe fn new(p1: vector_list_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8f001 {
    #[inline]
    pub unsafe fn new(p1: vector_list_ElementOfImplCorpusType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_74a36 {
    #[inline]
    pub unsafe fn new(p1: vector_list_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4f212 {
    #[inline]
    pub unsafe fn new(p1: vector_list_tuple_i8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2f09a {
    #[inline]
    pub unsafe fn new(p1: vector_a928___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_53123 {
    #[inline]
    pub unsafe fn new(p1: vector_ff05___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c478b {
    #[inline]
    pub unsafe fn new(p1: vector_e717___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca2c6 {
    #[inline]
    pub unsafe fn new(p1: vector_list_tuple_string_CopyableAny___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6cc21 {
    #[inline]
    pub unsafe fn new(p1: vector_479f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_897c2 {
    #[inline]
    pub unsafe fn new(p1: vector_7d62___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2d31d {
    #[inline]
    pub unsafe fn new(p1: vector_957a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3b457 {
    #[inline]
    pub unsafe fn new(p1: vector_4e46___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_22404 {
    #[inline]
    pub unsafe fn new(p1: vector_e374___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1339e {
    #[inline]
    pub unsafe fn new(p1: vector_358e___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_75a7d {
    #[inline]
    pub unsafe fn new(p1: vector_map_i32_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7d2bd {
    #[inline]
    pub unsafe fn new(p1: vector_optional_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dca2c {
    #[inline]
    pub unsafe fn new(p1: vector_pair_const_i8_ptr_const_i8_ptr___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_af53a {
    #[inline]
    pub unsafe fn new(p1: vector_pair_const_UseCounterFeature_i32___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d5e88 {
    #[inline]
    pub unsafe fn new(p1: vector_pair_f64_usize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c19fa {
    #[inline]
    pub unsafe fn new(p1: vector_pair_i32_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_182bd {
    #[inline]
    pub unsafe fn new(p1: vector_pair_string_usize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f2b9b {
    #[inline]
    pub unsafe fn new(p1: vector_pair_string_ByteSize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6feef {
    #[inline]
    pub unsafe fn new(p1: vector_pair_vector_i32_vector_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40098 {
    #[inline]
    pub unsafe fn new(p1: vector_542c___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_80c24 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_bool___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a7dc7 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_i8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bfb79 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_const_i8_ptr_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aa326 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_f64___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5be18 {
    #[inline]
    pub unsafe fn new(p1: vector_164e___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7a1b3 {
    #[inline]
    pub unsafe fn new(p1: vector_9bb9___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6e8e9 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_CopyableAny_CopyableAny___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e79e2 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e3db7 {
    #[inline]
    pub unsafe fn new(p1: vector_70a6___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_013f3 {
    #[inline]
    pub unsafe fn new(p1: vector_8c51___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3675d {
    #[inline]
    pub unsafe fn new(p1: vector_a206___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6bab2 {
    #[inline]
    pub unsafe fn new(p1: vector_59b6___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9049f {
    #[inline]
    pub unsafe fn new(p1: vector_7325___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1c1a0 {
    #[inline]
    pub unsafe fn new(p1: vector_ef39___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1ec2c {
    #[inline]
    pub unsafe fn new(p1: vector_e5dc___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acde7 {
    #[inline]
    pub unsafe fn new(p1: vector_3270___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c3de4 {
    #[inline]
    pub unsafe fn new(p1: vector_ef34___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8db7e {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_ElementOfImplCorpusType_u8___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d27ce {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_ElementOfImplCorpusType___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b0d8e {
    #[inline]
    pub unsafe fn new(p1: vector_7d3a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d975e {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_i32_i32_tuple_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1a5a2 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_i32_i32_vector_u8_bool___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3c4c6 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_i32_i32_vector_u8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_823b8 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_35608 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_array_i32_4___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40444 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_list_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff921 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_list_i32_list_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1e9e {
    #[inline]
    pub unsafe fn new(p1: vector_c082___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e703 {
    #[inline]
    pub unsafe fn new(p1: vector_e2f6___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7eba1 {
    #[inline]
    pub unsafe fn new(p1: vector_fd53___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d6398 {
    #[inline]
    pub unsafe fn new(p1: vector_5554___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f56bf {
    #[inline]
    pub unsafe fn new(p1: vector_82ca___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_516dc {
    #[inline]
    pub unsafe fn new(p1: vector_9887___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1b87e {
    #[inline]
    pub unsafe fn new(p1: vector_891e___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c0b40 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_string_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f8e26 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_string_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_26174 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1c2c8 {
    #[inline]
    pub unsafe fn new(p1: vector_0e9d___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1dfe8 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_tuple_CopyableAny___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5839e {
    #[inline]
    pub unsafe fn new(p1: vector_304f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_95ad6 {
    #[inline]
    pub unsafe fn new(p1: vector_0429___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ec7d {
    #[inline]
    pub unsafe fn new(p1: vector_e52f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d94dd {
    #[inline]
    pub unsafe fn new(p1: vector_7609___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4c34 {
    #[inline]
    pub unsafe fn new(p1: vector_934a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_49a76 {
    #[inline]
    pub unsafe fn new(p1: vector_2619___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_28721 {
    #[inline]
    pub unsafe fn new(p1: vector_b57b___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bbfe0 {
    #[inline]
    pub unsafe fn new(p1: vector_d124___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c5c12 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_variant_Flag_Flag___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7c4a0 {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_vector_i32_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32bec {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_u8_ElementOfImplCorpusType___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6673d {
    #[inline]
    pub unsafe fn new(p1: vector_tuple_u32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_85e01 {
    #[inline]
    pub unsafe fn new(p1: vector_unique_ptr_MutexTestThread___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f0e2b {
    #[inline]
    pub unsafe fn new(p1: vector_8556___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ab8d4 {
    #[inline]
    pub unsafe fn new(p1: vector_a57f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7597b {
    #[inline]
    pub unsafe fn new(p1: vector_27c8___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1cebd {
    #[inline]
    pub unsafe fn new(p1: vector_536b___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d5ae4 {
    #[inline]
    pub unsafe fn new(p1: vector_7d2a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f045b {
    #[inline]
    pub unsafe fn new(p1: vector_0d6f___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50704 {
    #[inline]
    pub unsafe fn new(p1: vector_1f82___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_478a6 {
    #[inline]
    pub unsafe fn new(p1: vector_165a___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e79c6 {
    #[inline]
    pub unsafe fn new(p1: vector_a654___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a806a {
    #[inline]
    pub unsafe fn new(p1: vector_743c___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_68675 {
    #[inline]
    pub unsafe fn new(p1: vector_a416___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c789d {
    #[inline]
    pub unsafe fn new(p1: vector_e284___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_01c5d {
    #[inline]
    pub unsafe fn new(p1: vector_variant_Flag_Flag___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dc432 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_LastEdgeAndCounter___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6463a {
    #[inline]
    pub unsafe fn new(p1: vector_vector_bool___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_337e7 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_Edge___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_19b35 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_i32___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50a39 {
    #[inline]
    pub unsafe fn new(p1: vector_vector_string___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ccbae {
    #[inline]
    pub unsafe fn new(p1: vector_Matcher_Node_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3c6c0 {
    #[inline]
    pub unsafe fn new(p1: vector_usize_StrongRootAllocator_usize___destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff7b7 {
    #[inline]
    pub unsafe fn new(p1: vector_DefaultExportKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ec948 {
    #[inline]
    pub unsafe fn new(p1: vector_DriverActionKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_85c43 {
    #[inline]
    pub unsafe fn new(p1: vector_EdgeKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1d1d {
    #[inline]
    pub unsafe fn new(p1: vector_OpKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_011f7 {
    #[inline]
    pub unsafe fn new(p1: vector_SyntheticModuleKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a14ff {
    #[inline]
    pub unsafe fn new(p1: vector_ThenSettleKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_16840 {
    #[inline]
    pub unsafe fn new(p1: vector_WrapperKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36438 {
    #[inline]
    pub unsafe fn new(p1: vector_Global_Function___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_52111 {
    #[inline]
    pub unsafe fn new(p1: vector_Local_String____destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca708 {
    #[inline]
    pub unsafe fn new(p1: vector_MemoryRange___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_218b7 {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_Chunk___destroy_vector_b5a7d) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5184a {
    #[inline]
    pub unsafe fn new(p1: vector_TracedReference_Object___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a9342 {
    #[inline]
    pub unsafe fn new(p1: vector_SharedFlag___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f0bf9 {
    #[inline]
    pub unsafe fn new(p1: vector_ThreadId___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6a379 {
    #[inline]
    pub unsafe fn new(p1: vector_TestClass1___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_41073 {
    #[inline]
    pub unsafe fn new(p1: vector_ScopeType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4533c {
    #[inline]
    pub unsafe fn new(p1: vector_ObjectRequest___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ffd9 {
    #[inline]
    pub unsafe fn new(p1: vector_SnapshotScopeId___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7634c {
    #[inline]
    pub unsafe fn new(p1: vector_DirectHandleUnchecked_String____destroy_vector) -> Self {
        Self { __completed_: false }
    }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ac65a {
    #[inline]
    pub unsafe fn new(p1: vector_FlagAndName___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_67d60 {
    #[inline]
    pub unsafe fn new(p1: vector_Handle_JSArray___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_186a5 {
    #[inline]
    pub unsafe fn new(p1: vector_HeapEntry_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_76887 {
    #[inline]
    pub unsafe fn new(p1: vector_LocalUnchecked_FixedArray___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_21828 {
    #[inline]
    pub unsafe fn new(p1: vector_MachineType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b41fd {
    #[inline]
    pub unsafe fn new(p1: vector_MicrotaskQueueTestConfig___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3fc35 {
    #[inline]
    pub unsafe fn new(p1: vector_NumberFormatSpan___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0eded {
    #[inline]
    pub unsafe fn new(p1: vector_PropertyDetails___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e0113 {
    #[inline]
    pub unsafe fn new(p1: vector_FunctionId___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d652c {
    #[inline]
    pub unsafe fn new(p1: vector_Tagged_Object___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff654 {
    #[inline]
    pub unsafe fn new(p1: vector_ParameterType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_55d1d {
    #[inline]
    pub unsafe fn new(p1: vector_AllocatedOperand___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aaf37 {
    #[inline]
    pub unsafe fn new(p1: vector_ConstantOperand___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_04410 {
    #[inline]
    pub unsafe fn new(p1: vector_ElementAccess___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bf39e {
    #[inline]
    pub unsafe fn new(p1: vector_InstructionOperand___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d8975 {
    #[inline]
    pub unsafe fn new(p1: vector_WriteBarrierKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7f89d {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_SharedOperator___destroy_vector_78228) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7cd2e {
    #[inline]
    pub unsafe fn new(p1: __Cr_vector_SharedOperator___destroy_vector_4222f) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a6fe3 {
    #[inline]
    pub unsafe fn new(p1: vector_PureOperator___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d9bde {
    #[inline]
    pub unsafe fn new(p1: vector_BinaryOperation___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f87ba {
    #[inline]
    pub unsafe fn new(p1: vector_LoadWithToInt64Extension___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_438da {
    #[inline]
    pub unsafe fn new(p1: vector_MachInst2___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e3be9 {
    #[inline]
    pub unsafe fn new(p1: vector_MemoryAccess___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5e756 {
    #[inline]
    pub unsafe fn new(p1: vector_AddOrSub128___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_97e08 {
    #[inline]
    pub unsafe fn new(p1: vector_ArchShuffle___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50e95 {
    #[inline]
    pub unsafe fn new(p1: vector_BoundedLoop___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_167b8 {
    #[inline]
    pub unsafe fn new(p1: vector_BoundedPartialLoop___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6eda2 {
    #[inline]
    pub unsafe fn new(p1: vector_Float32Type___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b97ec {
    #[inline]
    pub unsafe fn new(p1: vector_Float64Type___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36741 {
    #[inline]
    pub unsafe fn new(p1: vector_OverflowBinopOp___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fdb35 {
    #[inline]
    pub unsafe fn new(p1: vector_ShuffleWithZeroInput___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4168f {
    #[inline]
    pub unsafe fn new(p1: vector_SwizzleConstants___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_97504 {
    #[inline]
    pub unsafe fn new(p1: vector_Word32Type___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_66f67 {
    #[inline]
    pub unsafe fn new(p1: vector_Word64Type___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f4c0d {
    #[inline]
    pub unsafe fn new(p1: vector_TestCaseData___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_702a3 {
    #[inline]
    pub unsafe fn new(p1: vector_Flag___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3a191 {
    #[inline]
    pub unsafe fn new(p1: vector_Node_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36112 {
    #[inline]
    pub unsafe fn new(p1: vector_Symbol_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ed24c {
    #[inline]
    pub unsafe fn new(p1: vector_BreakPoint___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d8f9a {
    #[inline]
    pub unsafe fn new(p1: vector_BreakpointValues___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    #[inline]
    pub unsafe fn new(p1: vector_DebugSideTableEntry___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a14f7 {
    #[inline]
    pub unsafe fn new(p1: vector_AddressType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7adad {
    #[inline]
    pub unsafe fn new(p1: vector_CompileType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6ad27 {
    #[inline]
    pub unsafe fn new(p1: vector_Value___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_72d17 {
    #[inline]
    pub unsafe fn new(p1: vector_FuzzExtMulPairwiseTree___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32286 {
    #[inline]
    pub unsafe fn new(p1: vector_GenericKind___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4ab38 {
    #[inline]
    pub unsafe fn new(p1: vector_Nullability___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e0f81 {
    #[inline]
    pub unsafe fn new(p1: vector_TrapHandlerStyle___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_908a0 {
    #[inline]
    pub unsafe fn new(p1: vector_WasmCodeRange___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_54b15 {
    #[inline]
    pub unsafe fn new(p1: vector_WasmOpcode___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_20b8d {
    #[inline]
    pub unsafe fn new(p1: vector_WasmValue___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_03a80 {
    #[inline]
    pub unsafe fn new(p1: vector_FieldType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31aec {
    #[inline]
    pub unsafe fn new(p1: vector_RecursionGroup___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_053af {
    #[inline]
    pub unsafe fn new(p1: vector_SubType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1d40f {
    #[inline]
    pub unsafe fn new(p1: vector_ValType___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_424a8 {
    #[inline]
    pub unsafe fn new(p1: vector_void_ptr___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __Cr___exception_guard_noexceptions_Lambda_f1deb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_a2de2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_77319 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_6062b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0dfed {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_0cc20 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c12a8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_08f16 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_8798b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_7f7d5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5803d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_cd2e4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_de67c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_dad5b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c2295 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_4684a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_93a28 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_90be8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_799aa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_eeae3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_569b5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_494f4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_69f6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f8eca {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_05ebd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_c63b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_d4246 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_91e41 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_e0ed9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f0dca {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_f0793 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_df39d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_79ec0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_318ee {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions_Lambda_5d39a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_643f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2dac {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_15ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_63c6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3f78 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_72ef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_36d0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6b28 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9b39 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bc31 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_cfef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0a6b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6d42 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ca45 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2047 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ae02 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3a3b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4f26 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_93a5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2cc0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a6a4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_64f9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f11e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b7d2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_370f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f9c2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2b9c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5463 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9e48 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_33b9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9e78 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0b01 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b929 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6c67 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_84bd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_be10 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_13be {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f21d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_72d3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a5e5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0113 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_34f5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ea48 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7006 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9bdb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e8eb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6fe8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fe1c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ca4b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f888 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_60b3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_80e0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6343 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f075 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_692d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_03ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e884 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0ecb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_27e3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1be5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4219 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3b70 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_44ea {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ac9a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_190e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4bfd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bf26 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8d8b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1739 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3964 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5064 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7563 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_09ac {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e7a9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_df5d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7968 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2dc7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b3c6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2756 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8e91 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_90d6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fae8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_301c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c7cb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9b6b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_89ac {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_56f3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_451c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_450e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1873 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f5df {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1a9e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e5c2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1fd0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6965 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f57b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a6c4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f950 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7ffa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1413 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fa26 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_c777 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7cd8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_845b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_808a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0d6c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0176 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_281a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2e54 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ce6b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b3f8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a7f8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_893d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e289 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_afbd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_673b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6621 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e56d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bf52 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f785 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_099a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6237 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ed18 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d830 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4f1b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4db7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4265 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3f32 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_139b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1adc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3130 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_2448 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_78cc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7bc8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_611f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_10db {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_9ec0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1431 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1bbf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_295d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b5f1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a4fe {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_d5cf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_782c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_dbf2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a4cd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_f7f6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b21e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_61ef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_87f3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_bd33 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_e5c5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_3775 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7a02 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_b55d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_7b8b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_8abd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_af5c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0267 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_51c1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5fb6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_6eee {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_79ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a00a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_4952 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_10e6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_29fd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_ef10 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_5b7d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_53ad {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_37a4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_1efe {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_0320 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_a175 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_08f93 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4a0d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_83b83 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e12e9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_92111 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6e1a1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fb14f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e6878 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a3591 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1195 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f5692 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e81b4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8fe00 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0fffe {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3e7b3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7e82e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_49e07 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_96713 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_17d99 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5b2d1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_eec05 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3d86a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4cbee {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f2f8c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_df0ff {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3b17a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_07a3d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e8291 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7da86 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a555e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e075c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7b7db {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2cc51 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff58c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_72470 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c148d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2020d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_06dd1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f88f6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8c3d2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_17865 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_82237 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40c13 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_11a9a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_51dab {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_57da0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8f001 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_74a36 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4f212 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2f09a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_53123 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c478b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca2c6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6cc21 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_897c2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_2d31d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3b457 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_22404 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1339e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_75a7d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7d2bd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dca2c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_af53a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d5e88 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c19fa {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_182bd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f2b9b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6feef {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40098 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_80c24 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a7dc7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bfb79 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aa326 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5be18 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7a1b3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6e8e9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e79e2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e3db7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_013f3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3675d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6bab2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9049f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1c1a0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1ec2c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_acde7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c3de4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_8db7e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d27ce {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b0d8e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d975e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1a5a2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3c4c6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_823b8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_35608 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_40444 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff921 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1e9e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9e703 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7eba1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d6398 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f56bf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_516dc {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1b87e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c0b40 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f8e26 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_26174 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1c2c8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1dfe8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5839e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_95ad6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ec7d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d94dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b4c34 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_49a76 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_28721 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bbfe0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c5c12 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7c4a0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32bec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6673d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_85e01 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f0e2b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ab8d4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7597b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1cebd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d5ae4 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f045b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50704 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_478a6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e79c6 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a806a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_68675 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_c789d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_01c5d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_dc432 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6463a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_337e7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_19b35 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50a39 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ccbae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3c6c0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff7b7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ec948 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_85c43 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d1d1d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_011f7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a14ff {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_16840 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36438 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_52111 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ca708 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_218b7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5184a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a9342 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f0bf9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6a379 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_41073 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4533c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7ffd9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7634c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ac65a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_67d60 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_186a5 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_76887 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_21828 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b41fd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3fc35 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_0eded {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e0113 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d652c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ff654 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_55d1d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_aaf37 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_04410 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_bf39e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d8975 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7f89d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7cd2e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a6fe3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d9bde {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f87ba {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_438da {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e3be9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_5e756 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_97e08 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_50e95 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_167b8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6eda2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_b97ec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36741 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_fdb35 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4168f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_97504 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_66f67 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_f4c0d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_702a3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_3a191 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_36112 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_ed24c {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_d8f9a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_9ff21 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_a14f7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_7adad {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_6ad27 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_72d17 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_32286 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_4ab38 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_e0f81 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_908a0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_54b15 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_20b8d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_03a80 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_31aec {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_053af {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_1d40f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_noexceptions___destroy_vector_424a8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_95efe(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f1deb,
    __rollback: __hash_table_89cd___copy_construct_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f1deb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c19ea(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_a2de2,
    __rollback: __uninitialized_fill_NonTrivial_i32_d4ce_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_a2de2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_9c05f(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_77319,
    __rollback: __uninitialized_default_construct_eed9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_77319::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_de6e4(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_6062b,
    __rollback: __uninitialized_default_construct_NonTrivial_i32_b774_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_6062b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ed527(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0dfed,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_45892,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0dfed::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_6d058(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_0cc20,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_85c6d,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_0cc20::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3ca1b(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c12a8,
    __rollback: __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_76d9c,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c12a8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_edd3e(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_08f16,
    __rollback: __uninitialized_move_GenericKind_6bd8_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_08f16::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_003ed(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_8798b,
    __rollback: __uninitialized_move_c845_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_8798b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_15a31(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_7f7d5,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_a093_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_7f7d5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0e621(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5803d,
    __rollback: __uninitialized_move_Float32_c063_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5803d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_c059c(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_cd2e4,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_31c4_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_cd2e4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b43f9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_de67c,
    __rollback: __uninitialized_move_LeafNode_ptr_be0b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_de67c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_97273(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_dad5b,
    __rollback: __uninitialized_move_NonTrivial_i32_573f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_dad5b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_33644(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c2295,
    __rollback: __uninitialized_move_LeafNode_ptr_2e87_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c2295::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f9ee0(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_4684a,
    __rollback: __uninitialized_move_LeafNode_ptr_dc90_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_4684a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b1969(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_93a28,
    __rollback: __uninitialized_move_LeafNode_ptr_7439_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_93a28::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_435f6(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_90be8,
    __rollback: __uninitialized_move_86ef_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_90be8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a1ba9(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_799aa,
    __rollback: __uninitialized_move_Float32_e9cc_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_799aa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b9dbf(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_eeae3,
    __rollback: __uninitialized_move_a2a8_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_eeae3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_52efa(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_569b5,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_b52d_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_569b5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_3f1b3(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_494f4,
    __rollback: __uninitialized_move_u32_738e_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_494f4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_ae94a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_69f6d,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_f9be_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_69f6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_34a41(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f8eca,
    __rollback: __uninitialized_move_usize_a5cf_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f8eca::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_b9af2(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_05ebd,
    __rollback: __uninitialized_move_TreeNodeBase_ptr_101b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_05ebd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_efd7a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_c63b4,
    __rollback: __uninitialized_move_NonTrivial_i32_c92f_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_c63b4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_f8aed(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_d4246,
    __rollback: __uninitialized_move_LeafNode_ptr_7036_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_d4246::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_df9ac(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_91e41,
    __rollback: __uninitialized_move_unique_ptr_i32_d71b_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_91e41::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_2787a(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_e0ed9,
    __rollback: __uninitialized_copy_NonTrivial_i32_53ae_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_e0ed9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d3d8d(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f0dca,
    __rollback: __uninitialized_copy_NonTrivial_i32_cb05_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f0dca::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_0e844(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_f0793,
    __rollback: __uninitialized_copy_i32_6b19_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_f0793::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_56b49(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_df39d,
    __rollback: __uninitialized_copy_i32_i32_ptr_1574_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_df39d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_876fd(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_79ec0,
    __rollback: __make_async_assoc_state_i32_3d77_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_79ec0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_40848(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_318ee,
    __rollback: string___init_with_sentinel_9ec9_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_318ee::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_1be22(
    ret: *mut __Cr___exception_guard_noexceptions_Lambda_5d39a,
    __rollback: string___init_with_size_5457_Lambda,
) {
    *ret = __Cr___exception_guard_noexceptions_Lambda_5d39a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4e0d(
    ret: *mut __exception_guard_noexceptions_643f,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr,
) {
    *ret = __exception_guard_noexceptions_643f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_7812(
    ret: *mut __exception_guard_noexceptions_2dac,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212,
) {
    *ret = __exception_guard_noexceptions_2dac::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0e23(
    ret: *mut __exception_guard_noexceptions_15ea,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a,
) {
    *ret = __exception_guard_noexceptions_15ea::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9842(
    ret: *mut __exception_guard_noexceptions_63c6,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c,
) {
    *ret = __exception_guard_noexceptions_63c6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ed62(
    ret: *mut __exception_guard_noexceptions_3f78,
    __rollback: __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122,
) {
    *ret = __exception_guard_noexceptions_3f78::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fa0c(
    ret: *mut __exception_guard_noexceptions_72ef,
    __rollback: _AllocatorDestroyRangeReverse_69c6,
) {
    *ret = __exception_guard_noexceptions_72ef::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ef4e(
    ret: *mut __exception_guard_noexceptions_36d0,
    __rollback: _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr,
) {
    *ret = __exception_guard_noexceptions_36d0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_731e(
    ret: *mut __exception_guard_noexceptions_6b28,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr,
) {
    *ret = __exception_guard_noexceptions_6b28::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_44f9(
    ret: *mut __exception_guard_noexceptions_9b39,
    __rollback: _AllocatorDestroyRangeReverse_7b51,
) {
    *ret = __exception_guard_noexceptions_9b39::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5130(
    ret: *mut __exception_guard_noexceptions_bc31,
    __rollback: _AllocatorDestroyRangeReverse_5f20,
) {
    *ret = __exception_guard_noexceptions_bc31::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d340(
    ret: *mut __exception_guard_noexceptions_cfef,
    __rollback: _AllocatorDestroyRangeReverse_dbe7,
) {
    *ret = __exception_guard_noexceptions_cfef::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9e6e(
    ret: *mut __exception_guard_noexceptions_0a6b,
    __rollback: _AllocatorDestroyRangeReverse_4cb2,
) {
    *ret = __exception_guard_noexceptions_0a6b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c02b(
    ret: *mut __exception_guard_noexceptions_6d42,
    __rollback: _AllocatorDestroyRangeReverse_1715,
) {
    *ret = __exception_guard_noexceptions_6d42::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_255b(
    ret: *mut __exception_guard_noexceptions_ca45,
    __rollback: _AllocatorDestroyRangeReverse_ee22,
) {
    *ret = __exception_guard_noexceptions_ca45::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_958a(
    ret: *mut __exception_guard_noexceptions_2047,
    __rollback: _AllocatorDestroyRangeReverse_4f51,
) {
    *ret = __exception_guard_noexceptions_2047::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e337(
    ret: *mut __exception_guard_noexceptions_ae02,
    __rollback: _AllocatorDestroyRangeReverse_812b,
) {
    *ret = __exception_guard_noexceptions_ae02::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d169(
    ret: *mut __exception_guard_noexceptions_3a3b,
    __rollback: _AllocatorDestroyRangeReverse_d96f,
) {
    *ret = __exception_guard_noexceptions_3a3b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_93f1(
    ret: *mut __exception_guard_noexceptions_4f26,
    __rollback: _AllocatorDestroyRangeReverse_b6c8,
) {
    *ret = __exception_guard_noexceptions_4f26::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e744(
    ret: *mut __exception_guard_noexceptions_93a5,
    __rollback: _AllocatorDestroyRangeReverse_3c3c,
) {
    *ret = __exception_guard_noexceptions_93a5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1a9c(
    ret: *mut __exception_guard_noexceptions_2cc0,
    __rollback: _AllocatorDestroyRangeReverse_22c7,
) {
    *ret = __exception_guard_noexceptions_2cc0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1547(
    ret: *mut __exception_guard_noexceptions_a6a4,
    __rollback: _AllocatorDestroyRangeReverse_40e2,
) {
    *ret = __exception_guard_noexceptions_a6a4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5da2(
    ret: *mut __exception_guard_noexceptions_64f9,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr,
) {
    *ret = __exception_guard_noexceptions_64f9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b9ac(
    ret: *mut __exception_guard_noexceptions_f11e,
    __rollback: _AllocatorDestroyRangeReverse_8258,
) {
    *ret = __exception_guard_noexceptions_f11e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cb58(
    ret: *mut __exception_guard_noexceptions_b7d2,
    __rollback: _AllocatorDestroyRangeReverse_allocator_State_State_ptr,
) {
    *ret = __exception_guard_noexceptions_b7d2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1bb5(
    ret: *mut __exception_guard_noexceptions_370f,
    __rollback: _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr,
) {
    *ret = __exception_guard_noexceptions_370f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1c3e(
    ret: *mut __exception_guard_noexceptions_f9c2,
    __rollback: _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr,
) {
    *ret = __exception_guard_noexceptions_f9c2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b3af(
    ret: *mut __exception_guard_noexceptions_2b9c,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr,
) {
    *ret = __exception_guard_noexceptions_2b9c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d8db(
    ret: *mut __exception_guard_noexceptions_5463,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr,
) {
    *ret = __exception_guard_noexceptions_5463::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4664(
    ret: *mut __exception_guard_noexceptions_9e48,
    __rollback: _AllocatorDestroyRangeReverse_4c28,
) {
    *ret = __exception_guard_noexceptions_9e48::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_57c6(
    ret: *mut __exception_guard_noexceptions_33b9,
    __rollback: _AllocatorDestroyRangeReverse_83f7,
) {
    *ret = __exception_guard_noexceptions_33b9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c4a8(
    ret: *mut __exception_guard_noexceptions_9e78,
    __rollback: _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr,
) {
    *ret = __exception_guard_noexceptions_9e78::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0a78(
    ret: *mut __exception_guard_noexceptions_0b01,
    __rollback: _AllocatorDestroyRangeReverse_ae96,
) {
    *ret = __exception_guard_noexceptions_0b01::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_da1b(
    ret: *mut __exception_guard_noexceptions_b929,
    __rollback: _AllocatorDestroyRangeReverse_719b,
) {
    *ret = __exception_guard_noexceptions_b929::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_50f7(
    ret: *mut __exception_guard_noexceptions_6c67,
    __rollback: _AllocatorDestroyRangeReverse_57ae,
) {
    *ret = __exception_guard_noexceptions_6c67::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fbb4(
    ret: *mut __exception_guard_noexceptions_84bd,
    __rollback: _AllocatorDestroyRangeReverse_ab69,
) {
    *ret = __exception_guard_noexceptions_84bd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_75eb(
    ret: *mut __exception_guard_noexceptions_be10,
    __rollback: _AllocatorDestroyRangeReverse_b2e8,
) {
    *ret = __exception_guard_noexceptions_be10::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c252(
    ret: *mut __exception_guard_noexceptions_13be,
    __rollback: _AllocatorDestroyRangeReverse_8cfe,
) {
    *ret = __exception_guard_noexceptions_13be::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2f26(
    ret: *mut __exception_guard_noexceptions_f21d,
    __rollback: _AllocatorDestroyRangeReverse_a6d2,
) {
    *ret = __exception_guard_noexceptions_f21d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5c6c(
    ret: *mut __exception_guard_noexceptions_72d3,
    __rollback: _AllocatorDestroyRangeReverse_0863,
) {
    *ret = __exception_guard_noexceptions_72d3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c227(
    ret: *mut __exception_guard_noexceptions_a5e5,
    __rollback: _AllocatorDestroyRangeReverse_b661,
) {
    *ret = __exception_guard_noexceptions_a5e5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cdb1(
    ret: *mut __exception_guard_noexceptions_0113,
    __rollback: _AllocatorDestroyRangeReverse_eb5d,
) {
    *ret = __exception_guard_noexceptions_0113::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_84ef(
    ret: *mut __exception_guard_noexceptions_34f5,
    __rollback: _AllocatorDestroyRangeReverse_bc38,
) {
    *ret = __exception_guard_noexceptions_34f5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2b35(
    ret: *mut __exception_guard_noexceptions_ea48,
    __rollback: _AllocatorDestroyRangeReverse_b95e,
) {
    *ret = __exception_guard_noexceptions_ea48::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3df6(
    ret: *mut __exception_guard_noexceptions_7006,
    __rollback: _AllocatorDestroyRangeReverse_a8a8,
) {
    *ret = __exception_guard_noexceptions_7006::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9a16(
    ret: *mut __exception_guard_noexceptions_9bdb,
    __rollback: _AllocatorDestroyRangeReverse_9f2a,
) {
    *ret = __exception_guard_noexceptions_9bdb::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ed08(
    ret: *mut __exception_guard_noexceptions_e8eb,
    __rollback: _AllocatorDestroyRangeReverse_cda7,
) {
    *ret = __exception_guard_noexceptions_e8eb::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9566(
    ret: *mut __exception_guard_noexceptions_6fe8,
    __rollback: _AllocatorDestroyRangeReverse_a0bb,
) {
    *ret = __exception_guard_noexceptions_6fe8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_beae(
    ret: *mut __exception_guard_noexceptions_fe1c,
    __rollback: _AllocatorDestroyRangeReverse_8c5e,
) {
    *ret = __exception_guard_noexceptions_fe1c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a795(
    ret: *mut __exception_guard_noexceptions_ca4b,
    __rollback: _AllocatorDestroyRangeReverse_8853,
) {
    *ret = __exception_guard_noexceptions_ca4b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d391(
    ret: *mut __exception_guard_noexceptions_f888,
    __rollback: _AllocatorDestroyRangeReverse_7005,
) {
    *ret = __exception_guard_noexceptions_f888::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_43de(
    ret: *mut __exception_guard_noexceptions_60b3,
    __rollback: _AllocatorDestroyRangeReverse_e991,
) {
    *ret = __exception_guard_noexceptions_60b3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_77f0(
    ret: *mut __exception_guard_noexceptions_80e0,
    __rollback: _AllocatorDestroyRangeReverse_23b1,
) {
    *ret = __exception_guard_noexceptions_80e0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_eff8(
    ret: *mut __exception_guard_noexceptions_6343,
    __rollback: _AllocatorDestroyRangeReverse_3036,
) {
    *ret = __exception_guard_noexceptions_6343::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1877(
    ret: *mut __exception_guard_noexceptions_f075,
    __rollback: _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr,
) {
    *ret = __exception_guard_noexceptions_f075::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_723c(
    ret: *mut __exception_guard_noexceptions_692d,
    __rollback: _AllocatorDestroyRangeReverse_1f30,
) {
    *ret = __exception_guard_noexceptions_692d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0f72(
    ret: *mut __exception_guard_noexceptions_03ea,
    __rollback: _AllocatorDestroyRangeReverse_89f9,
) {
    *ret = __exception_guard_noexceptions_03ea::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5447(
    ret: *mut __exception_guard_noexceptions_e884,
    __rollback: _AllocatorDestroyRangeReverse_89c1,
) {
    *ret = __exception_guard_noexceptions_e884::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0d17(
    ret: *mut __exception_guard_noexceptions_0ecb,
    __rollback: _AllocatorDestroyRangeReverse_f755,
) {
    *ret = __exception_guard_noexceptions_0ecb::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8798(
    ret: *mut __exception_guard_noexceptions_27e3,
    __rollback: _AllocatorDestroyRangeReverse_620e,
) {
    *ret = __exception_guard_noexceptions_27e3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3301(
    ret: *mut __exception_guard_noexceptions_1be5,
    __rollback: _AllocatorDestroyRangeReverse_c61f,
) {
    *ret = __exception_guard_noexceptions_1be5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_47c0(
    ret: *mut __exception_guard_noexceptions_4219,
    __rollback: _AllocatorDestroyRangeReverse_ce5a,
) {
    *ret = __exception_guard_noexceptions_4219::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_94be(
    ret: *mut __exception_guard_noexceptions_3b70,
    __rollback: _AllocatorDestroyRangeReverse_7eda,
) {
    *ret = __exception_guard_noexceptions_3b70::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cc6c(
    ret: *mut __exception_guard_noexceptions_44ea,
    __rollback: _AllocatorDestroyRangeReverse_8b8b,
) {
    *ret = __exception_guard_noexceptions_44ea::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cc61(
    ret: *mut __exception_guard_noexceptions_ac9a,
    __rollback: _AllocatorDestroyRangeReverse_51b3,
) {
    *ret = __exception_guard_noexceptions_ac9a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ad66(
    ret: *mut __exception_guard_noexceptions_190e,
    __rollback: _AllocatorDestroyRangeReverse_5553,
) {
    *ret = __exception_guard_noexceptions_190e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_325b(
    ret: *mut __exception_guard_noexceptions_4bfd,
    __rollback: _AllocatorDestroyRangeReverse_0dd9,
) {
    *ret = __exception_guard_noexceptions_4bfd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5e17(
    ret: *mut __exception_guard_noexceptions_bf26,
    __rollback: _AllocatorDestroyRangeReverse_d467,
) {
    *ret = __exception_guard_noexceptions_bf26::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b8bd(
    ret: *mut __exception_guard_noexceptions_8d8b,
    __rollback: _AllocatorDestroyRangeReverse_10f5,
) {
    *ret = __exception_guard_noexceptions_8d8b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fdcc(
    ret: *mut __exception_guard_noexceptions_1739,
    __rollback: _AllocatorDestroyRangeReverse_dc4d,
) {
    *ret = __exception_guard_noexceptions_1739::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_768a(
    ret: *mut __exception_guard_noexceptions_3964,
    __rollback: _AllocatorDestroyRangeReverse_1aa0,
) {
    *ret = __exception_guard_noexceptions_3964::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_061b(
    ret: *mut __exception_guard_noexceptions_5064,
    __rollback: _AllocatorDestroyRangeReverse_d0c0,
) {
    *ret = __exception_guard_noexceptions_5064::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2d57(
    ret: *mut __exception_guard_noexceptions_7563,
    __rollback: _AllocatorDestroyRangeReverse_9776,
) {
    *ret = __exception_guard_noexceptions_7563::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a383(
    ret: *mut __exception_guard_noexceptions_09ac,
    __rollback: _AllocatorDestroyRangeReverse_9365,
) {
    *ret = __exception_guard_noexceptions_09ac::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3ec1(
    ret: *mut __exception_guard_noexceptions_e7a9,
    __rollback: _AllocatorDestroyRangeReverse_9b48,
) {
    *ret = __exception_guard_noexceptions_e7a9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_24de(
    ret: *mut __exception_guard_noexceptions_df5d,
    __rollback: _AllocatorDestroyRangeReverse_64bd,
) {
    *ret = __exception_guard_noexceptions_df5d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_75a1(
    ret: *mut __exception_guard_noexceptions_7968,
    __rollback: _AllocatorDestroyRangeReverse_9e43,
) {
    *ret = __exception_guard_noexceptions_7968::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4428(
    ret: *mut __exception_guard_noexceptions_2dc7,
    __rollback: _AllocatorDestroyRangeReverse_7da3,
) {
    *ret = __exception_guard_noexceptions_2dc7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1687(
    ret: *mut __exception_guard_noexceptions_b3c6,
    __rollback: _AllocatorDestroyRangeReverse_7c13,
) {
    *ret = __exception_guard_noexceptions_b3c6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_98fd(
    ret: *mut __exception_guard_noexceptions_2756,
    __rollback: _AllocatorDestroyRangeReverse_2f12,
) {
    *ret = __exception_guard_noexceptions_2756::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d24a(
    ret: *mut __exception_guard_noexceptions_8e91,
    __rollback: _AllocatorDestroyRangeReverse_8081,
) {
    *ret = __exception_guard_noexceptions_8e91::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3f9d(
    ret: *mut __exception_guard_noexceptions_90d6,
    __rollback: _AllocatorDestroyRangeReverse_13d7,
) {
    *ret = __exception_guard_noexceptions_90d6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8c91(
    ret: *mut __exception_guard_noexceptions_fae8,
    __rollback: _AllocatorDestroyRangeReverse_b003,
) {
    *ret = __exception_guard_noexceptions_fae8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_96bd(
    ret: *mut __exception_guard_noexceptions_301c,
    __rollback: _AllocatorDestroyRangeReverse_9335,
) {
    *ret = __exception_guard_noexceptions_301c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b82d(
    ret: *mut __exception_guard_noexceptions_c7cb,
    __rollback: _AllocatorDestroyRangeReverse_2d4f,
) {
    *ret = __exception_guard_noexceptions_c7cb::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_686d(
    ret: *mut __exception_guard_noexceptions_9b6b,
    __rollback: _AllocatorDestroyRangeReverse_beaa,
) {
    *ret = __exception_guard_noexceptions_9b6b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e36c(
    ret: *mut __exception_guard_noexceptions_89ac,
    __rollback: _AllocatorDestroyRangeReverse_e8bc,
) {
    *ret = __exception_guard_noexceptions_89ac::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_52cc(
    ret: *mut __exception_guard_noexceptions_56f3,
    __rollback: _AllocatorDestroyRangeReverse_4c2f,
) {
    *ret = __exception_guard_noexceptions_56f3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e536(
    ret: *mut __exception_guard_noexceptions_451c,
    __rollback: _AllocatorDestroyRangeReverse_d8c1,
) {
    *ret = __exception_guard_noexceptions_451c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d9eb(
    ret: *mut __exception_guard_noexceptions_450e,
    __rollback: _AllocatorDestroyRangeReverse_906e,
) {
    *ret = __exception_guard_noexceptions_450e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_00ad(
    ret: *mut __exception_guard_noexceptions_1873,
    __rollback: _AllocatorDestroyRangeReverse_1cd5,
) {
    *ret = __exception_guard_noexceptions_1873::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2728(
    ret: *mut __exception_guard_noexceptions_f5df,
    __rollback: _AllocatorDestroyRangeReverse_1794,
) {
    *ret = __exception_guard_noexceptions_f5df::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_78eb(
    ret: *mut __exception_guard_noexceptions_1a9e,
    __rollback: _AllocatorDestroyRangeReverse_f5ad,
) {
    *ret = __exception_guard_noexceptions_1a9e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9a0b(
    ret: *mut __exception_guard_noexceptions_e5c2,
    __rollback: _AllocatorDestroyRangeReverse_8c1b,
) {
    *ret = __exception_guard_noexceptions_e5c2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0a0c(
    ret: *mut __exception_guard_noexceptions_1fd0,
    __rollback: _AllocatorDestroyRangeReverse_d103,
) {
    *ret = __exception_guard_noexceptions_1fd0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a46b(
    ret: *mut __exception_guard_noexceptions_6965,
    __rollback: _AllocatorDestroyRangeReverse_893e,
) {
    *ret = __exception_guard_noexceptions_6965::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_19a0(
    ret: *mut __exception_guard_noexceptions_f57b,
    __rollback: _AllocatorDestroyRangeReverse_63e7,
) {
    *ret = __exception_guard_noexceptions_f57b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_22c8(
    ret: *mut __exception_guard_noexceptions_a6c4,
    __rollback: _AllocatorDestroyRangeReverse_9321,
) {
    *ret = __exception_guard_noexceptions_a6c4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_02ef(
    ret: *mut __exception_guard_noexceptions_f950,
    __rollback: _AllocatorDestroyRangeReverse_00c8,
) {
    *ret = __exception_guard_noexceptions_f950::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_474c(
    ret: *mut __exception_guard_noexceptions_7ffa,
    __rollback: _AllocatorDestroyRangeReverse_5cbb,
) {
    *ret = __exception_guard_noexceptions_7ffa::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a534(
    ret: *mut __exception_guard_noexceptions_1413,
    __rollback: _AllocatorDestroyRangeReverse_63d1,
) {
    *ret = __exception_guard_noexceptions_1413::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_5144(
    ret: *mut __exception_guard_noexceptions_fa26,
    __rollback: _AllocatorDestroyRangeReverse_d6ec,
) {
    *ret = __exception_guard_noexceptions_fa26::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f8dc(
    ret: *mut __exception_guard_noexceptions_c777,
    __rollback: _AllocatorDestroyRangeReverse_846c,
) {
    *ret = __exception_guard_noexceptions_c777::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f3a8(
    ret: *mut __exception_guard_noexceptions_7cd8,
    __rollback: _AllocatorDestroyRangeReverse_0e1a,
) {
    *ret = __exception_guard_noexceptions_7cd8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_df89(
    ret: *mut __exception_guard_noexceptions_845b,
    __rollback: _AllocatorDestroyRangeReverse_c3e3,
) {
    *ret = __exception_guard_noexceptions_845b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8d3e(
    ret: *mut __exception_guard_noexceptions_808a,
    __rollback: _AllocatorDestroyRangeReverse_68ab,
) {
    *ret = __exception_guard_noexceptions_808a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_790e(
    ret: *mut __exception_guard_noexceptions_0d6c,
    __rollback: _AllocatorDestroyRangeReverse_ab7a,
) {
    *ret = __exception_guard_noexceptions_0d6c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_46e4(
    ret: *mut __exception_guard_noexceptions_0176,
    __rollback: _AllocatorDestroyRangeReverse_2329,
) {
    *ret = __exception_guard_noexceptions_0176::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d863(
    ret: *mut __exception_guard_noexceptions_281a,
    __rollback: _AllocatorDestroyRangeReverse_4fa2,
) {
    *ret = __exception_guard_noexceptions_281a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fd24(
    ret: *mut __exception_guard_noexceptions_2e54,
    __rollback: _AllocatorDestroyRangeReverse_5c43,
) {
    *ret = __exception_guard_noexceptions_2e54::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e67f(
    ret: *mut __exception_guard_noexceptions_ce6b,
    __rollback: _AllocatorDestroyRangeReverse_6314,
) {
    *ret = __exception_guard_noexceptions_ce6b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_daff(
    ret: *mut __exception_guard_noexceptions_b3f8,
    __rollback: _AllocatorDestroyRangeReverse_d947,
) {
    *ret = __exception_guard_noexceptions_b3f8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3678(
    ret: *mut __exception_guard_noexceptions_a7f8,
    __rollback: _AllocatorDestroyRangeReverse_8d33,
) {
    *ret = __exception_guard_noexceptions_a7f8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d095(
    ret: *mut __exception_guard_noexceptions_893d,
    __rollback: _AllocatorDestroyRangeReverse_8f5f,
) {
    *ret = __exception_guard_noexceptions_893d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9962(
    ret: *mut __exception_guard_noexceptions_e289,
    __rollback: _AllocatorDestroyRangeReverse_35db,
) {
    *ret = __exception_guard_noexceptions_e289::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6748(
    ret: *mut __exception_guard_noexceptions_afbd,
    __rollback: _AllocatorDestroyRangeReverse_1653,
) {
    *ret = __exception_guard_noexceptions_afbd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c643(
    ret: *mut __exception_guard_noexceptions_673b,
    __rollback: _AllocatorDestroyRangeReverse_2159,
) {
    *ret = __exception_guard_noexceptions_673b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3ff2(
    ret: *mut __exception_guard_noexceptions_6621,
    __rollback: _AllocatorDestroyRangeReverse_786a,
) {
    *ret = __exception_guard_noexceptions_6621::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f760(
    ret: *mut __exception_guard_noexceptions_e56d,
    __rollback: _AllocatorDestroyRangeReverse_918c,
) {
    *ret = __exception_guard_noexceptions_e56d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4bc1(
    ret: *mut __exception_guard_noexceptions_bf52,
    __rollback: _AllocatorDestroyRangeReverse_5313,
) {
    *ret = __exception_guard_noexceptions_bf52::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_42a6(
    ret: *mut __exception_guard_noexceptions_f785,
    __rollback: _AllocatorDestroyRangeReverse_5183,
) {
    *ret = __exception_guard_noexceptions_f785::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c4c1(
    ret: *mut __exception_guard_noexceptions_099a,
    __rollback: _AllocatorDestroyRangeReverse_0e41,
) {
    *ret = __exception_guard_noexceptions_099a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4436(
    ret: *mut __exception_guard_noexceptions_6237,
    __rollback: _AllocatorDestroyRangeReverse_fe70,
) {
    *ret = __exception_guard_noexceptions_6237::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f319(
    ret: *mut __exception_guard_noexceptions_ed18,
    __rollback: _AllocatorDestroyRangeReverse_ded5,
) {
    *ret = __exception_guard_noexceptions_ed18::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ac04(
    ret: *mut __exception_guard_noexceptions_d830,
    __rollback: _AllocatorDestroyRangeReverse_770f,
) {
    *ret = __exception_guard_noexceptions_d830::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_86bf(
    ret: *mut __exception_guard_noexceptions_4f1b,
    __rollback: _AllocatorDestroyRangeReverse_340c,
) {
    *ret = __exception_guard_noexceptions_4f1b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f9dd(
    ret: *mut __exception_guard_noexceptions_4db7,
    __rollback: _AllocatorDestroyRangeReverse_6eb6,
) {
    *ret = __exception_guard_noexceptions_4db7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c556(
    ret: *mut __exception_guard_noexceptions_4265,
    __rollback: _AllocatorDestroyRangeReverse_e5d7,
) {
    *ret = __exception_guard_noexceptions_4265::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_30df(
    ret: *mut __exception_guard_noexceptions_3f32,
    __rollback: _AllocatorDestroyRangeReverse_c810,
) {
    *ret = __exception_guard_noexceptions_3f32::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e46f(
    ret: *mut __exception_guard_noexceptions_139b,
    __rollback: _AllocatorDestroyRangeReverse_df2c,
) {
    *ret = __exception_guard_noexceptions_139b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f3d8(
    ret: *mut __exception_guard_noexceptions_1adc,
    __rollback: _AllocatorDestroyRangeReverse_d880,
) {
    *ret = __exception_guard_noexceptions_1adc::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e02e(
    ret: *mut __exception_guard_noexceptions_3130,
    __rollback: _AllocatorDestroyRangeReverse_c25d,
) {
    *ret = __exception_guard_noexceptions_3130::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8c85(
    ret: *mut __exception_guard_noexceptions_2448,
    __rollback: _AllocatorDestroyRangeReverse_76d9,
) {
    *ret = __exception_guard_noexceptions_2448::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d0b1(
    ret: *mut __exception_guard_noexceptions_78cc,
    __rollback: _AllocatorDestroyRangeReverse_425d,
) {
    *ret = __exception_guard_noexceptions_78cc::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cea7(
    ret: *mut __exception_guard_noexceptions_7bc8,
    __rollback: _AllocatorDestroyRangeReverse_bcf8,
) {
    *ret = __exception_guard_noexceptions_7bc8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2ecb(
    ret: *mut __exception_guard_noexceptions_611f,
    __rollback: _AllocatorDestroyRangeReverse_b35a,
) {
    *ret = __exception_guard_noexceptions_611f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ccbf(
    ret: *mut __exception_guard_noexceptions_10db,
    __rollback: _AllocatorDestroyRangeReverse_5627,
) {
    *ret = __exception_guard_noexceptions_10db::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_735d(
    ret: *mut __exception_guard_noexceptions_9ec0,
    __rollback: _AllocatorDestroyRangeReverse_cf78,
) {
    *ret = __exception_guard_noexceptions_9ec0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8ad9(
    ret: *mut __exception_guard_noexceptions_1431,
    __rollback: _AllocatorDestroyRangeReverse_997f,
) {
    *ret = __exception_guard_noexceptions_1431::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b03c(
    ret: *mut __exception_guard_noexceptions_1bbf,
    __rollback: _AllocatorDestroyRangeReverse_79dc,
) {
    *ret = __exception_guard_noexceptions_1bbf::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_845b(
    ret: *mut __exception_guard_noexceptions_295d,
    __rollback: _AllocatorDestroyRangeReverse_38bb,
) {
    *ret = __exception_guard_noexceptions_295d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_857d(
    ret: *mut __exception_guard_noexceptions_b5f1,
    __rollback: _AllocatorDestroyRangeReverse_89c6,
) {
    *ret = __exception_guard_noexceptions_b5f1::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6d51(
    ret: *mut __exception_guard_noexceptions_a4fe,
    __rollback: _AllocatorDestroyRangeReverse_02cd,
) {
    *ret = __exception_guard_noexceptions_a4fe::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d914(
    ret: *mut __exception_guard_noexceptions_d5cf,
    __rollback: _AllocatorDestroyRangeReverse_968f,
) {
    *ret = __exception_guard_noexceptions_d5cf::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_4006(
    ret: *mut __exception_guard_noexceptions_782c,
    __rollback: _AllocatorDestroyRangeReverse_e26f,
) {
    *ret = __exception_guard_noexceptions_782c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2f5b(
    ret: *mut __exception_guard_noexceptions_dbf2,
    __rollback: _AllocatorDestroyRangeReverse_765c,
) {
    *ret = __exception_guard_noexceptions_dbf2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ad44(
    ret: *mut __exception_guard_noexceptions_a4cd,
    __rollback: _AllocatorDestroyRangeReverse_9a08,
) {
    *ret = __exception_guard_noexceptions_a4cd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b0d9(
    ret: *mut __exception_guard_noexceptions_f7f6,
    __rollback: _AllocatorDestroyRangeReverse_93da,
) {
    *ret = __exception_guard_noexceptions_f7f6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9e12(
    ret: *mut __exception_guard_noexceptions_b21e,
    __rollback: _AllocatorDestroyRangeReverse_9491,
) {
    *ret = __exception_guard_noexceptions_b21e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_7423(
    ret: *mut __exception_guard_noexceptions_61ef,
    __rollback: _AllocatorDestroyRangeReverse_0181,
) {
    *ret = __exception_guard_noexceptions_61ef::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_ccdb(
    ret: *mut __exception_guard_noexceptions_87f3,
    __rollback: _AllocatorDestroyRangeReverse_0809,
) {
    *ret = __exception_guard_noexceptions_87f3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3a55(
    ret: *mut __exception_guard_noexceptions_bd33,
    __rollback: _AllocatorDestroyRangeReverse_4099,
) {
    *ret = __exception_guard_noexceptions_bd33::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_c740(
    ret: *mut __exception_guard_noexceptions_e5c5,
    __rollback: _AllocatorDestroyRangeReverse_832a,
) {
    *ret = __exception_guard_noexceptions_e5c5::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0fc8(
    ret: *mut __exception_guard_noexceptions_3775,
    __rollback: _AllocatorDestroyRangeReverse_5362,
) {
    *ret = __exception_guard_noexceptions_3775::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9dc6(
    ret: *mut __exception_guard_noexceptions_7a02,
    __rollback: _AllocatorDestroyRangeReverse_a0cf,
) {
    *ret = __exception_guard_noexceptions_7a02::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2f23(
    ret: *mut __exception_guard_noexceptions_b55d,
    __rollback: _AllocatorDestroyRangeReverse_d726,
) {
    *ret = __exception_guard_noexceptions_b55d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3d63(
    ret: *mut __exception_guard_noexceptions_7b8b,
    __rollback: _AllocatorDestroyRangeReverse_0dd7,
) {
    *ret = __exception_guard_noexceptions_7b8b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1028(
    ret: *mut __exception_guard_noexceptions_8abd,
    __rollback: _AllocatorDestroyRangeReverse_b649,
) {
    *ret = __exception_guard_noexceptions_8abd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6757(
    ret: *mut __exception_guard_noexceptions_af5c,
    __rollback: _AllocatorDestroyRangeReverse_045f,
) {
    *ret = __exception_guard_noexceptions_af5c::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e52b(
    ret: *mut __exception_guard_noexceptions_0267,
    __rollback: _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr,
) {
    *ret = __exception_guard_noexceptions_0267::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_da67(
    ret: *mut __exception_guard_noexceptions_51c1,
    __rollback: _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr,
) {
    *ret = __exception_guard_noexceptions_51c1::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_fb8f(
    ret: *mut __exception_guard_noexceptions_5fb6,
    __rollback: _AllocatorDestroyRangeReverse_6cb2,
) {
    *ret = __exception_guard_noexceptions_5fb6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0f82(
    ret: *mut __exception_guard_noexceptions_6eee,
    __rollback: _AllocatorDestroyRangeReverse_9da7,
) {
    *ret = __exception_guard_noexceptions_6eee::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2668(
    ret: *mut __exception_guard_noexceptions_79ae,
    __rollback: _AllocatorDestroyRangeReverse_05d1,
) {
    *ret = __exception_guard_noexceptions_79ae::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9a8d(
    ret: *mut __exception_guard_noexceptions_a00a,
    __rollback: _AllocatorDestroyRangeReverse_0efc,
) {
    *ret = __exception_guard_noexceptions_a00a::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_de1a(
    ret: *mut __exception_guard_noexceptions_4952,
    __rollback: _AllocatorDestroyRangeReverse_d958,
) {
    *ret = __exception_guard_noexceptions_4952::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_579a(
    ret: *mut __exception_guard_noexceptions_10e6,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr,
) {
    *ret = __exception_guard_noexceptions_10e6::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_7734(
    ret: *mut __exception_guard_noexceptions_29fd,
    __rollback: _AllocatorDestroyRangeReverse_9b64,
) {
    *ret = __exception_guard_noexceptions_29fd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b43a(
    ret: *mut __exception_guard_noexceptions_ef10,
    __rollback: _AllocatorDestroyRangeReverse_3c96,
) {
    *ret = __exception_guard_noexceptions_ef10::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_96fa(
    ret: *mut __exception_guard_noexceptions_5b7d,
    __rollback: _AllocatorDestroyRangeReverse_9195,
) {
    *ret = __exception_guard_noexceptions_5b7d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8014(
    ret: *mut __exception_guard_noexceptions_53ad,
    __rollback: _AllocatorDestroyRangeReverse_cf76,
) {
    *ret = __exception_guard_noexceptions_53ad::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_99c7(
    ret: *mut __exception_guard_noexceptions_37a4,
    __rollback: _AllocatorDestroyRangeReverse_5eb5,
) {
    *ret = __exception_guard_noexceptions_37a4::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_6ad1(
    ret: *mut __exception_guard_noexceptions_1efe,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr,
) {
    *ret = __exception_guard_noexceptions_1efe::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0dc1(
    ret: *mut __exception_guard_noexceptions_0320,
    __rollback: _AllocatorDestroyRangeReverse_8061,
) {
    *ret = __exception_guard_noexceptions_0320::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_95a8(
    ret: *mut __exception_guard_noexceptions_a175,
    __rollback: _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr,
) {
    *ret = __exception_guard_noexceptions_a175::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8a977(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_08f93,
    __rollback: vector_GenerationLimit___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_08f93::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c80be(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b4a0d,
    __rollback: __Cr_vector_Value___destroy_vector_8f960,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b4a0d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_87e1d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_83b83,
    __rollback: vector_LastEdgeAndCounter___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_83b83::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d8fe7(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e12e9,
    __rollback: vector_OldLimit___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e12e9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_565a9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_92111,
    __rollback: __Cr_vector_TestCase___destroy_vector_4914d,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_92111::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9b3c9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6e1a1,
    __rollback: __Cr_vector_TestCase___destroy_vector_e8d2e,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6e1a1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8fe32(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_fb14f,
    __rollback: __Cr_vector_TestCase___destroy_vector_29e7c,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_fb14f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_02061(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e6878,
    __rollback: __Cr_vector_TestCase___destroy_vector_a8df2,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e6878::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0d309(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a3591,
    __rollback: vector_Wrapped_574a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a3591::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_07255(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d1195,
    __rollback: vector_YoungLimit___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d1195::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d8766(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f5692,
    __rollback: vector_bool___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f5692::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_97a5f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e81b4,
    __rollback: vector_i8_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e81b4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_592d2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8fe00,
    __rollback: vector_CustomSpaceIndex___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8fe00::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8d147(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_0fffe,
    __rollback: vector_2e1d___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_0fffe::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e6d46(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3e7b3,
    __rollback: vector_9c23___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3e7b3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_cb758(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7e82e,
    __rollback: vector_f5f1___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7e82e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c804c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_49e07,
    __rollback: vector_00e3___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_49e07::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f65bf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_96713,
    __rollback: vector_f70f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_96713::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bbf97(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_17d99,
    __rollback: vector_f974___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_17d99::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f358c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5b2d1,
    __rollback: vector_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5b2d1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5343f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_eec05,
    __rollback: vector_DictionaryEntry_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_eec05::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3cdeb(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3d86a,
    __rollback: vector_DictionaryEntry_vector_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3d86a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2d0bc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4cbee,
    __rollback: vector_DictionaryEntry_vector_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4cbee::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_acfbd(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f2f8c,
    __rollback: vector_DictionaryEntry_vector_u16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f2f8c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c6c09(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_df0ff,
    __rollback: vector_ElementOfImplCorpusType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_df0ff::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_df98b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3b17a,
    __rollback: vector_Edge___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3b17a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5d1cb(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_07a3d,
    __rollback: vector_State___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_07a3d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b1866(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e8291,
    __rollback: vector_StateTransition___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e8291::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c2c74(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7da86,
    __rollback: vector_ASTNode___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7da86::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8364b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a555e,
    __rollback: vector_IRObject___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a555e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e2bc8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e075c,
    __rollback: vector_i32_RecyclingZoneAllocator_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e075c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7f359(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7b7db,
    __rollback: vector_i32_ZoneIntAllocator___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7b7db::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c91fc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2cc51,
    __rollback: vector_i8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2cc51::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2c821(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ff58c,
    __rollback: vector_array_f64_8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ff58c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2689b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_72470,
    __rollback: vector_array_f32_16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_72470::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d6948(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c148d,
    __rollback: vector_array_f32_8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c148d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4c434(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2020d,
    __rollback: vector_array_i32_4___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2020d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_15372(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_06dd1,
    __rollback: vector_array_i16_16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_06dd1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9e307(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f88f6,
    __rollback: vector_array_i8_32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f88f6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6492a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8c3d2,
    __rollback: vector_array_u8_16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8c3d2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3b31d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_17865,
    __rollback: vector_array_u8_32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_17865::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_31149(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_82237,
    __rollback: vector_array_usize_12___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_82237::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a77bf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_40c13,
    __rollback: vector_array_usize_4___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_40c13::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3d383(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_11a9a,
    __rollback: vector_array_usize_8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_11a9a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_da0d1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_51dab,
    __rollback: vector_array_u16_16___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_51dab::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_11849(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_57da0,
    __rollback: vector_list_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_57da0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_60a81(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8f001,
    __rollback: vector_list_ElementOfImplCorpusType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8f001::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8442c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_74a36,
    __rollback: vector_list_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_74a36::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_69f97(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4f212,
    __rollback: vector_list_tuple_i8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4f212::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_45970(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2f09a,
    __rollback: vector_a928___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2f09a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_aa02f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_53123,
    __rollback: vector_ff05___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_53123::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_85ddb(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c478b,
    __rollback: vector_e717___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c478b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c00f8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ca2c6,
    __rollback: vector_list_tuple_string_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ca2c6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_27ebc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6cc21,
    __rollback: vector_479f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6cc21::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_355f2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_897c2,
    __rollback: vector_7d62___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_897c2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_56fd2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_2d31d,
    __rollback: vector_957a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_2d31d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_946aa(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3b457,
    __rollback: vector_4e46___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3b457::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_96db2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_22404,
    __rollback: vector_e374___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_22404::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ce713(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1339e,
    __rollback: vector_358e___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1339e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3b1f2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_75a7d,
    __rollback: vector_map_i32_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_75a7d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dc436(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7d2bd,
    __rollback: vector_optional_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7d2bd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_95a5c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dca2c,
    __rollback: vector_pair_const_i8_ptr_const_i8_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dca2c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3eaf9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_af53a,
    __rollback: vector_pair_const_UseCounterFeature_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_af53a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4ad18(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d5e88,
    __rollback: vector_pair_f64_usize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d5e88::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_18553(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c19fa,
    __rollback: vector_pair_i32_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c19fa::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7f70d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_182bd,
    __rollback: vector_pair_string_usize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_182bd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ca6af(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f2b9b,
    __rollback: vector_pair_string_ByteSize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f2b9b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_04783(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6feef,
    __rollback: vector_pair_vector_i32_vector_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6feef::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9ff88(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_40098,
    __rollback: vector_542c___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_40098::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_56ae8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_80c24,
    __rollback: vector_tuple_bool___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_80c24::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1a485(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a7dc7,
    __rollback: vector_tuple_i8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a7dc7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a06ae(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_bfb79,
    __rollback: vector_tuple_const_i8_ptr_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_bfb79::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d1a2b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_aa326,
    __rollback: vector_tuple_f64___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_aa326::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dd386(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5be18,
    __rollback: vector_164e___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5be18::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bb898(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7a1b3,
    __rollback: vector_9bb9___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7a1b3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c73cf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6e8e9,
    __rollback: vector_tuple_CopyableAny_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6e8e9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1d86d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e79e2,
    __rollback: vector_tuple_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e79e2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_32680(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e3db7,
    __rollback: vector_70a6___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e3db7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1d756(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_013f3,
    __rollback: vector_8c51___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_013f3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4db10(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3675d,
    __rollback: vector_a206___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3675d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d06cc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6bab2,
    __rollback: vector_59b6___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6bab2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_41b31(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9049f,
    __rollback: vector_7325___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9049f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0cb62(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1c1a0,
    __rollback: vector_ef39___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1c1a0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9ec18(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1ec2c,
    __rollback: vector_e5dc___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1ec2c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9d29a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_acde7,
    __rollback: vector_3270___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_acde7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_be55e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c3de4,
    __rollback: vector_ef34___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c3de4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4f795(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_8db7e,
    __rollback: vector_tuple_ElementOfImplCorpusType_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_8db7e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c3062(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d27ce,
    __rollback: vector_tuple_ElementOfImplCorpusType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d27ce::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6a880(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b0d8e,
    __rollback: vector_7d3a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b0d8e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_32440(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d975e,
    __rollback: vector_tuple_i32_i32_tuple_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d975e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f533f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1a5a2,
    __rollback: vector_tuple_i32_i32_vector_u8_bool___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1a5a2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4a764(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3c4c6,
    __rollback: vector_tuple_i32_i32_vector_u8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3c4c6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_35b4c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_823b8,
    __rollback: vector_tuple_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_823b8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7224c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_35608,
    __rollback: vector_tuple_array_i32_4___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_35608::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d46b8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_40444,
    __rollback: vector_tuple_list_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_40444::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_62752(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ff921,
    __rollback: vector_tuple_list_i32_list_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ff921::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_848f8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d1e9e,
    __rollback: vector_c082___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d1e9e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5886f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9e703,
    __rollback: vector_e2f6___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9e703::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_46e1c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7eba1,
    __rollback: vector_fd53___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7eba1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_20969(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d6398,
    __rollback: vector_5554___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d6398::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_43b76(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f56bf,
    __rollback: vector_82ca___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f56bf::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_81a64(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_516dc,
    __rollback: vector_9887___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_516dc::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_cd330(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1b87e,
    __rollback: vector_891e___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1b87e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_66fa9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c0b40,
    __rollback: vector_tuple_string_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c0b40::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f392a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f8e26,
    __rollback: vector_tuple_string_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f8e26::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_60c40(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_26174,
    __rollback: vector_tuple_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_26174::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_75c5d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1c2c8,
    __rollback: vector_0e9d___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1c2c8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5d3e9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1dfe8,
    __rollback: vector_tuple_tuple_CopyableAny___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1dfe8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_629a6(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5839e,
    __rollback: vector_304f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5839e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_643c1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_95ad6,
    __rollback: vector_0429___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_95ad6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0e944(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7ec7d,
    __rollback: vector_e52f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7ec7d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c7841(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d94dd,
    __rollback: vector_7609___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d94dd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4a8cf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b4c34,
    __rollback: vector_934a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b4c34::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_df1b5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_49a76,
    __rollback: vector_2619___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_49a76::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_12d88(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_28721,
    __rollback: vector_b57b___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_28721::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d8715(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_bbfe0,
    __rollback: vector_d124___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_bbfe0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_73c7d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c5c12,
    __rollback: vector_tuple_variant_Flag_Flag___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c5c12::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4d829(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7c4a0,
    __rollback: vector_tuple_vector_i32_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7c4a0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_58412(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_32bec,
    __rollback: vector_tuple_u8_ElementOfImplCorpusType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_32bec::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_18d9a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6673d,
    __rollback: vector_tuple_u32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6673d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b7c46(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_85e01,
    __rollback: vector_unique_ptr_MutexTestThread___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_85e01::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_81a9a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f0e2b,
    __rollback: vector_8556___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f0e2b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3f71d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ab8d4,
    __rollback: vector_a57f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ab8d4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c1660(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7597b,
    __rollback: vector_27c8___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7597b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_68c85(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1cebd,
    __rollback: vector_536b___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1cebd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1f2f2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d5ae4,
    __rollback: vector_7d2a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d5ae4::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_94a74(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f045b,
    __rollback: vector_0d6f___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f045b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_fcb37(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_50704,
    __rollback: vector_1f82___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_50704::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5ef7a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_478a6,
    __rollback: vector_165a___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_478a6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_fe417(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e79c6,
    __rollback: vector_a654___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e79c6::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f4dea(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a806a,
    __rollback: vector_743c___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a806a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_73c16(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_68675,
    __rollback: vector_a416___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_68675::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c5394(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_c789d,
    __rollback: vector_e284___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_c789d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_029e3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_01c5d,
    __rollback: vector_variant_Flag_Flag___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_01c5d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a3e5b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_dc432,
    __rollback: vector_vector_LastEdgeAndCounter___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_dc432::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dc44b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6463a,
    __rollback: vector_vector_bool___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6463a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a0011(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_337e7,
    __rollback: vector_vector_Edge___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_337e7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_89e9b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_19b35,
    __rollback: vector_vector_i32___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_19b35::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_30dc9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_50a39,
    __rollback: vector_vector_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_50a39::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5fd0c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ccbae,
    __rollback: vector_Matcher_Node_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ccbae::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_aa848(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3c6c0,
    __rollback: vector_usize_StrongRootAllocator_usize___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3c6c0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1475f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ff7b7,
    __rollback: vector_DefaultExportKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ff7b7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b494d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ec948,
    __rollback: vector_DriverActionKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ec948::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_92fc3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_85c43,
    __rollback: vector_EdgeKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_85c43::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_cf9cb(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d1d1d,
    __rollback: vector_OpKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d1d1d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5e47a(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_011f7,
    __rollback: vector_SyntheticModuleKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_011f7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_96aa4(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a14ff,
    __rollback: vector_ThenSettleKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a14ff::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_018a5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_16840,
    __rollback: vector_WrapperKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_16840::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7fe30(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_36438,
    __rollback: vector_Global_Function___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_36438::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_dd363(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_52111,
    __rollback: vector_Local_String____destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_52111::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bef8c(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ca708,
    __rollback: vector_MemoryRange___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ca708::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9105e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_218b7,
    __rollback: __Cr_vector_Chunk___destroy_vector_b5a7d,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_218b7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a2d4f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5184a,
    __rollback: vector_TracedReference_Object___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5184a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1521b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a9342,
    __rollback: vector_SharedFlag___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a9342::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c2a1f(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f0bf9,
    __rollback: vector_ThreadId___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f0bf9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c09de(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6a379,
    __rollback: vector_TestClass1___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6a379::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_69fb8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_41073,
    __rollback: vector_ScopeType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_41073::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8554d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4533c,
    __rollback: vector_ObjectRequest___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4533c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c4322(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7ffd9,
    __rollback: vector_SnapshotScopeId___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7ffd9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_92ae5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7634c,
    __rollback: vector_DirectHandleUnchecked_String____destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7634c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a6598(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ac65a,
    __rollback: vector_FlagAndName___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ac65a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_026b1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_67d60,
    __rollback: vector_Handle_JSArray___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_67d60::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1ce76(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_186a5,
    __rollback: vector_HeapEntry_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_186a5::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9f110(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_76887,
    __rollback: vector_LocalUnchecked_FixedArray___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_76887::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_266a9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_21828,
    __rollback: vector_MachineType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_21828::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_62b77(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b41fd,
    __rollback: vector_MicrotaskQueueTestConfig___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b41fd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_15e50(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3fc35,
    __rollback: vector_NumberFormatSpan___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3fc35::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1bc03(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_0eded,
    __rollback: vector_PropertyDetails___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_0eded::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_de163(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e0113,
    __rollback: vector_FunctionId___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e0113::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8f9b8(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d652c,
    __rollback: vector_Tagged_Object___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d652c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_01582(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ff654,
    __rollback: vector_ParameterType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ff654::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_f6b89(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_55d1d,
    __rollback: vector_AllocatedOperand___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_55d1d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_158a7(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_aaf37,
    __rollback: vector_ConstantOperand___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_aaf37::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ac03e(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_04410,
    __rollback: vector_ElementAccess___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_04410::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a75bc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_bf39e,
    __rollback: vector_InstructionOperand___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_bf39e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1a0fb(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d8975,
    __rollback: vector_WriteBarrierKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d8975::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4fee2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7f89d,
    __rollback: __Cr_vector_SharedOperator___destroy_vector_78228,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7f89d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2c164(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7cd2e,
    __rollback: __Cr_vector_SharedOperator___destroy_vector_4222f,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7cd2e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_534e1(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a6fe3,
    __rollback: vector_PureOperator___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a6fe3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_44689(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d9bde,
    __rollback: vector_BinaryOperation___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d9bde::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b4af0(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f87ba,
    __rollback: vector_LoadWithToInt64Extension___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f87ba::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7c2c9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_438da,
    __rollback: vector_MachInst2___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_438da::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_acd04(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e3be9,
    __rollback: vector_MemoryAccess___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e3be9::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_95efc(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_5e756,
    __rollback: vector_AddOrSub128___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_5e756::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8c7c2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_97e08,
    __rollback: vector_ArchShuffle___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_97e08::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_03234(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_50e95,
    __rollback: vector_BoundedLoop___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_50e95::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3375b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_167b8,
    __rollback: vector_BoundedPartialLoop___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_167b8::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9d8be(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6eda2,
    __rollback: vector_Float32Type___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6eda2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_41225(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_b97ec,
    __rollback: vector_Float64Type___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_b97ec::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_13b49(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_36741,
    __rollback: vector_OverflowBinopOp___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_36741::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3a768(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_fdb35,
    __rollback: vector_ShuffleWithZeroInput___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_fdb35::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_27b26(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4168f,
    __rollback: vector_SwizzleConstants___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4168f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1604b(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_97504,
    __rollback: vector_Word32Type___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_97504::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c2fd3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_66f67,
    __rollback: vector_Word64Type___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_66f67::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bd5ff(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_f4c0d,
    __rollback: vector_TestCaseData___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_f4c0d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ac214(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_702a3,
    __rollback: vector_Flag___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_702a3::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_8f0d2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_3a191,
    __rollback: vector_Node_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_3a191::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_d218d(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_36112,
    __rollback: vector_Symbol_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_36112::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_2cb02(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_ed24c,
    __rollback: vector_BreakPoint___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_ed24c::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c9b36(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_d8f9a,
    __rollback: vector_BreakpointValues___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_d8f9a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e3820(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_9ff21,
    __rollback: vector_DebugSideTableEntry___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_9ff21::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_954ef(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_a14f7,
    __rollback: vector_AddressType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_a14f7::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6cdd4(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_7adad,
    __rollback: vector_CompileType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_7adad::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1c4e9(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_6ad27,
    __rollback: vector_Value___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_6ad27::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_396cf(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_72d17,
    __rollback: vector_FuzzExtMulPairwiseTree___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_72d17::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_76b78(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_32286,
    __rollback: vector_GenericKind___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_32286::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ae8de(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_4ab38,
    __rollback: vector_Nullability___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_4ab38::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_14615(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_e0f81,
    __rollback: vector_TrapHandlerStyle___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_e0f81::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_edfa2(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_908a0,
    __rollback: vector_WasmCodeRange___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_908a0::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_3a9d0(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_54b15,
    __rollback: vector_WasmOpcode___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_54b15::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4c3d3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_20b8d,
    __rollback: vector_WasmValue___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_20b8d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_a7ea3(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_03a80,
    __rollback: vector_FieldType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_03a80::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_48487(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_31aec,
    __rollback: vector_RecursionGroup___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_31aec::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e37f5(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_053af,
    __rollback: vector_SubType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_053af::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c1653(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_1d40f,
    __rollback: vector_ValType___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_1d40f::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_06e63(
    ret: *mut __Cr___exception_guard_noexceptions___destroy_vector_424a8,
    __rollback: vector_void_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_noexceptions___destroy_vector_424a8::new(__rollback);
}
