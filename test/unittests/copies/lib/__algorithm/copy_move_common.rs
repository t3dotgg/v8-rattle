//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::copy_backward::__copy_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398, __rewrap_range_const_i8_ptr_3250,
};
use crate::lib::__bit_reference::__bit_iterator_vector_bool_0;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a, __in_out_result_const_i32_ptr_i32_ptr,
    __in_out_result_const_i8_ptr_88eb, __in_out_result_f64_ptr_f64_ptr, __in_out_result_i32_ptr_i32_ptr,
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr, __in_out_result_u8_ptr_u8_ptr,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_243f, __rewrap_iter_668b, __rewrap_iter_MemoryRange_ptr_12e0, __rewrap_iter_Value_ptr_1acc,
    __rewrap_iter_f64_ptr_f64_ptr_3aa2, __rewrap_iter_f84f, __rewrap_iter_f94b, __rewrap_iter_i32_ptr_i32_ptr_1eb3,
    __rewrap_iter_i32_ptr_ptr_27c3, __rewrap_iter_string_view_ptr_4283, __rewrap_iter_u16_ptr_u16_ptr_246f,
    __rewrap_iter_u8_ptr_u8_ptr_62e3, __unwrap_iter_1c2c, __unwrap_iter_4575, __unwrap_iter_4941, __unwrap_iter_624e,
    __unwrap_iter_MemoryRange_ptr_d051, __unwrap_iter_Value_ptr_a5dc, __unwrap_iter_cdf1, __unwrap_iter_f64_ptr_78d3,
    __unwrap_iter_i16_ptr_66f4, __unwrap_iter_i32_ptr_75bc, __unwrap_iter_i32_ptr_ptr_7e1d, __unwrap_iter_i8_ptr_a6e6,
    __unwrap_iter_string_view_ptr_1136, __unwrap_iter_u16_ptr_e878, __unwrap_iter_u8_ptr_6b9a,
};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca, __rewrap_range_41d4,
    __rewrap_range_MemoryRange_ptr_2e73, __rewrap_range_const_i32_ptr_9f48, __rewrap_range_const_u16_ptr_cc02,
    __rewrap_range_const_u8_ptr_5ee3, __rewrap_range_f64_ptr_f64_ptr_f64_ptr, __rewrap_range_i32_ptr_i32_ptr_i32_ptr,
    __rewrap_range_i32_ptr_ptr_6a77, __rewrap_range_u8_ptr_u8_ptr_u8_ptr, __unwrap_range_93a3,
    __unwrap_range_MemoryRange_ptr_MemoryRange_ptr, __unwrap_range_const_i32_ptr_const_i32_ptr,
    __unwrap_range_const_u8_ptr_const_u8_ptr, __unwrap_range_f64_ptr_f64_ptr, __unwrap_range_f78f,
    __unwrap_range_i32_ptr_i32_ptr, __unwrap_range_i32_ptr_ptr_i32_ptr_ptr, __unwrap_range_u8_ptr_u8_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_const_i32_ptr,
    __wrap_iter_i32_ptr,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::{Handle_FixedArray, Handle_JSArray};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::copies::lib::__algorithm::in_out_result::__in_out_result_7536;
use crate::src::torque::earley_parser::Symbol;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa, __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9,
    __in_out_result_02b7, __in_out_result_036f, __in_out_result_0489, __in_out_result_0b8e, __in_out_result_0bf5,
    __in_out_result_1728, __in_out_result_1be3, __in_out_result_1e6a, __in_out_result_1ea8, __in_out_result_1f23,
    __in_out_result_1f3e, __in_out_result_2420, __in_out_result_296c, __in_out_result_29a2, __in_out_result_2c3e,
    __in_out_result_328c, __in_out_result_33ea, __in_out_result_34a4, __in_out_result_35ff, __in_out_result_3bab,
    __in_out_result_401d, __in_out_result_4072, __in_out_result_4298, __in_out_result_4500, __in_out_result_4582,
    __in_out_result_465d, __in_out_result_47f3, __in_out_result_48cd, __in_out_result_49a1, __in_out_result_49e1,
    __in_out_result_4ac1, __in_out_result_4b71, __in_out_result_52a0, __in_out_result_5315, __in_out_result_5427,
    __in_out_result_551b, __in_out_result_5892, __in_out_result_5a49, __in_out_result_60e2, __in_out_result_62bd,
    __in_out_result_62fd, __in_out_result_63dd, __in_out_result_6c1c, __in_out_result_6c2f, __in_out_result_6c39,
    __in_out_result_6c64, __in_out_result_6cf7, __in_out_result_6d06, __in_out_result_710b, __in_out_result_720e,
    __in_out_result_72a0, __in_out_result_7992, __in_out_result_8705, __in_out_result_893a, __in_out_result_8975,
    __in_out_result_8c18, __in_out_result_8d0b, __in_out_result_8e86, __in_out_result_9544, __in_out_result_9556,
    __in_out_result_99c4, __in_out_result_9b43, __in_out_result_ASTNode_ptr_ASTNode_ptr,
    __in_out_result_CopyableAny_ptr_CopyableAny_ptr, __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr,
    __in_out_result_Edge_ptr_Edge_ptr, __in_out_result_FieldType_ptr_FieldType_ptr,
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr, __in_out_result_FuzzTest_ptr_ptr_ee9f,
    __in_out_result_GenericKind_ptr_GenericKind_ptr, __in_out_result_Input_ptr_ptr_Input_ptr_ptr,
    __in_out_result_MemoryRange_ptr_MemoryRange_ptr, __in_out_result_Module_ptr_Module_ptr,
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr, __in_out_result_SubType_ptr_SubType_ptr,
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr, __in_out_result_ValType_ptr_ValType_ptr,
    __in_out_result_Value_ptr_Value_ptr, __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr,
    __in_out_result_WasmValue_ptr_WasmValue_ptr, __in_out_result___wrap_iter_Edge_ptr_Edge_ptr,
    __in_out_result___wrap_iter_i32_ptr_i32_ptr, __in_out_result_a15e, __in_out_result_a2c0, __in_out_result_a310,
    __in_out_result_a4a7, __in_out_result_a520, __in_out_result_a59f, __in_out_result_a857, __in_out_result_a911,
    __in_out_result_aad0, __in_out_result_ab2f, __in_out_result_ac40, __in_out_result_ac58, __in_out_result_ac6b,
    __in_out_result_ad2c, __in_out_result_b103, __in_out_result_b4c0, __in_out_result_b4cf, __in_out_result_b542,
    __in_out_result_b639, __in_out_result_b9c2, __in_out_result_bada, __in_out_result_bd83, __in_out_result_bda8,
    __in_out_result_bf7f, __in_out_result_c8ac, __in_out_result_ce04, __in_out_result_const_ASTNode_ptr_ASTNode_ptr,
    __in_out_result_const_Chunk_ptr_Chunk_ptr, __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr,
    __in_out_result_const_Edge_ptr_Edge_ptr, __in_out_result_const_Flag_ptr_Flag_ptr,
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_const_OldLimit_ptr_OldLimit_ptr,
    __in_out_result_const_OpKind_ptr_OpKind_ptr, __in_out_result_const_ValType_ptr_ValType_ptr,
    __in_out_result_const_Value_ptr_Value_ptr, __in_out_result_const_bool_ptr_8c42,
    __in_out_result_const_i16_ptr_i16_ptr, __in_out_result_const_i32_ptr_679a, __in_out_result_const_i8_ptr_i8_ptr,
    __in_out_result_const_i8_ptr_u16_ptr, __in_out_result_const_u16_ptr_24af, __in_out_result_const_u8_ptr_eb6d,
    __in_out_result_const_void_ptr_ptr_void_ptr_ptr, __in_out_result_d1f6, __in_out_result_d22a, __in_out_result_d3f4,
    __in_out_result_d6c7, __in_out_result_da32, __in_out_result_dd3a, __in_out_result_de6b, __in_out_result_df13,
    __in_out_result_df58, __in_out_result_e4de, __in_out_result_e5b9, __in_out_result_e6df, __in_out_result_e89a,
    __in_out_result_e924, __in_out_result_e94b, __in_out_result_e997, __in_out_result_eae7, __in_out_result_ecd0,
    __in_out_result_ed58, __in_out_result_edad, __in_out_result_f072, __in_out_result_f073, __in_out_result_f209,
    __in_out_result_f40b, __in_out_result_f68b, __in_out_result_f77f, __in_out_result_f846, __in_out_result_f862,
    __in_out_result_f9dd, __in_out_result_fa56, __in_out_result_fcce, __in_out_result_fe94, __in_out_result_ff7a,
    __in_out_result_i16_ptr_i16_ptr, __in_out_result_string_view_ptr_string_view_ptr, __in_out_result_u16_ptr_u16_ptr,
    __in_out_result_void_ptr_ptr_void_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_066a, __rewrap_iter_06ae, __rewrap_iter_09fa, __rewrap_iter_13ee, __rewrap_iter_1c22,
    __rewrap_iter_1fca, __rewrap_iter_210f, __rewrap_iter_2ae8, __rewrap_iter_31fb, __rewrap_iter_346d,
    __rewrap_iter_34ec, __rewrap_iter_392b, __rewrap_iter_39d7, __rewrap_iter_3af8, __rewrap_iter_3e77,
    __rewrap_iter_4083, __rewrap_iter_40ef, __rewrap_iter_40fe, __rewrap_iter_453a, __rewrap_iter_4821,
    __rewrap_iter_4cb5, __rewrap_iter_4e11, __rewrap_iter_534d, __rewrap_iter_5414, __rewrap_iter_5a7b,
    __rewrap_iter_5bf6, __rewrap_iter_5ca6, __rewrap_iter_61e3, __rewrap_iter_63e6, __rewrap_iter_658a,
    __rewrap_iter_6c89, __rewrap_iter_6d96, __rewrap_iter_7446, __rewrap_iter_77f7, __rewrap_iter_7c8d,
    __rewrap_iter_7e8c, __rewrap_iter_7e90, __rewrap_iter_8683, __rewrap_iter_88b3, __rewrap_iter_8bb8,
    __rewrap_iter_9251, __rewrap_iter_93fe, __rewrap_iter_9771, __rewrap_iter_9fa6, __rewrap_iter_ASTNode_ptr_f805,
    __rewrap_iter_AddOrSub128_ptr_29cf, __rewrap_iter_AddressType_ptr_5162, __rewrap_iter_ArchShuffle_ptr_c797,
    __rewrap_iter_BoundedLoop_ptr_69d1, __rewrap_iter_Chunk_ptr_b211, __rewrap_iter_CompileType_ptr_d9c1,
    __rewrap_iter_CopyableAny_ptr_3754, __rewrap_iter_EdgeKind_ptr_fb9a, __rewrap_iter_EdgeSpec_ptr_5c75,
    __rewrap_iter_Edge_ptr_0e66, __rewrap_iter_FieldType_ptr_c8ce, __rewrap_iter_FlagAndName_ptr_cf7f,
    __rewrap_iter_Flag_ptr_0e89, __rewrap_iter_Float32Type_ptr_6dfc, __rewrap_iter_Float64Type_ptr_d54c,
    __rewrap_iter_FunctionId_ptr_9942, __rewrap_iter_FuzzBinopOp_ptr_8827, __rewrap_iter_FuzzTest_ptr_ptr_e491,
    __rewrap_iter_GenericKind_ptr_b41c, __rewrap_iter_IndexValue_ptr_9dcc, __rewrap_iter_IndexValue_ptr_c4d4,
    __rewrap_iter_Input_ptr_ptr_1291, __rewrap_iter_MachInst2_ptr_be73, __rewrap_iter_MemoryAccess_ptr_47ab,
    __rewrap_iter_Module_ptr_fa5d, __rewrap_iter_Node_ptr_ptr_0c71, __rewrap_iter_Nullability_ptr_8a3a,
    __rewrap_iter_OldLimit_ptr_dee3, __rewrap_iter_OpKind_ptr_c687, __rewrap_iter_PureOperator_ptr_934e,
    __rewrap_iter_ScopeType_ptr_92eb, __rewrap_iter_SharedFlag_ptr_03f8, __rewrap_iter_StmtSpec_ptr_e2e1,
    __rewrap_iter_SubType_ptr_4b4b, __rewrap_iter_Symbol_ptr_ptr_3717, __rewrap_iter_Thread_ptr_ptr_ecbe,
    __rewrap_iter_ValType_ptr_adc3, __rewrap_iter_Value_ptr_2eb3, __rewrap_iter_WasmOpcode_ptr_0b58,
    __rewrap_iter_WasmValue_ptr_55a0, __rewrap_iter_Word32Type_ptr_6ab3, __rewrap_iter_Word64Type_ptr_fe9e,
    __rewrap_iter_WrapperKind_ptr_fe3a, __rewrap_iter_YoungLimit_ptr_fc89, __rewrap_iter_a01e, __rewrap_iter_a0e1,
    __rewrap_iter_a276, __rewrap_iter_a3aa, __rewrap_iter_a727, __rewrap_iter_abd9,
    __rewrap_iter_array_f32_16_ptr_a19e, __rewrap_iter_array_f32_8_ptr_4117, __rewrap_iter_array_f64_8_ptr_2c3e,
    __rewrap_iter_array_i16_16_ptr_c31f, __rewrap_iter_array_i32_4_ptr_0c6b, __rewrap_iter_array_i8_32_ptr_1d7a,
    __rewrap_iter_array_u16_16_ptr_70a1, __rewrap_iter_array_u8_16_ptr_0b82, __rewrap_iter_array_u8_32_ptr_37b7,
    __rewrap_iter_bc8b, __rewrap_iter_bd70, __rewrap_iter_c126, __rewrap_iter_c33d, __rewrap_iter_c413,
    __rewrap_iter_caca, __rewrap_iter_d1cc, __rewrap_iter_d4bd, __rewrap_iter_d7ad, __rewrap_iter_d9d1,
    __rewrap_iter_daa8, __rewrap_iter_daa9, __rewrap_iter_e43e, __rewrap_iter_e4e6, __rewrap_iter_f08c,
    __rewrap_iter_f352, __rewrap_iter_f51e, __rewrap_iter_f8f0, __rewrap_iter_f927, __rewrap_iter_i16_ptr_i16_ptr_016d,
    __rewrap_iter_i8_ptr_i8_ptr_c1d5, __rewrap_iter_void_ptr_ptr_c3b9, __unwrap_iter_007b, __unwrap_iter_0344,
    __unwrap_iter_0918, __unwrap_iter_0edc, __unwrap_iter_1833, __unwrap_iter_25c8, __unwrap_iter_28a8,
    __unwrap_iter_296b, __unwrap_iter_32b4, __unwrap_iter_34ee, __unwrap_iter_36a3, __unwrap_iter_36b0,
    __unwrap_iter_36f0, __unwrap_iter_37cb, __unwrap_iter_38dd, __unwrap_iter_3bf5, __unwrap_iter_3e3f,
    __unwrap_iter_4172, __unwrap_iter_47e6, __unwrap_iter_492b, __unwrap_iter_49f4, __unwrap_iter_4aa3,
    __unwrap_iter_4d10, __unwrap_iter_4d5e, __unwrap_iter_4dc1, __unwrap_iter_4f5b, __unwrap_iter_5398,
    __unwrap_iter_549f, __unwrap_iter_588a, __unwrap_iter_5b6a, __unwrap_iter_5e68, __unwrap_iter_632a,
    __unwrap_iter_6ac6, __unwrap_iter_6ae7, __unwrap_iter_6de4, __unwrap_iter_7310, __unwrap_iter_7339,
    __unwrap_iter_771c, __unwrap_iter_7b84, __unwrap_iter_7d58, __unwrap_iter_7f6f, __unwrap_iter_8c88,
    __unwrap_iter_8eeb, __unwrap_iter_8ffc, __unwrap_iter_90e9, __unwrap_iter_95a2, __unwrap_iter_9602,
    __unwrap_iter_9630, __unwrap_iter_98bc, __unwrap_iter_ASTNode_ptr_cce2, __unwrap_iter_AddOrSub128_ptr_f2dd,
    __unwrap_iter_AddressType_ptr_a6d4, __unwrap_iter_ArchShuffle_ptr_9fcd, __unwrap_iter_BoundedLoop_ptr_1c70,
    __unwrap_iter_Chunk_ptr_bddd, __unwrap_iter_CompileType_ptr_1694, __unwrap_iter_CopyableAny_ptr_24dd,
    __unwrap_iter_EdgeKind_ptr_426c, __unwrap_iter_EdgeSpec_ptr_e5da, __unwrap_iter_Edge_ptr_98a1,
    __unwrap_iter_FieldType_ptr_731e, __unwrap_iter_FlagAndName_ptr_d42a, __unwrap_iter_Flag_ptr_3d36,
    __unwrap_iter_Float32Type_ptr_5678, __unwrap_iter_Float64Type_ptr_0330, __unwrap_iter_FunctionId_ptr_362c,
    __unwrap_iter_FuzzBinopOp_ptr_a788, __unwrap_iter_FuzzTest_ptr_ptr_2ac6, __unwrap_iter_GenericKind_ptr_79cc,
    __unwrap_iter_IndexValue_ptr_a7a1, __unwrap_iter_IndexValue_ptr_e040, __unwrap_iter_Input_ptr_ptr_eee9,
    __unwrap_iter_MachInst2_ptr_24b6, __unwrap_iter_MemoryAccess_ptr_0531, __unwrap_iter_Module_ptr_ebd7,
    __unwrap_iter_Node_ptr_ptr_b02b, __unwrap_iter_Nullability_ptr_a5ff, __unwrap_iter_OldLimit_ptr_40e1,
    __unwrap_iter_OpKind_ptr_afb2, __unwrap_iter_PureOperator_ptr_0603, __unwrap_iter_ScopeType_ptr_ba88,
    __unwrap_iter_SharedFlag_ptr_c27e, __unwrap_iter_StmtSpec_ptr_3c72, __unwrap_iter_SubType_ptr_b029,
    __unwrap_iter_Symbol_ptr_ptr_8a96, __unwrap_iter_Thread_ptr_ptr_d8da, __unwrap_iter_ValType_ptr_b4a4,
    __unwrap_iter_Value_ptr_1916, __unwrap_iter_WasmOpcode_ptr_c6f9, __unwrap_iter_WasmValue_ptr_04f5,
    __unwrap_iter_Word32Type_ptr_b654, __unwrap_iter_Word64Type_ptr_df55, __unwrap_iter_WrapperKind_ptr_b051,
    __unwrap_iter_YoungLimit_ptr_ff69, __unwrap_iter_a662, __unwrap_iter_array_f32_16_ptr_5009,
    __unwrap_iter_array_f32_8_ptr_11ce, __unwrap_iter_array_f64_8_ptr_8d67, __unwrap_iter_array_i16_16_ptr_3a1b,
    __unwrap_iter_array_i32_4_ptr_2c51, __unwrap_iter_array_i8_32_ptr_694e, __unwrap_iter_array_u16_16_ptr_9104,
    __unwrap_iter_array_u8_16_ptr_27f5, __unwrap_iter_array_u8_32_ptr_89e3, __unwrap_iter_bb98, __unwrap_iter_be63,
    __unwrap_iter_caca, __unwrap_iter_cae6, __unwrap_iter_ceed, __unwrap_iter_d0eb, __unwrap_iter_d66c,
    __unwrap_iter_d943, __unwrap_iter_dd7e, __unwrap_iter_de05, __unwrap_iter_e4f7, __unwrap_iter_e63e,
    __unwrap_iter_e9b2, __unwrap_iter_eb1e, __unwrap_iter_f071, __unwrap_iter_f30e, __unwrap_iter_f648,
    __unwrap_iter_f9b0, __unwrap_iter_void_ptr_ptr_ae20,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_23c52,
    __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_9c06c,
    __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_5cbc1, __rewrap_range_0014,
    __rewrap_range_019c, __rewrap_range_01d2, __rewrap_range_02c0, __rewrap_range_03db, __rewrap_range_04b1,
    __rewrap_range_076b, __rewrap_range_07c7, __rewrap_range_0905, __rewrap_range_090e, __rewrap_range_14d7,
    __rewrap_range_184e, __rewrap_range_1d0a, __rewrap_range_1f9c, __rewrap_range_2266, __rewrap_range_241e,
    __rewrap_range_2604, __rewrap_range_2978, __rewrap_range_2b8b, __rewrap_range_2c68, __rewrap_range_2ca5,
    __rewrap_range_3203, __rewrap_range_34ea, __rewrap_range_35ec, __rewrap_range_38a7, __rewrap_range_3be3,
    __rewrap_range_3c24, __rewrap_range_3dfb, __rewrap_range_3e01, __rewrap_range_3e29, __rewrap_range_4446,
    __rewrap_range_45e7, __rewrap_range_4984, __rewrap_range_49f1, __rewrap_range_4b72, __rewrap_range_4bc6,
    __rewrap_range_523b, __rewrap_range_5316, __rewrap_range_5466, __rewrap_range_5572, __rewrap_range_56bc,
    __rewrap_range_57a8, __rewrap_range_5a29, __rewrap_range_602d, __rewrap_range_623a, __rewrap_range_64c2,
    __rewrap_range_670e, __rewrap_range_689f, __rewrap_range_6b7e, __rewrap_range_6d07, __rewrap_range_6d12,
    __rewrap_range_6d77, __rewrap_range_6dfd, __rewrap_range_701a, __rewrap_range_74cd, __rewrap_range_79b3,
    __rewrap_range_7a1d, __rewrap_range_7d54, __rewrap_range_7e4e, __rewrap_range_857c, __rewrap_range_8854,
    __rewrap_range_8867, __rewrap_range_8a66, __rewrap_range_8aad, __rewrap_range_8c0e, __rewrap_range_8d91,
    __rewrap_range_8dcc, __rewrap_range_8e8a, __rewrap_range_8ff4, __rewrap_range_91a1, __rewrap_range_95aa,
    __rewrap_range_95f0, __rewrap_range_97ad, __rewrap_range_9b1e, __rewrap_range_9b7b, __rewrap_range_9d9a,
    __rewrap_range_9fc3, __rewrap_range_ASTNode_ptr_a447, __rewrap_range_CopyableAny_ptr_7d4e,
    __rewrap_range_EdgeSpec_ptr_56f7, __rewrap_range_Edge_ptr_Edge_ptr_Edge_ptr, __rewrap_range_FieldType_ptr_5980,
    __rewrap_range_FuzzBinopOp_ptr_2af1, __rewrap_range_FuzzTest_ptr_ptr_53f5, __rewrap_range_GenericKind_ptr_0372,
    __rewrap_range_IndexValue_ptr_cb6d, __rewrap_range_IndexValue_ptr_e800, __rewrap_range_Input_ptr_ptr_dba9,
    __rewrap_range_Module_ptr_Module_ptr_Module_ptr, __rewrap_range_StmtSpec_ptr_952d, __rewrap_range_SubType_ptr_93ae,
    __rewrap_range_Thread_ptr_ptr_ee10, __rewrap_range_ValType_ptr_e935, __rewrap_range_Value_ptr_Value_ptr_Value_ptr,
    __rewrap_range_WasmOpcode_ptr_0925, __rewrap_range_WasmValue_ptr_d06a, __rewrap_range_a085, __rewrap_range_a1d1,
    __rewrap_range_a2cd, __rewrap_range_a38b, __rewrap_range_a563, __rewrap_range_a777, __rewrap_range_a81d,
    __rewrap_range_a8aa, __rewrap_range_a995, __rewrap_range_aa3d, __rewrap_range_ab47, __rewrap_range_af38,
    __rewrap_range_b575, __rewrap_range_b9c8, __rewrap_range_bd17, __rewrap_range_bdaa, __rewrap_range_c4bd,
    __rewrap_range_c544, __rewrap_range_c692, __rewrap_range_c747, __rewrap_range_c74a, __rewrap_range_c802,
    __rewrap_range_ca67, __rewrap_range_const_Chunk_ptr_de5f, __rewrap_range_const_Edge_ptr_3250,
    __rewrap_range_const_Flag_ptr_e5a9, __rewrap_range_const_OpKind_ptr_6e09, __rewrap_range_const_Value_ptr_3ea8,
    __rewrap_range_const_bool_ptr_c0e3, __rewrap_range_const_i16_ptr_c94b, __rewrap_range_const_i8_ptr_ea6a,
    __rewrap_range_d0d7, __rewrap_range_d132, __rewrap_range_d174, __rewrap_range_d47d, __rewrap_range_d48f,
    __rewrap_range_d935, __rewrap_range_dabd, __rewrap_range_df00, __rewrap_range_e1eb, __rewrap_range_e362,
    __rewrap_range_e5bc, __rewrap_range_ed2c, __rewrap_range_ee0d, __rewrap_range_f06d, __rewrap_range_f105,
    __rewrap_range_f227, __rewrap_range_f522, __rewrap_range_f5ce, __rewrap_range_fc16, __rewrap_range_fc31,
    __rewrap_range_fccd, __rewrap_range_i16_ptr_i16_ptr_i16_ptr, __rewrap_range_string_view_ptr_25c3,
    __rewrap_range_u16_ptr_u16_ptr_u16_ptr, __rewrap_range_void_ptr_ptr_a70b, __unwrap_range_0078, __unwrap_range_03aa,
    __unwrap_range_0433, __unwrap_range_056e, __unwrap_range_0a89, __unwrap_range_0aa5, __unwrap_range_0aac,
    __unwrap_range_0af6, __unwrap_range_0b89, __unwrap_range_0ddb, __unwrap_range_0e01, __unwrap_range_0e1f,
    __unwrap_range_1146, __unwrap_range_1786, __unwrap_range_17e2, __unwrap_range_1b0b, __unwrap_range_2072,
    __unwrap_range_222d, __unwrap_range_245b, __unwrap_range_2607, __unwrap_range_294a, __unwrap_range_294b,
    __unwrap_range_2a62, __unwrap_range_2cba, __unwrap_range_2ced, __unwrap_range_2fda, __unwrap_range_34ab,
    __unwrap_range_3521, __unwrap_range_3d7a, __unwrap_range_3e3d, __unwrap_range_3f64, __unwrap_range_4182,
    __unwrap_range_41f0, __unwrap_range_4288, __unwrap_range_42de, __unwrap_range_4457, __unwrap_range_473b,
    __unwrap_range_495b, __unwrap_range_4bd4, __unwrap_range_4dbd, __unwrap_range_4ec2, __unwrap_range_5023,
    __unwrap_range_5654, __unwrap_range_56ff, __unwrap_range_5768, __unwrap_range_57f6, __unwrap_range_586e,
    __unwrap_range_5bde, __unwrap_range_5c2e, __unwrap_range_5cfb, __unwrap_range_60c3, __unwrap_range_656d,
    __unwrap_range_6773, __unwrap_range_6b31, __unwrap_range_6f4f, __unwrap_range_7283, __unwrap_range_7591,
    __unwrap_range_75e3, __unwrap_range_767a, __unwrap_range_79e9, __unwrap_range_7a42, __unwrap_range_832a,
    __unwrap_range_839b, __unwrap_range_8454, __unwrap_range_876c, __unwrap_range_88dd, __unwrap_range_89db,
    __unwrap_range_8b04, __unwrap_range_8e4b, __unwrap_range_9082, __unwrap_range_90be, __unwrap_range_98ec,
    __unwrap_range_99e6, __unwrap_range_9a36, __unwrap_range_9b10, __unwrap_range_9e83,
    __unwrap_range_ASTNode_ptr_ASTNode_ptr, __unwrap_range_CopyableAny_ptr_CopyableAny_ptr,
    __unwrap_range_EdgeSpec_ptr_EdgeSpec_ptr, __unwrap_range_Edge_ptr_Edge_ptr,
    __unwrap_range_FieldType_ptr_FieldType_ptr, __unwrap_range_FuzzBinopOp_ptr_FuzzBinopOp_ptr,
    __unwrap_range_FuzzTest_ptr_ptr_6b61, __unwrap_range_GenericKind_ptr_GenericKind_ptr,
    __unwrap_range_Input_ptr_ptr_Input_ptr_ptr, __unwrap_range_Module_ptr_Module_ptr,
    __unwrap_range_StmtSpec_ptr_StmtSpec_ptr, __unwrap_range_SubType_ptr_SubType_ptr,
    __unwrap_range_Thread_ptr_ptr_Thread_ptr_ptr, __unwrap_range_ValType_ptr_ValType_ptr,
    __unwrap_range_Value_ptr_Value_ptr, __unwrap_range_WasmOpcode_ptr_WasmOpcode_ptr,
    __unwrap_range_WasmValue_ptr_WasmValue_ptr, __unwrap_range_a206, __unwrap_range_a429, __unwrap_range_a604,
    __unwrap_range_a6c6, __unwrap_range_adb6, __unwrap_range_aeb4, __unwrap_range_af2c, __unwrap_range_afb6,
    __unwrap_range_b0bf, __unwrap_range_b203, __unwrap_range_ba6b, __unwrap_range_ba74, __unwrap_range_be21,
    __unwrap_range_be3a, __unwrap_range_be84, __unwrap_range_c093, __unwrap_range_c549, __unwrap_range_c925,
    __unwrap_range_cfba, __unwrap_range_const_Chunk_ptr_const_Chunk_ptr, __unwrap_range_const_Edge_ptr_const_Edge_ptr,
    __unwrap_range_const_Flag_ptr_const_Flag_ptr, __unwrap_range_const_OpKind_ptr_7301,
    __unwrap_range_const_bool_ptr_const_bool_ptr, __unwrap_range_const_i16_ptr_const_i16_ptr,
    __unwrap_range_const_i8_ptr_const_i8_ptr, __unwrap_range_d018, __unwrap_range_d019, __unwrap_range_d16f,
    __unwrap_range_d301, __unwrap_range_d3b9, __unwrap_range_d3fb, __unwrap_range_d472, __unwrap_range_d5eb,
    __unwrap_range_ddd9, __unwrap_range_de55, __unwrap_range_df7a, __unwrap_range_e15c, __unwrap_range_e3d5,
    __unwrap_range_e627, __unwrap_range_e7a5, __unwrap_range_e8b5, __unwrap_range_eebd, __unwrap_range_ef47,
    __unwrap_range_f017, __unwrap_range_f51d, __unwrap_range_f595, __unwrap_range_fac5, __unwrap_range_fc50,
    __unwrap_range_fdc0, __unwrap_range_fe4a, __unwrap_range_i16_ptr_i16_ptr,
    __unwrap_range_string_view_ptr_string_view_ptr, __unwrap_range_u16_ptr_u16_ptr,
    __unwrap_range_void_ptr_ptr_void_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_i32, back_insert_iterator_vector_u16, back_insert_iterator_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_pair_usize_i32_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr, __wrap_iter_Handle_FixedArray_ptr,
    __wrap_iter_NonTrivial_i32_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_ValType_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_0412c,
    __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_282cb,
    __constexpr_memmove_1bf3, __constexpr_memmove_2311, __constexpr_memmove_2408, __constexpr_memmove_345c,
    __constexpr_memmove_38a4, __constexpr_memmove_39d0, __constexpr_memmove_3daf, __constexpr_memmove_4ba1,
    __constexpr_memmove_5586, __constexpr_memmove_634e, __constexpr_memmove_661e, __constexpr_memmove_6735,
    __constexpr_memmove_6a41, __constexpr_memmove_6c90, __constexpr_memmove_80b1, __constexpr_memmove_81f1,
    __constexpr_memmove_8ab1, __constexpr_memmove_8d17, __constexpr_memmove_AddOrSub128_const_AddOrSub128,
    __constexpr_memmove_AddressType_const_AddressType, __constexpr_memmove_AllocatedOperand_201e,
    __constexpr_memmove_ArchShuffle_const_ArchShuffle, __constexpr_memmove_BinaryOperation_cd71,
    __constexpr_memmove_BoundedLoop_const_BoundedLoop, __constexpr_memmove_Chunk_const_Chunk,
    __constexpr_memmove_CompileType_const_CompileType, __constexpr_memmove_ConstantOperand_8e7b,
    __constexpr_memmove_CustomSpaceIndex_df1d, __constexpr_memmove_DriverActionKind_d78f,
    __constexpr_memmove_DriverActionSpec_0c1e, __constexpr_memmove_EdgeKind_const_EdgeKind,
    __constexpr_memmove_EdgeSpec_EdgeSpec, __constexpr_memmove_Edge_Edge, __constexpr_memmove_Edge_const_Edge,
    __constexpr_memmove_ElementAccess_0a81, __constexpr_memmove_FieldType_FieldType,
    __constexpr_memmove_FieldType_const_FieldType, __constexpr_memmove_FlagAndName_const_FlagAndName,
    __constexpr_memmove_Flag_const_Flag, __constexpr_memmove_Float32Type_const_Float32Type,
    __constexpr_memmove_Float64Type_const_Float64Type, __constexpr_memmove_FunctionId_const_FunctionId,
    __constexpr_memmove_FuzzBinopOp_FuzzBinopOp, __constexpr_memmove_FuzzTest_ptr_FuzzTest_ptr,
    __constexpr_memmove_GenerationLimit_46ec, __constexpr_memmove_GenericKind_GenericKind,
    __constexpr_memmove_GenericKind_const_GenericKind, __constexpr_memmove_Handle_JSArray_910b,
    __constexpr_memmove_HeapEntry_ptr_3ed3, __constexpr_memmove_Input_ptr_Input_ptr,
    __constexpr_memmove_Local_String__c483, __constexpr_memmove_MachInst2_const_MachInst2,
    __constexpr_memmove_MemoryAccess_const_MemoryAccess, __constexpr_memmove_MemoryRange_MemoryRange,
    __constexpr_memmove_Node_ptr_const_Node_ptr, __constexpr_memmove_Nullability_const_Nullability,
    __constexpr_memmove_NumberFormatSpan_6dd6, __constexpr_memmove_ObjectRequest_4418,
    __constexpr_memmove_OldLimit_const_OldLimit, __constexpr_memmove_OpKind_const_OpKind,
    __constexpr_memmove_OverflowBinopOp_6b00, __constexpr_memmove_ParameterType_c1a5,
    __constexpr_memmove_PureOperator_const_PureOperator, __constexpr_memmove_ScopeType_const_ScopeType,
    __constexpr_memmove_SharedFlag_const_SharedFlag, __constexpr_memmove_SharedOperator_0ea4,
    __constexpr_memmove_SharedOperator_edb7, __constexpr_memmove_SnapshotData_ptr_338f,
    __constexpr_memmove_SnapshotData_ptr_46c0, __constexpr_memmove_SnapshotData_ptr_7eec,
    __constexpr_memmove_SnapshotScopeId_a3e3, __constexpr_memmove_State_ptr_ptr_State_ptr_ptr,
    __constexpr_memmove_StmtSpec_StmtSpec, __constexpr_memmove_SwizzleConstants_e7eb,
    __constexpr_memmove_Symbol_ptr_const_Symbol_ptr, __constexpr_memmove_Tagged_Object_c4d7,
    __constexpr_memmove_ThenSettleKind_b207, __constexpr_memmove_Thread_ptr_Thread_ptr,
    __constexpr_memmove_TrapHandlerStyle_4fea, __constexpr_memmove_ValType_ValType,
    __constexpr_memmove_ValType_const_ValType, __constexpr_memmove_Value_const_Value,
    __constexpr_memmove_WasmCodeRange_6401, __constexpr_memmove_WasmOpcode_WasmOpcode,
    __constexpr_memmove_WasmOpcode_const_WasmOpcode, __constexpr_memmove_WasmValue_WasmValue,
    __constexpr_memmove_WasmValue_const_WasmValue, __constexpr_memmove_Word32Type_const_Word32Type,
    __constexpr_memmove_Word64Type_const_Word64Type, __constexpr_memmove_WrapperKind_const_WrapperKind,
    __constexpr_memmove_WriteBarrierKind_771e, __constexpr_memmove_YoungLimit_const_YoungLimit,
    __constexpr_memmove_a549, __constexpr_memmove_a826, __constexpr_memmove_af27,
    __constexpr_memmove_array_f32_16_const_array_f32_16, __constexpr_memmove_array_f32_8_const_array_f32_8,
    __constexpr_memmove_array_f64_8_const_array_f64_8, __constexpr_memmove_array_i16_16_const_array_i16_16,
    __constexpr_memmove_array_i32_4_const_array_i32_4, __constexpr_memmove_array_i8_32_const_array_i8_32,
    __constexpr_memmove_array_u16_16_const_array_u16_16, __constexpr_memmove_array_u8_16_const_array_u8_16,
    __constexpr_memmove_array_u8_32_const_array_u8_32, __constexpr_memmove_array_usize_12_3cd3,
    __constexpr_memmove_array_usize_4_12d6, __constexpr_memmove_array_usize_8_5bde, __constexpr_memmove_b1be,
    __constexpr_memmove_b339, __constexpr_memmove_bdfc, __constexpr_memmove_ce58, __constexpr_memmove_ed52,
    __constexpr_memmove_i16_const_i16, __constexpr_memmove_i16_i16, __constexpr_memmove_i8_const_i8,
    __constexpr_memmove_string_view_string_view, __constexpr_memmove_u16_u16,
    __constexpr_memmove_void_ptr_const_void_ptr, __constexpr_memmove_void_ptr_void_ptr,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[inline]
pub unsafe fn __copy_trivial_impl_d00b(
    __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __result: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> __in_out_result_7992 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_GenerationLimit_46ec(__result, __first, n);
    __in_out_result_7992 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8f26(
    __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __result: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> __in_out_result_5427 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_39d0(__result, __first, n);
    __in_out_result_5427 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_OldLimit_OldLimit(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OldLimit_const_OldLimit(__result, __first, n);
    __in_out_result_const_OldLimit_ptr_OldLimit_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_YoungLimit_YoungLimit(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> __in_out_result_6cf7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_YoungLimit_const_YoungLimit(__result, __first, n);
    __in_out_result_6cf7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ce68(
    __first: *const CustomSpaceIndex,
    __last: *const CustomSpaceIndex,
    __result: *mut CustomSpaceIndex,
) -> __in_out_result_72a0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CustomSpaceIndex_df1d(__result, __first, n);
    __in_out_result_72a0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4d4c(
    __first: *const ElementOfImplCorpusType,
    __last: *const ElementOfImplCorpusType,
    __result: *mut ElementOfImplCorpusType,
) -> __in_out_result_e5b9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_5586(__result, __first, n);
    __in_out_result_e5b9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Edge_Edge(
    __first: *const RegexpDFA_Edge,
    __last: *const RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_const_Edge_ptr_Edge_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Edge_const_Edge(__result, __first, n);
    __in_out_result_const_Edge_ptr_Edge_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_i16_i16(
    __first: *const i16,
    __last: *const i16,
    __result: *mut i16,
) -> __in_out_result_const_i16_ptr_i16_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i16_const_i16(__result, __first, n);
    __in_out_result_const_i16_ptr_i16_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_i8_i8(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i8_const_i8(__result, __first, n);
    __in_out_result_const_i8_ptr_i8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_f64_8_array_f64_8(
    __first: *const array_f64_8,
    __last: *const array_f64_8,
    __result: *mut array_f64_8,
) -> __in_out_result_6d06 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_f64_8_const_array_f64_8(__result, __first, n);
    __in_out_result_6d06 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_f32_16_array_f32_16(
    __first: *const array_f32_16,
    __last: *const array_f32_16,
    __result: *mut array_f32_16,
) -> __in_out_result_4b71 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_f32_16_const_array_f32_16(__result, __first, n);
    __in_out_result_4b71 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_f32_8_array_f32_8(
    __first: *const array_f32_8,
    __last: *const array_f32_8,
    __result: *mut array_f32_8,
) -> __in_out_result_8d0b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_f32_8_const_array_f32_8(__result, __first, n);
    __in_out_result_8d0b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_i32_4_array_i32_4(
    __first: *const array_i32_4,
    __last: *const array_i32_4,
    __result: *mut array_i32_4,
) -> __in_out_result_1f3e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_i32_4_const_array_i32_4(__result, __first, n);
    __in_out_result_1f3e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_i16_16_array_i16_16(
    __first: *const array_i16_16,
    __last: *const array_i16_16,
    __result: *mut array_i16_16,
) -> __in_out_result_fcce {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_i16_16_const_array_i16_16(__result, __first, n);
    __in_out_result_fcce { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_i8_32_array_i8_32(
    __first: *const array_i8_32,
    __last: *const array_i8_32,
    __result: *mut array_i8_32,
) -> __in_out_result_0bf5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_i8_32_const_array_i8_32(__result, __first, n);
    __in_out_result_0bf5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_u8_16_array_u8_16(
    __first: *const array_u8_16,
    __last: *const array_u8_16,
    __result: *mut array_u8_16,
) -> __in_out_result_4582 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_u8_16_const_array_u8_16(__result, __first, n);
    __in_out_result_4582 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_u8_32_array_u8_32(
    __first: *const array_u8_32,
    __last: *const array_u8_32,
    __result: *mut array_u8_32,
) -> __in_out_result_f68b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_u8_32_const_array_u8_32(__result, __first, n);
    __in_out_result_f68b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_57c3(
    __first: *const array_usize_12,
    __last: *const array_usize_12,
    __result: *mut array_usize_12,
) -> __in_out_result_6c64 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_usize_12_3cd3(__result, __first, n);
    __in_out_result_6c64 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9abd(
    __first: *const array_usize_4,
    __last: *const array_usize_4,
    __result: *mut array_usize_4,
) -> __in_out_result_34a4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_usize_4_12d6(__result, __first, n);
    __in_out_result_34a4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d1e5(
    __first: *const array_usize_8,
    __last: *const array_usize_8,
    __result: *mut array_usize_8,
) -> __in_out_result_4072 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_usize_8_5bde(__result, __first, n);
    __in_out_result_4072 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_array_u16_16_array_u16_16(
    __first: *const array_u16_16,
    __last: *const array_u16_16,
    __result: *mut array_u16_16,
) -> __in_out_result_a4a7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_array_u16_16_const_array_u16_16(__result, __first, n);
    __in_out_result_a4a7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_71da(
    __first: *const variant_i8_ElementOfImplCorpusType,
    __last: *const variant_i8_ElementOfImplCorpusType,
    __result: *mut variant_i8_ElementOfImplCorpusType,
) -> __in_out_result_f846 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_1bf3(__result, __first, n);
    __in_out_result_f846 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_410a(
    __first: *const variant_ElementOfImplCorpusType_i32,
    __last: *const variant_ElementOfImplCorpusType_i32,
    __result: *mut variant_ElementOfImplCorpusType_i32,
) -> __in_out_result_893a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_af27(__result, __first, n);
    __in_out_result_893a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9235(
    __first: *const variant_ElementOfImplCorpusType_u32,
    __last: *const variant_ElementOfImplCorpusType_u32,
    __result: *mut variant_ElementOfImplCorpusType_u32,
) -> __in_out_result_35ff {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_81f1(__result, __first, n);
    __in_out_result_35ff { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2adb(
    __first: *const variant_Flag_Flag,
    __last: *const variant_Flag_Flag,
    __result: *mut variant_Flag_Flag,
) -> __in_out_result_a310 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_3daf(__result, __first, n);
    __in_out_result_a310 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_7ff9(
    __first: *const DefaultExportKind,
    __last: *const DefaultExportKind,
    __result: *mut DefaultExportKind,
) -> __in_out_result_8975 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2311(__result, __first, n);
    __in_out_result_8975 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6705(
    __first: *const DriverActionKind,
    __last: *const DriverActionKind,
    __result: *mut DriverActionKind,
) -> __in_out_result_e924 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_DriverActionKind_d78f(__result, __first, n);
    __in_out_result_e924 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_EdgeKind_EdgeKind(
    __first: *const EdgeKind,
    __last: *const EdgeKind,
    __result: *mut EdgeKind,
) -> __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_EdgeKind_const_EdgeKind(__result, __first, n);
    __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_OpKind_OpKind(
    __first: *const OpKind,
    __last: *const OpKind,
    __result: *mut OpKind,
) -> __in_out_result_const_OpKind_ptr_OpKind_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OpKind_const_OpKind(__result, __first, n);
    __in_out_result_const_OpKind_ptr_OpKind_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2737(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> __in_out_result_fe94 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6a41(__result, __first, n);
    __in_out_result_fe94 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ca34(
    __first: *const ThenSettleKind,
    __last: *const ThenSettleKind,
    __result: *mut ThenSettleKind,
) -> __in_out_result_fa56 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ThenSettleKind_b207(__result, __first, n);
    __in_out_result_fa56 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_WrapperKind_WrapperKind(
    __first: *const WrapperKind,
    __last: *const WrapperKind,
    __result: *mut WrapperKind,
) -> __in_out_result_465d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WrapperKind_const_WrapperKind(__result, __first, n);
    __in_out_result_465d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_0bd8(
    __first: *const Local_String_,
    __last: *const Local_String_,
    __result: *mut Local_String_,
) -> __in_out_result_ac6b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Local_String__c483(__result, __first, n);
    __in_out_result_ac6b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Chunk_Chunk(
    __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __result: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> __in_out_result_const_Chunk_ptr_Chunk_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Chunk_const_Chunk(__result, __first, n);
    __in_out_result_const_Chunk_ptr_Chunk_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_SharedFlag_SharedFlag(
    __first: *const SharedFlag,
    __last: *const SharedFlag,
    __result: *mut SharedFlag,
) -> __in_out_result_328c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SharedFlag_const_SharedFlag(__result, __first, n);
    __in_out_result_328c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ScopeType_ScopeType(
    __first: *const ScopeIterator_ScopeType,
    __last: *const ScopeIterator_ScopeType,
    __result: *mut ScopeIterator_ScopeType,
) -> __in_out_result_a15e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ScopeType_const_ScopeType(__result, __first, n);
    __in_out_result_a15e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9730(
    __first: *const InnerPointerResolutionTest_ObjectRequest,
    __last: *const InnerPointerResolutionTest_ObjectRequest,
    __result: *mut InnerPointerResolutionTest_ObjectRequest,
) -> __in_out_result_4500 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ObjectRequest_4418(__result, __first, n);
    __in_out_result_4500 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2de7(
    __first: *const SnapshotScopeId,
    __last: *const SnapshotScopeId,
    __result: *mut SnapshotScopeId,
) -> __in_out_result_e94b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotScopeId_a3e3(__result, __first, n);
    __in_out_result_e94b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_FlagAndName_FlagAndName(
    __first: *const FlagAndName,
    __last: *const FlagAndName,
    __result: *mut FlagAndName,
) -> __in_out_result_f073 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FlagAndName_const_FlagAndName(__result, __first, n);
    __in_out_result_f073 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_0bc0(
    __first: *const Handle_JSArray,
    __last: *const Handle_JSArray,
    __result: *mut Handle_JSArray,
) -> __in_out_result_6c39 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Handle_JSArray_910b(__result, __first, n);
    __in_out_result_6c39 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2a96(
    __first: *const MicrotaskQueueTestConfig,
    __last: *const MicrotaskQueueTestConfig,
    __result: *mut MicrotaskQueueTestConfig,
) -> __in_out_result_c8ac {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a826(__result, __first, n);
    __in_out_result_c8ac { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_48a5(
    __first: *const NumberFormatSpan,
    __last: *const NumberFormatSpan,
    __result: *mut NumberFormatSpan,
) -> __in_out_result_401d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_NumberFormatSpan_6dd6(__result, __first, n);
    __in_out_result_401d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_FunctionId_FunctionId(
    __first: *const Runtime_FunctionId,
    __last: *const Runtime_FunctionId,
    __result: *mut Runtime_FunctionId,
) -> __in_out_result_e997 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FunctionId_const_FunctionId(__result, __first, n);
    __in_out_result_e997 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6c3d(
    __first: *const Tagged_Object,
    __last: *const Tagged_Object,
    __result: *mut Tagged_Object,
) -> __in_out_result_5a49 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Tagged_Object_c4d7(__result, __first, n);
    __in_out_result_5a49 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_b9d4(
    __first: *const ParameterType,
    __last: *const ParameterType,
    __result: *mut ParameterType,
) -> __in_out_result_99c4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ParameterType_c1a5(__result, __first, n);
    __in_out_result_99c4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_bd50(
    __first: *const AllocatedOperand,
    __last: *const AllocatedOperand,
    __result: *mut AllocatedOperand,
) -> __in_out_result_ff7a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_AllocatedOperand_201e(__result, __first, n);
    __in_out_result_ff7a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d9ea(
    __first: *const ConstantOperand,
    __last: *const ConstantOperand,
    __result: *mut ConstantOperand,
) -> __in_out_result_0b8e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ConstantOperand_8e7b(__result, __first, n);
    __in_out_result_0b8e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a5b6(
    __first: *const ElementAccess,
    __last: *const ElementAccess,
    __result: *mut ElementAccess,
) -> __in_out_result_4ac1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ElementAccess_0a81(__result, __first, n);
    __in_out_result_4ac1 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_c0d3(
    __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __result: *mut InstructionOperand,
) -> __in_out_result_edad {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_345c(__result, __first, n);
    __in_out_result_edad { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_1dd0(
    __first: *const WriteBarrierKind,
    __last: *const WriteBarrierKind,
    __result: *mut WriteBarrierKind,
) -> __in_out_result_5315 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WriteBarrierKind_771e(__result, __first, n);
    __in_out_result_5315 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9906(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
    __result: *mut SharedOperator,
) -> __in_out_result_bda8 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SharedOperator_edb7(__result, __first, n);
    __in_out_result_bda8 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_069a(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __result: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> __in_out_result_b9c2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SharedOperator_0ea4(__result, __first, n);
    __in_out_result_b9c2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_PureOperator_PureOperator(
    __first: *const PureOperator,
    __last: *const PureOperator,
    __result: *mut PureOperator,
) -> __in_out_result_f072 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_PureOperator_const_PureOperator(__result, __first, n);
    __in_out_result_f072 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ac21(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
    __result: *mut BinaryOperation,
) -> __in_out_result_a520 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BinaryOperation_cd71(__result, __first, n);
    __in_out_result_a520 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ab20(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
    __result: *mut LoadWithToInt64Extension,
) -> __in_out_result_e6df {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_b1be(__result, __first, n);
    __in_out_result_e6df { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_MachInst2_MachInst2(
    __first: *const MachInst2,
    __last: *const MachInst2,
    __result: *mut MachInst2,
) -> __in_out_result_eae7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MachInst2_const_MachInst2(__result, __first, n);
    __in_out_result_eae7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_MemoryAccess_MemoryAccess(
    __first: *const MemoryAccess,
    __last: *const MemoryAccess,
    __result: *mut MemoryAccess,
) -> __in_out_result_dd3a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MemoryAccess_const_MemoryAccess(__result, __first, n);
    __in_out_result_dd3a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_AddOrSub128_AddOrSub128(
    __first: *const AddOrSub128,
    __last: *const AddOrSub128,
    __result: *mut AddOrSub128,
) -> __in_out_result_49e1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_AddOrSub128_const_AddOrSub128(__result, __first, n);
    __in_out_result_49e1 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ArchShuffle_ArchShuffle(
    __first: *const ArchShuffle,
    __last: *const ArchShuffle,
    __result: *mut ArchShuffle,
) -> __in_out_result_036f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ArchShuffle_const_ArchShuffle(__result, __first, n);
    __in_out_result_036f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_BoundedLoop_BoundedLoop(
    __first: *const BoundedLoop,
    __last: *const BoundedLoop,
    __result: *mut BoundedLoop,
) -> __in_out_result_b4cf {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BoundedLoop_const_BoundedLoop(__result, __first, n);
    __in_out_result_b4cf { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_55b5(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
    __result: *mut BoundedPartialLoop,
) -> __in_out_result_ed58 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6c90(__result, __first, n);
    __in_out_result_ed58 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Float32Type_Float32Type(
    __first: *const Float32Type,
    __last: *const Float32Type,
    __result: *mut Float32Type,
) -> __in_out_result_29a2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Float32Type_const_Float32Type(__result, __first, n);
    __in_out_result_29a2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Float64Type_Float64Type(
    __first: *const Float64Type,
    __last: *const Float64Type,
    __result: *mut Float64Type,
) -> __in_out_result_ab2f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Float64Type_const_Float64Type(__result, __first, n);
    __in_out_result_ab2f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_548c(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
    __result: *mut OverflowBinopOp,
) -> __in_out_result_9556 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OverflowBinopOp_6b00(__result, __first, n);
    __in_out_result_9556 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9338(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
    __result: *mut ShuffleWithZeroInput,
) -> __in_out_result_df13 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ed52(__result, __first, n);
    __in_out_result_df13 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3971(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
    __result: *mut SwizzleConstants,
) -> __in_out_result_e4de {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SwizzleConstants_e7eb(__result, __first, n);
    __in_out_result_e4de { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Word32Type_Word32Type(
    __first: *const Word32Type,
    __last: *const Word32Type,
    __result: *mut Word32Type,
) -> __in_out_result_ad2c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Word32Type_const_Word32Type(__result, __first, n);
    __in_out_result_ad2c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Word64Type_Word64Type(
    __first: *const Word64Type,
    __last: *const Word64Type,
    __result: *mut Word64Type,
) -> __in_out_result_296c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Word64Type_const_Word64Type(__result, __first, n);
    __in_out_result_296c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Flag_Flag(
    __first: *const Flag,
    __last: *const Flag,
    __result: *mut Flag,
) -> __in_out_result_const_Flag_ptr_Flag_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Flag_const_Flag(__result, __first, n);
    __in_out_result_const_Flag_ptr_Flag_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_AddressType_AddressType(
    __first: *const AddressType,
    __last: *const AddressType,
    __result: *mut AddressType,
) -> __in_out_result_62fd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_AddressType_const_AddressType(__result, __first, n);
    __in_out_result_62fd { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_CompileType_CompileType(
    __first: *const CompileType,
    __last: *const CompileType,
    __result: *mut CompileType,
) -> __in_out_result_ce04 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CompileType_const_CompileType(__result, __first, n);
    __in_out_result_ce04 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Value_Value(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> __in_out_result_const_Value_ptr_Value_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Value_const_Value(__result, __first, n);
    __in_out_result_const_Value_ptr_Value_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4112(
    __first: *const FuzzExtMulPairwiseTree,
    __last: *const FuzzExtMulPairwiseTree,
    __result: *mut FuzzExtMulPairwiseTree,
) -> __in_out_result_ac40 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ce58(__result, __first, n);
    __in_out_result_ac40 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_GenericKind_GenericKind(
    __first: *const GenericKind,
    __last: *const GenericKind,
    __result: *mut GenericKind,
) -> __in_out_result_6c1c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_GenericKind_const_GenericKind(__result, __first, n);
    __in_out_result_6c1c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Nullability_Nullability(
    __first: *const Nullability,
    __last: *const Nullability,
    __result: *mut Nullability,
) -> __in_out_result_b4c0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Nullability_const_Nullability(__result, __first, n);
    __in_out_result_b4c0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_181a(
    __first: *const TrapHandlerStyle,
    __last: *const TrapHandlerStyle,
    __result: *mut TrapHandlerStyle,
) -> __in_out_result_f77f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_TrapHandlerStyle_4fea(__result, __first, n);
    __in_out_result_f77f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4757(
    __first: *const WasmCodeRange,
    __last: *const WasmCodeRange,
    __result: *mut WasmCodeRange,
) -> __in_out_result_1be3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmCodeRange_6401(__result, __first, n);
    __in_out_result_1be3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_WasmOpcode_WasmOpcode(
    __first: *const WasmOpcode,
    __last: *const WasmOpcode,
    __result: *mut WasmOpcode,
) -> __in_out_result_d1f6 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmOpcode_const_WasmOpcode(__result, __first, n);
    __in_out_result_d1f6 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_WasmValue_WasmValue(
    __first: *const WasmValue,
    __last: *const WasmValue,
    __result: *mut WasmValue,
) -> __in_out_result_f40b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmValue_const_WasmValue(__result, __first, n);
    __in_out_result_f40b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_FieldType_FieldType(
    __first: *const FieldType,
    __last: *const FieldType,
    __result: *mut FieldType,
) -> __in_out_result_02b7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FieldType_const_FieldType(__result, __first, n);
    __in_out_result_02b7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ValType_ValType(
    __first: *const ValType,
    __last: *const ValType,
    __result: *mut ValType,
) -> __in_out_result_const_ValType_ptr_ValType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ValType_const_ValType(__result, __first, n);
    __in_out_result_const_ValType_ptr_ValType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_FuzzTest_ptr_FuzzTest_ptr(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __result: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FuzzTest_ptr_FuzzTest_ptr(__result, __first, n);
    __in_out_result_FuzzTest_ptr_ptr_ee9f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Input_ptr_Input_ptr(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Input_ptr_Input_ptr(__result, __first, n);
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Edge_Edge(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Edge_Edge(__result, __first, n);
    __in_out_result_Edge_ptr_Edge_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_State_ptr_ptr_State_ptr_ptr(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __result: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_State_ptr_ptr_State_ptr_ptr(__result, __first, n);
    __in_out_result_4298 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Thread_ptr_Thread_ptr(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __result: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Thread_ptr_Thread_ptr(__result, __first, n);
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_f4392(
    __first: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __result: *mut SparseArray_i32_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_282cb(
        __result, __first, n,
    );
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_4d2d3(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __last: *mut SparseArray_Thread_ptr_IndexValue,
    __result: *mut SparseArray_Thread_ptr_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr___element_count_2_0412c(
        __result, __first, n,
    );
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_adc4(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __result: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a549(__result, __first, n);
    __in_out_result_ecd0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3fbd(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __result: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_661e(__result, __first, n);
    __in_out_result_da32 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a072(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __result: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_634e(__result, __first, n);
    __in_out_result_bf7f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_50dc(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __result: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6735(__result, __first, n);
    __in_out_result_63dd { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_12ca(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __result: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_bdfc(__result, __first, n);
    __in_out_result_a857 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_u16_u16(
    __first: *mut u16,
    __last: *mut u16,
    __result: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_u16_u16(__result, __first, n);
    __in_out_result_u16_ptr_u16_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_DriverActionSpec_b61d(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_DriverActionSpec_0c1e(__result, __first, n);
    __in_out_result_f209 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_EdgeSpec_EdgeSpec(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_EdgeSpec_EdgeSpec(__result, __first, n);
    __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_StmtSpec_StmtSpec(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_StmtSpec_StmtSpec(__result, __first, n);
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_295f(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_8ab1(__result, __first, n);
    __in_out_result_9544 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_MemoryRange_MemoryRange(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: *mut MemoryRange,
) -> __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MemoryRange_MemoryRange(__result, __first, n);
    __in_out_result_MemoryRange_ptr_MemoryRange_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_842d(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_80b1(__result, __first, n);
    __in_out_result_a2c0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_063f(
    __first: *const *mut HeapEntry,
    __last: *const *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> __in_out_result_49a1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_HeapEntry_ptr_3ed3(__result, __first, n);
    __in_out_result_49a1 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8f4c(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __result: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_38a4(__result, __first, n);
    __in_out_result_6c2f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e54f(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __result: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_b339(__result, __first, n);
    __in_out_result_1728 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_0f4e(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_7eec(__result, __first, n);
    __in_out_result_62bd { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_221f(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_46c0(__result, __first, n);
    __in_out_result_60e2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_b860(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_338f(__result, __first, n);
    __in_out_result_d6c7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f580(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2408(__result, __first, n);
    __in_out_result_a59f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d11b(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_8d17(__result, __first, n);
    __in_out_result_f862 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5175(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_4ba1(__result, __first, n);
    __in_out_result_d3f4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Node_ptr_Node_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_const_Node_ptr(__result, __first, n);
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> __in_out_result_7536 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Symbol_ptr_const_Symbol_ptr(__result, __first, n);
    __in_out_result_7536 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_FuzzBinopOp_FuzzBinopOp(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FuzzBinopOp_FuzzBinopOp(__result, __first, n);
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_GenericKind_GenericKind(
    __first: *mut GenericKind,
    __last: *mut GenericKind,
    __result: *mut GenericKind,
) -> __in_out_result_GenericKind_ptr_GenericKind_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_GenericKind_GenericKind(__result, __first, n);
    __in_out_result_GenericKind_ptr_GenericKind_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_WasmOpcode_WasmOpcode(
    __first: *mut WasmOpcode,
    __last: *mut WasmOpcode,
    __result: *mut WasmOpcode,
) -> __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmOpcode_WasmOpcode(__result, __first, n);
    __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_WasmValue_WasmValue(
    __first: *mut WasmValue,
    __last: *mut WasmValue,
    __result: *mut WasmValue,
) -> __in_out_result_WasmValue_ptr_WasmValue_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmValue_WasmValue(__result, __first, n);
    __in_out_result_WasmValue_ptr_WasmValue_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_FieldType_FieldType(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_FieldType_FieldType(__result, __first, n);
    __in_out_result_FieldType_ptr_FieldType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ValType_ValType(
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ValType_ValType(__result, __first, n);
    __in_out_result_ValType_ptr_ValType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_void_ptr_void_ptr(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> __in_out_result_void_ptr_ptr_void_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_void_ptr_void_ptr(__result, __first, n);
    __in_out_result_void_ptr_ptr_void_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_void_ptr_void_ptr(
    __first: *const *mut rt::c_void,
    __last: *const *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_void_ptr_const_void_ptr(__result, __first, n);
    __in_out_result_const_void_ptr_ptr_void_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_FuzzTest_ptr_FuzzTest_ptr(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    mut __result: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_FuzzTest_ptr_FuzzTest_ptr(__result, __first, n);
    __in_out_result_FuzzTest_ptr_ptr_ee9f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Input_ptr_Input_ptr(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    mut __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Input_ptr_Input_ptr(__result, __first, n);
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Edge_Edge(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    mut __result: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Edge_Edge(__result, __first, n);
    __in_out_result_Edge_ptr_Edge_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_State_ptr_ptr_State_ptr_ptr(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    mut __result: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_State_ptr_ptr_State_ptr_ptr(__result, __first, n);
    __in_out_result_4298 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Thread_ptr_Thread_ptr(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    mut __result: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Thread_ptr_Thread_ptr(__result, __first, n);
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_a950(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    mut __result: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_a549(__result, __first, n);
    __in_out_result_ecd0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_7c77(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    mut __result: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_661e(__result, __first, n);
    __in_out_result_da32 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_02d2(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    mut __result: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_634e(__result, __first, n);
    __in_out_result_bf7f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_8aa8(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    mut __result: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_6735(__result, __first, n);
    __in_out_result_63dd { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_d7b1(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    mut __result: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_bdfc(__result, __first, n);
    __in_out_result_a857 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_i16_i16(
    __first: *mut i16,
    __last: *mut i16,
    mut __result: *mut i16,
) -> __in_out_result_i16_ptr_i16_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_i16_i16(__result, __first, n);
    __in_out_result_i16_ptr_i16_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_string_view_string_view(
    __first: *mut string_view,
    __last: *mut string_view,
    mut __result: *mut string_view,
) -> __in_out_result_string_view_ptr_string_view_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_string_view_string_view(__result, __first, n);
    __in_out_result_string_view_ptr_string_view_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_u16_u16(
    __first: *mut u16,
    __last: *mut u16,
    mut __result: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_u16_u16(__result, __first, n);
    __in_out_result_u16_ptr_u16_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_DriverActionSpec_9778(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    mut __result: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_DriverActionSpec_0c1e(__result, __first, n);
    __in_out_result_f209 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_EdgeSpec_EdgeSpec(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    mut __result: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_EdgeSpec_EdgeSpec(__result, __first, n);
    __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_StmtSpec_StmtSpec(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    mut __result: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_StmtSpec_StmtSpec(__result, __first, n);
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_1a3d(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    mut __result: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_8ab1(__result, __first, n);
    __in_out_result_9544 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_07db(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    mut __result: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_80b1(__result, __first, n);
    __in_out_result_a2c0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_ada5(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    mut __result: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_38a4(__result, __first, n);
    __in_out_result_6c2f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f812(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    mut __result: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_b339(__result, __first, n);
    __in_out_result_1728 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_1033(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    mut __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_7eec(__result, __first, n);
    __in_out_result_62bd { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_ee91(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    mut __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_46c0(__result, __first, n);
    __in_out_result_60e2 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_368b(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    mut __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_338f(__result, __first, n);
    __in_out_result_d6c7 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_6881(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    mut __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_2408(__result, __first, n);
    __in_out_result_a59f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_cebe(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    mut __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_8d17(__result, __first, n);
    __in_out_result_f862 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_6a38(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_4ba1(__result, __first, n);
    __in_out_result_d3f4 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_FuzzBinopOp_FuzzBinopOp(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    mut __result: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_FuzzBinopOp_FuzzBinopOp(__result, __first, n);
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_FieldType_FieldType(
    __first: *mut FieldType,
    __last: *mut FieldType,
    mut __result: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_FieldType_FieldType(__result, __first, n);
    __in_out_result_FieldType_ptr_FieldType_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_ValType_ValType(
    __first: *mut ValType,
    __last: *mut ValType,
    mut __result: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_ValType_ValType(__result, __first, n);
    __in_out_result_ValType_ptr_ValType_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f2ee(
    __first: *mut i32,
    __last: *mut i32,
    __out_first: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let range = __unwrap_range_i32_ptr_i32_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_i32_ptr = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy).call_i32_i32_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_75bc(__out_first),
    );
    __in_out_result_i32_ptr_i32_ptr {
        __in_: __rewrap_range_i32_ptr_i32_ptr_i32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7912(
    __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __out_first: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> __in_out_result_7992 {
    let range = __unwrap_range_0aac(__first, __last);
    let result: __in_out_result_7992 =
        rt::zeroed!(__copy_impl).call_2ac8(range.first, range.second, __unwrap_iter_95a2(__out_first));
    __in_out_result_7992 {
        __in_: __rewrap_range_241e(__first, result.__in_),
        __out_: __rewrap_iter_392b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_796b(
    __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __out_first: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> __in_out_result_5427 {
    let range = __unwrap_range_79e9(__first, __last);
    let result: __in_out_result_5427 =
        rt::zeroed!(__copy_impl).call_4dd5(range.first, range.second, __unwrap_iter_e63e(__out_first));
    __in_out_result_5427 {
        __in_: __rewrap_range_95aa(__first, result.__in_),
        __out_: __rewrap_iter_39d7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_285f(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __out_first: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
    let range = __unwrap_range_ba74(__first, __last);
    let result: __in_out_result_const_OldLimit_ptr_OldLimit_ptr = rt::zeroed!(__copy_impl)
        .call_const_OldLimit_OldLimit_0(range.first, range.second, __unwrap_iter_OldLimit_ptr_40e1(__out_first));
    __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
        __in_: __rewrap_range_602d(__first, result.__in_),
        __out_: __rewrap_iter_OldLimit_ptr_dee3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_467e(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __out_first: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> __in_out_result_6cf7 {
    let range = __unwrap_range_56ff(__first, __last);
    let result: __in_out_result_6cf7 = rt::zeroed!(__copy_impl).call_const_YoungLimit_YoungLimit_0(
        range.first,
        range.second,
        __unwrap_iter_YoungLimit_ptr_ff69(__out_first),
    );
    __in_out_result_6cf7 {
        __in_: __rewrap_range_5572(__first, result.__in_),
        __out_: __rewrap_iter_YoungLimit_ptr_fc89(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a3c9(
    __first: *const bool,
    __last: *const bool,
    __out_first: __bit_iterator_vector_bool_0,
) -> __in_out_result_const_bool_ptr_8c42 {
    let range = __unwrap_range_const_bool_ptr_const_bool_ptr(__first, __last);
    let result: __in_out_result_const_bool_ptr_8c42 =
        rt::zeroed!(__copy_impl).call_const_bool_ptr_88e2(range.first, range.second, __unwrap_iter_0918(__out_first));
    __in_out_result_const_bool_ptr_8c42 {
        __in_: __rewrap_range_const_bool_ptr_c0e3(__first, result.__in_),
        __out_: __rewrap_iter_c126(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e5d8(
    __first: *const i8,
    __last: *const i8,
    __out_first: back_insert_iterator_string,
) -> __in_out_result_const_i8_ptr_88eb {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first, __last);
    let result: __in_out_result_const_i8_ptr_88eb =
        rt::zeroed!(__copy_impl).call_const_i8_ptr_a69a(range.first, range.second, __unwrap_iter_624e(__out_first));
    __in_out_result_const_i8_ptr_88eb {
        __in_: __rewrap_range_const_i8_ptr_3250(__first, result.__in_),
        __out_: __rewrap_iter_668b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e6ca(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut u16,
) -> __in_out_result_const_i8_ptr_u16_ptr {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first, __last);
    let result: __in_out_result_const_i8_ptr_u16_ptr = rt::zeroed!(__copy_impl).call_const_i8_ptr_f230(
        range.first,
        range.second,
        __unwrap_iter_u16_ptr_e878(__out_first),
    );
    __in_out_result_const_i8_ptr_u16_ptr {
        __in_: __rewrap_range_const_i8_ptr_3250(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_306e(
    __first: *const CustomSpaceIndex,
    __last: *const CustomSpaceIndex,
    __out_first: *mut CustomSpaceIndex,
) -> __in_out_result_72a0 {
    let range = __unwrap_range_d018(__first, __last);
    let result: __in_out_result_72a0 =
        rt::zeroed!(__copy_impl).call_b8e9(range.first, range.second, __unwrap_iter_007b(__out_first));
    __in_out_result_72a0 {
        __in_: __rewrap_range_02c0(__first, result.__in_),
        __out_: __rewrap_iter_4cb5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1831(
    __first: *const ElementOfImplCorpusType,
    __last: *const ElementOfImplCorpusType,
    __out_first: *mut ElementOfImplCorpusType,
) -> __in_out_result_e5b9 {
    let range = __unwrap_range_7a42(__first, __last);
    let result: __in_out_result_e5b9 =
        rt::zeroed!(__copy_impl).call_1a6b(range.first, range.second, __unwrap_iter_1833(__out_first));
    __in_out_result_e5b9 {
        __in_: __rewrap_range_a995(__first, result.__in_),
        __out_: __rewrap_iter_c33d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3431(
    __first: *const RegexpDFA_Edge,
    __last: *const RegexpDFA_Edge,
    __out_first: *mut RegexpDFA_Edge,
) -> __in_out_result_const_Edge_ptr_Edge_ptr {
    let range = __unwrap_range_const_Edge_ptr_const_Edge_ptr(__first, __last);
    let result: __in_out_result_const_Edge_ptr_Edge_ptr = rt::zeroed!(__copy_impl).call_const_Edge_Edge_0(
        range.first,
        range.second,
        __unwrap_iter_Edge_ptr_98a1(__out_first),
    );
    __in_out_result_const_Edge_ptr_Edge_ptr {
        __in_: __rewrap_range_const_Edge_ptr_3250(__first, result.__in_),
        __out_: __rewrap_iter_Edge_ptr_0e66(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_25dd(
    __first: *const ASTNode,
    __last: *const ASTNode,
    __out_first: *mut ASTNode,
) -> __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
    let range = __unwrap_range_a6c6(__first, __last);
    let result: __in_out_result_const_ASTNode_ptr_ASTNode_ptr =
        rt::zeroed!(__copy_impl).call_61cb(range.first, range.second, __unwrap_iter_ASTNode_ptr_cce2(__out_first));
    __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
        __in_: __rewrap_range_4984(__first, result.__in_),
        __out_: __rewrap_iter_ASTNode_ptr_f805(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2f83(
    __first: *const i32,
    __last: *const i32,
    __out_first: back_insert_iterator_vector_i32,
) -> __in_out_result_const_i32_ptr_679a {
    let range = __unwrap_range_const_i32_ptr_const_i32_ptr(__first, __last);
    let result: __in_out_result_const_i32_ptr_679a =
        rt::zeroed!(__copy_impl).call_const_i32_ptr_921b(range.first, range.second, __unwrap_iter_f648(__out_first));
    __in_out_result_const_i32_ptr_679a {
        __in_: __rewrap_range_const_i32_ptr_9f48(__first, result.__in_),
        __out_: __rewrap_iter_c413(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2beb(
    __first: *const i16,
    __last: *const i16,
    __out_first: *mut i16,
) -> __in_out_result_const_i16_ptr_i16_ptr {
    let range = __unwrap_range_const_i16_ptr_const_i16_ptr(__first, __last);
    let result: __in_out_result_const_i16_ptr_i16_ptr = rt::zeroed!(__copy_impl).call_const_i16_i16_0(
        range.first,
        range.second,
        __unwrap_iter_i16_ptr_66f4(__out_first),
    );
    __in_out_result_const_i16_ptr_i16_ptr {
        __in_: __rewrap_range_const_i16_ptr_c94b(__first, result.__in_),
        __out_: __rewrap_iter_i16_ptr_i16_ptr_016d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cd7d(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let range = __unwrap_range_const_i8_ptr_const_i8_ptr(__first, __last);
    let result: __in_out_result_const_i8_ptr_i8_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_173e6(
            range.first,
            range.second,
            __unwrap_iter_i8_ptr_a6e6(__out_first),
        );
    __in_out_result_const_i8_ptr_i8_ptr {
        __in_: __rewrap_range_const_i8_ptr_ea6a(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_c1d5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_969e(
    __first: *const array_f64_8,
    __last: *const array_f64_8,
    __out_first: *mut array_f64_8,
) -> __in_out_result_6d06 {
    let range = __unwrap_range_fc50(__first, __last);
    let result: __in_out_result_6d06 = rt::zeroed!(__copy_impl).call_const_array_f64_8_array_f64_8_0(
        range.first,
        range.second,
        __unwrap_iter_array_f64_8_ptr_8d67(__out_first),
    );
    __in_out_result_6d06 {
        __in_: __rewrap_range_a085(__first, result.__in_),
        __out_: __rewrap_iter_array_f64_8_ptr_2c3e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ebf0(
    __first: *const array_f32_16,
    __last: *const array_f32_16,
    __out_first: *mut array_f32_16,
) -> __in_out_result_4b71 {
    let range = __unwrap_range_0aa5(__first, __last);
    let result: __in_out_result_4b71 =
        rt::zeroed!(__copy_impl).call_c6bc(range.first, range.second, __unwrap_iter_array_f32_16_ptr_5009(__out_first));
    __in_out_result_4b71 {
        __in_: __rewrap_range_a563(__first, result.__in_),
        __out_: __rewrap_iter_array_f32_16_ptr_a19e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4397(
    __first: *const array_f32_8,
    __last: *const array_f32_8,
    __out_first: *mut array_f32_8,
) -> __in_out_result_8d0b {
    let range = __unwrap_range_be21(__first, __last);
    let result: __in_out_result_8d0b = rt::zeroed!(__copy_impl).call_const_array_f32_8_array_f32_8_0(
        range.first,
        range.second,
        __unwrap_iter_array_f32_8_ptr_11ce(__out_first),
    );
    __in_out_result_8d0b {
        __in_: __rewrap_range_f522(__first, result.__in_),
        __out_: __rewrap_iter_array_f32_8_ptr_4117(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_db34(
    __first: *const array_i32_4,
    __last: *const array_i32_4,
    __out_first: *mut array_i32_4,
) -> __in_out_result_1f3e {
    let range = __unwrap_range_90be(__first, __last);
    let result: __in_out_result_1f3e = rt::zeroed!(__copy_impl).call_const_array_i32_4_array_i32_4_0(
        range.first,
        range.second,
        __unwrap_iter_array_i32_4_ptr_2c51(__out_first),
    );
    __in_out_result_1f3e {
        __in_: __rewrap_range_07c7(__first, result.__in_),
        __out_: __rewrap_iter_array_i32_4_ptr_0c6b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_354e(
    __first: *const array_i16_16,
    __last: *const array_i16_16,
    __out_first: *mut array_i16_16,
) -> __in_out_result_fcce {
    let range = __unwrap_range_1786(__first, __last);
    let result: __in_out_result_fcce =
        rt::zeroed!(__copy_impl).call_8aa8(range.first, range.second, __unwrap_iter_array_i16_16_ptr_3a1b(__out_first));
    __in_out_result_fcce {
        __in_: __rewrap_range_bd17(__first, result.__in_),
        __out_: __rewrap_iter_array_i16_16_ptr_c31f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7f01(
    __first: *const array_i8_32,
    __last: *const array_i8_32,
    __out_first: *mut array_i8_32,
) -> __in_out_result_0bf5 {
    let range = __unwrap_range_57f6(__first, __last);
    let result: __in_out_result_0bf5 = rt::zeroed!(__copy_impl).call_const_array_i8_32_array_i8_32_0(
        range.first,
        range.second,
        __unwrap_iter_array_i8_32_ptr_694e(__out_first),
    );
    __in_out_result_0bf5 {
        __in_: __rewrap_range_3be3(__first, result.__in_),
        __out_: __rewrap_iter_array_i8_32_ptr_1d7a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cea1(
    __first: *const array_u8_16,
    __last: *const array_u8_16,
    __out_first: *mut array_u8_16,
) -> __in_out_result_4582 {
    let range = __unwrap_range_495b(__first, __last);
    let result: __in_out_result_4582 = rt::zeroed!(__copy_impl).call_const_array_u8_16_array_u8_16_0(
        range.first,
        range.second,
        __unwrap_iter_array_u8_16_ptr_27f5(__out_first),
    );
    __in_out_result_4582 {
        __in_: __rewrap_range_1f9c(__first, result.__in_),
        __out_: __rewrap_iter_array_u8_16_ptr_0b82(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bef6(
    __first: *const array_u8_32,
    __last: *const array_u8_32,
    __out_first: *mut array_u8_32,
) -> __in_out_result_f68b {
    let range = __unwrap_range_2607(__first, __last);
    let result: __in_out_result_f68b = rt::zeroed!(__copy_impl).call_const_array_u8_32_array_u8_32_0(
        range.first,
        range.second,
        __unwrap_iter_array_u8_32_ptr_89e3(__out_first),
    );
    __in_out_result_f68b {
        __in_: __rewrap_range_b575(__first, result.__in_),
        __out_: __rewrap_iter_array_u8_32_ptr_37b7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2e69(
    __first: *const array_usize_12,
    __last: *const array_usize_12,
    __out_first: *mut array_usize_12,
) -> __in_out_result_6c64 {
    let range = __unwrap_range_c549(__first, __last);
    let result: __in_out_result_6c64 =
        rt::zeroed!(__copy_impl).call_c164(range.first, range.second, __unwrap_iter_de05(__out_first));
    __in_out_result_6c64 {
        __in_: __rewrap_range_64c2(__first, result.__in_),
        __out_: __rewrap_iter_4083(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8242(
    __first: *const array_usize_4,
    __last: *const array_usize_4,
    __out_first: *mut array_usize_4,
) -> __in_out_result_34a4 {
    let range = __unwrap_range_adb6(__first, __last);
    let result: __in_out_result_34a4 =
        rt::zeroed!(__copy_impl).call_59df(range.first, range.second, __unwrap_iter_8c88(__out_first));
    __in_out_result_34a4 {
        __in_: __rewrap_range_2ca5(__first, result.__in_),
        __out_: __rewrap_iter_06ae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_758d(
    __first: *const array_usize_8,
    __last: *const array_usize_8,
    __out_first: *mut array_usize_8,
) -> __in_out_result_4072 {
    let range = __unwrap_range_e3d5(__first, __last);
    let result: __in_out_result_4072 =
        rt::zeroed!(__copy_impl).call_7170(range.first, range.second, __unwrap_iter_549f(__out_first));
    __in_out_result_4072 {
        __in_: __rewrap_range_97ad(__first, result.__in_),
        __out_: __rewrap_iter_5a7b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_888d(
    __first: *const array_u16_16,
    __last: *const array_u16_16,
    __out_first: *mut array_u16_16,
) -> __in_out_result_a4a7 {
    let range = __unwrap_range_2a62(__first, __last);
    let result: __in_out_result_a4a7 =
        rt::zeroed!(__copy_impl).call_57df(range.first, range.second, __unwrap_iter_array_u16_16_ptr_9104(__out_first));
    __in_out_result_a4a7 {
        __in_: __rewrap_range_0014(__first, result.__in_),
        __out_: __rewrap_iter_array_u16_16_ptr_70a1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4195(
    __first: *const variant_i8_ElementOfImplCorpusType,
    __last: *const variant_i8_ElementOfImplCorpusType,
    __out_first: *mut variant_i8_ElementOfImplCorpusType,
) -> __in_out_result_f846 {
    let range = __unwrap_range_b0bf(__first, __last);
    let result: __in_out_result_f846 =
        rt::zeroed!(__copy_impl).call_74a4(range.first, range.second, __unwrap_iter_e4f7(__out_first));
    __in_out_result_f846 {
        __in_: __rewrap_range_8c0e(__first, result.__in_),
        __out_: __rewrap_iter_d4bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e483(
    __first: *const variant_ElementOfImplCorpusType_i32,
    __last: *const variant_ElementOfImplCorpusType_i32,
    __out_first: *mut variant_ElementOfImplCorpusType_i32,
) -> __in_out_result_893a {
    let range = __unwrap_range_0433(__first, __last);
    let result: __in_out_result_893a =
        rt::zeroed!(__copy_impl).call_99e7(range.first, range.second, __unwrap_iter_38dd(__out_first));
    __in_out_result_893a {
        __in_: __rewrap_range_f227(__first, result.__in_),
        __out_: __rewrap_iter_abd9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8f9c(
    __first: *const variant_ElementOfImplCorpusType_u32,
    __last: *const variant_ElementOfImplCorpusType_u32,
    __out_first: *mut variant_ElementOfImplCorpusType_u32,
) -> __in_out_result_35ff {
    let range = __unwrap_range_b203(__first, __last);
    let result: __in_out_result_35ff =
        rt::zeroed!(__copy_impl).call_de63(range.first, range.second, __unwrap_iter_dd7e(__out_first));
    __in_out_result_35ff {
        __in_: __rewrap_range_a1d1(__first, result.__in_),
        __out_: __rewrap_iter_daa8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_efbc(
    __first: *const variant_Flag_Flag,
    __last: *const variant_Flag_Flag,
    __out_first: *mut variant_Flag_Flag,
) -> __in_out_result_a310 {
    let range = __unwrap_range_c093(__first, __last);
    let result: __in_out_result_a310 =
        rt::zeroed!(__copy_impl).call_96c4(range.first, range.second, __unwrap_iter_4dc1(__out_first));
    __in_out_result_a310 {
        __in_: __rewrap_range_e5bc(__first, result.__in_),
        __out_: __rewrap_iter_346d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c287(
    __first: *const u8,
    __last: *const u8,
    __out_first: back_insert_iterator_vector_u8,
) -> __in_out_result_const_u8_ptr_eb6d {
    let range = __unwrap_range_const_u8_ptr_const_u8_ptr(__first, __last);
    let result: __in_out_result_const_u8_ptr_eb6d =
        rt::zeroed!(__copy_impl).call_const_u8_ptr_5ca6(range.first, range.second, __unwrap_iter_8eeb(__out_first));
    __in_out_result_const_u8_ptr_eb6d {
        __in_: __rewrap_range_const_u8_ptr_5ee3(__first, result.__in_),
        __out_: __rewrap_iter_f51e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_271e(
    __first: *const u16,
    __last: *const u16,
    __out_first: back_insert_iterator_vector_u16,
) -> __in_out_result_const_u16_ptr_24af {
    let range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(__first, __last);
    let result: __in_out_result_const_u16_ptr_24af =
        rt::zeroed!(__copy_impl).call_const_u16_ptr_92a8(range.first, range.second, __unwrap_iter_9602(__out_first));
    __in_out_result_const_u16_ptr_24af {
        __in_: __rewrap_range_const_u16_ptr_cc02(__first, result.__in_),
        __out_: __rewrap_iter_a276(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_723c(
    __first: *const DefaultExportKind,
    __last: *const DefaultExportKind,
    __out_first: *mut DefaultExportKind,
) -> __in_out_result_8975 {
    let range = __unwrap_range_41f0(__first, __last);
    let result: __in_out_result_8975 =
        rt::zeroed!(__copy_impl).call_ed4b(range.first, range.second, __unwrap_iter_f9b0(__out_first));
    __in_out_result_8975 {
        __in_: __rewrap_range_d935(__first, result.__in_),
        __out_: __rewrap_iter_9fa6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fc06(
    __first: *const DriverActionKind,
    __last: *const DriverActionKind,
    __out_first: *mut DriverActionKind,
) -> __in_out_result_e924 {
    let range = __unwrap_range_0078(__first, __last);
    let result: __in_out_result_e924 =
        rt::zeroed!(__copy_impl).call_6b6b(range.first, range.second, __unwrap_iter_90e9(__out_first));
    __in_out_result_e924 {
        __in_: __rewrap_range_3dfb(__first, result.__in_),
        __out_: __rewrap_iter_8683(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bb77(
    __first: *const EdgeKind,
    __last: *const EdgeKind,
    __out_first: *mut EdgeKind,
) -> __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
    let range = __unwrap_range_cfba(__first, __last);
    let result: __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr = rt::zeroed!(__copy_impl)
        .call_const_EdgeKind_EdgeKind_0(range.first, range.second, __unwrap_iter_EdgeKind_ptr_426c(__out_first));
    __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
        __in_: __rewrap_range_a81d(__first, result.__in_),
        __out_: __rewrap_iter_EdgeKind_ptr_fb9a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2cc6(
    __first: *const OpKind,
    __last: *const OpKind,
    __out_first: *mut OpKind,
) -> __in_out_result_const_OpKind_ptr_OpKind_ptr {
    let range = __unwrap_range_const_OpKind_ptr_7301(__first, __last);
    let result: __in_out_result_const_OpKind_ptr_OpKind_ptr = rt::zeroed!(__copy_impl).call_const_OpKind_OpKind_0(
        range.first,
        range.second,
        __unwrap_iter_OpKind_ptr_afb2(__out_first),
    );
    __in_out_result_const_OpKind_ptr_OpKind_ptr {
        __in_: __rewrap_range_const_OpKind_ptr_6e09(__first, result.__in_),
        __out_: __rewrap_iter_OpKind_ptr_c687(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_31cc(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
    __out_first: *mut SyntheticModuleKind,
) -> __in_out_result_fe94 {
    let range = __unwrap_range_99e6(__first, __last);
    let result: __in_out_result_fe94 =
        rt::zeroed!(__copy_impl).call_df36(range.first, range.second, __unwrap_iter_588a(__out_first));
    __in_out_result_fe94 {
        __in_: __rewrap_range_8dcc(__first, result.__in_),
        __out_: __rewrap_iter_bd70(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a51a(
    __first: *const ThenSettleKind,
    __last: *const ThenSettleKind,
    __out_first: *mut ThenSettleKind,
) -> __in_out_result_fa56 {
    let range = __unwrap_range_9082(__first, __last);
    let result: __in_out_result_fa56 =
        rt::zeroed!(__copy_impl).call_84fa(range.first, range.second, __unwrap_iter_6ac6(__out_first));
    __in_out_result_fa56 {
        __in_: __rewrap_range_d0d7(__first, result.__in_),
        __out_: __rewrap_iter_f8f0(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_32a1(
    __first: *const WrapperKind,
    __last: *const WrapperKind,
    __out_first: *mut WrapperKind,
) -> __in_out_result_465d {
    let range = __unwrap_range_2072(__first, __last);
    let result: __in_out_result_465d = rt::zeroed!(__copy_impl).call_const_WrapperKind_WrapperKind_0(
        range.first,
        range.second,
        __unwrap_iter_WrapperKind_ptr_b051(__out_first),
    );
    __in_out_result_465d {
        __in_: __rewrap_range_df00(__first, result.__in_),
        __out_: __rewrap_iter_WrapperKind_ptr_fe3a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_064d(
    __first: *const Local_String_,
    __last: *const Local_String_,
    __out_first: *mut Local_String_,
) -> __in_out_result_ac6b {
    let range = __unwrap_range_fe4a(__first, __last);
    let result: __in_out_result_ac6b =
        rt::zeroed!(__copy_impl).call_0c6f(range.first, range.second, __unwrap_iter_28a8(__out_first));
    __in_out_result_ac6b {
        __in_: __rewrap_range_a2cd(__first, result.__in_),
        __out_: __rewrap_iter_40fe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_84a5(
    __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __out_first: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> __in_out_result_const_Chunk_ptr_Chunk_ptr {
    let range = __unwrap_range_const_Chunk_ptr_const_Chunk_ptr(__first, __last);
    let result: __in_out_result_const_Chunk_ptr_Chunk_ptr = rt::zeroed!(__copy_impl).call_const_Chunk_Chunk_0(
        range.first,
        range.second,
        __unwrap_iter_Chunk_ptr_bddd(__out_first),
    );
    __in_out_result_const_Chunk_ptr_Chunk_ptr {
        __in_: __rewrap_range_const_Chunk_ptr_de5f(__first, result.__in_),
        __out_: __rewrap_iter_Chunk_ptr_b211(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_11ad(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_df58 {
    let range = __unwrap_range_5cfb(__first, __last);
    let result: __in_out_result_df58 =
        rt::zeroed!(__copy_impl).call_1433(range.first, range.second, __unwrap_iter_f071(__out_first));
    __in_out_result_df58 {
        __in_: __rewrap_range_9b7b(__first, result.__in_),
        __out_: __rewrap_iter_066a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2988(
    __first: *const SharedFlag,
    __last: *const SharedFlag,
    __out_first: *mut SharedFlag,
) -> __in_out_result_328c {
    let range = __unwrap_range_d16f(__first, __last);
    let result: __in_out_result_328c = rt::zeroed!(__copy_impl).call_const_SharedFlag_SharedFlag_0(
        range.first,
        range.second,
        __unwrap_iter_SharedFlag_ptr_c27e(__out_first),
    );
    __in_out_result_328c {
        __in_: __rewrap_range_2b8b(__first, result.__in_),
        __out_: __rewrap_iter_SharedFlag_ptr_03f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0602(
    __first: *const ScopeIterator_ScopeType,
    __last: *const ScopeIterator_ScopeType,
    __out_first: *mut ScopeIterator_ScopeType,
) -> __in_out_result_a15e {
    let range = __unwrap_range_6b31(__first, __last);
    let result: __in_out_result_a15e = rt::zeroed!(__copy_impl).call_const_ScopeType_ScopeType_0(
        range.first,
        range.second,
        __unwrap_iter_ScopeType_ptr_ba88(__out_first),
    );
    __in_out_result_a15e {
        __in_: __rewrap_range_3203(__first, result.__in_),
        __out_: __rewrap_iter_ScopeType_ptr_92eb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7d64(
    __first: *const InnerPointerResolutionTest_ObjectRequest,
    __last: *const InnerPointerResolutionTest_ObjectRequest,
    __out_first: *mut InnerPointerResolutionTest_ObjectRequest,
) -> __in_out_result_4500 {
    let range = __unwrap_range_0a89(__first, __last);
    let result: __in_out_result_4500 =
        rt::zeroed!(__copy_impl).call_abab(range.first, range.second, __unwrap_iter_3bf5(__out_first));
    __in_out_result_4500 {
        __in_: __rewrap_range_8d91(__first, result.__in_),
        __out_: __rewrap_iter_13ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_042b(
    __first: *const SnapshotScopeId,
    __last: *const SnapshotScopeId,
    __out_first: *mut SnapshotScopeId,
) -> __in_out_result_e94b {
    let range = __unwrap_range_75e3(__first, __last);
    let result: __in_out_result_e94b =
        rt::zeroed!(__copy_impl).call_cf46(range.first, range.second, __unwrap_iter_0344(__out_first));
    __in_out_result_e94b {
        __in_: __rewrap_range_ed2c(__first, result.__in_),
        __out_: __rewrap_iter_1fca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_920a(
    __first: *const FlagAndName,
    __last: *const FlagAndName,
    __out_first: *mut FlagAndName,
) -> __in_out_result_f073 {
    let range = __unwrap_range_f017(__first, __last);
    let result: __in_out_result_f073 = rt::zeroed!(__copy_impl).call_const_FlagAndName_FlagAndName_0(
        range.first,
        range.second,
        __unwrap_iter_FlagAndName_ptr_d42a(__out_first),
    );
    __in_out_result_f073 {
        __in_: __rewrap_range_701a(__first, result.__in_),
        __out_: __rewrap_iter_FlagAndName_ptr_cf7f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b5c3(
    __first: *const Handle_JSArray,
    __last: *const Handle_JSArray,
    __out_first: *mut Handle_JSArray,
) -> __in_out_result_6c39 {
    let range = __unwrap_range_a604(__first, __last);
    let result: __in_out_result_6c39 =
        rt::zeroed!(__copy_impl).call_08be(range.first, range.second, __unwrap_iter_492b(__out_first));
    __in_out_result_6c39 {
        __in_: __rewrap_range_1d0a(__first, result.__in_),
        __out_: __rewrap_iter_7e8c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6c81(
    __first: *const MicrotaskQueueTestConfig,
    __last: *const MicrotaskQueueTestConfig,
    __out_first: *mut MicrotaskQueueTestConfig,
) -> __in_out_result_c8ac {
    let range = __unwrap_range_0af6(__first, __last);
    let result: __in_out_result_c8ac =
        rt::zeroed!(__copy_impl).call_426a(range.first, range.second, __unwrap_iter_5e68(__out_first));
    __in_out_result_c8ac {
        __in_: __rewrap_range_670e(__first, result.__in_),
        __out_: __rewrap_iter_d9d1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_23d3(
    __first: *const NumberFormatSpan,
    __last: *const NumberFormatSpan,
    __out_first: *mut NumberFormatSpan,
) -> __in_out_result_401d {
    let range = __unwrap_range_4dbd(__first, __last);
    let result: __in_out_result_401d =
        rt::zeroed!(__copy_impl).call_bbe8(range.first, range.second, __unwrap_iter_bb98(__out_first));
    __in_out_result_401d {
        __in_: __rewrap_range_689f(__first, result.__in_),
        __out_: __rewrap_iter_93fe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_743e(
    __first: *const Runtime_FunctionId,
    __last: *const Runtime_FunctionId,
    __out_first: *mut Runtime_FunctionId,
) -> __in_out_result_e997 {
    let range = __unwrap_range_03aa(__first, __last);
    let result: __in_out_result_e997 = rt::zeroed!(__copy_impl).call_const_FunctionId_FunctionId_0(
        range.first,
        range.second,
        __unwrap_iter_FunctionId_ptr_362c(__out_first),
    );
    __in_out_result_e997 {
        __in_: __rewrap_range_ee0d(__first, result.__in_),
        __out_: __rewrap_iter_FunctionId_ptr_9942(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e922(
    __first: *const Tagged_Object,
    __last: *const Tagged_Object,
    __out_first: *mut Tagged_Object,
) -> __in_out_result_5a49 {
    let range = __unwrap_range_4ec2(__first, __last);
    let result: __in_out_result_5a49 =
        rt::zeroed!(__copy_impl).call_4b99(range.first, range.second, __unwrap_iter_4d5e(__out_first));
    __in_out_result_5a49 {
        __in_: __rewrap_range_79b3(__first, result.__in_),
        __out_: __rewrap_iter_5bf6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a159(
    __first: *const ParameterType,
    __last: *const ParameterType,
    __out_first: *mut ParameterType,
) -> __in_out_result_99c4 {
    let range = __unwrap_range_2cba(__first, __last);
    let result: __in_out_result_99c4 =
        rt::zeroed!(__copy_impl).call_9f07(range.first, range.second, __unwrap_iter_7b84(__out_first));
    __in_out_result_99c4 {
        __in_: __rewrap_range_6d12(__first, result.__in_),
        __out_: __rewrap_iter_77f7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2313(
    __first: *const AllocatedOperand,
    __last: *const AllocatedOperand,
    __out_first: *mut AllocatedOperand,
) -> __in_out_result_ff7a {
    let range = __unwrap_range_eebd(__first, __last);
    let result: __in_out_result_ff7a =
        rt::zeroed!(__copy_impl).call_09cb(range.first, range.second, __unwrap_iter_be63(__out_first));
    __in_out_result_ff7a {
        __in_: __rewrap_range_c692(__first, result.__in_),
        __out_: __rewrap_iter_a0e1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f66e(
    __first: *const ConstantOperand,
    __last: *const ConstantOperand,
    __out_first: *mut ConstantOperand,
) -> __in_out_result_0b8e {
    let range = __unwrap_range_88dd(__first, __last);
    let result: __in_out_result_0b8e =
        rt::zeroed!(__copy_impl).call_6694(range.first, range.second, __unwrap_iter_32b4(__out_first));
    __in_out_result_0b8e {
        __in_: __rewrap_range_14d7(__first, result.__in_),
        __out_: __rewrap_iter_7446(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_98d7(
    __first: *const ElementAccess,
    __last: *const ElementAccess,
    __out_first: *mut ElementAccess,
) -> __in_out_result_4ac1 {
    let range = __unwrap_range_afb6(__first, __last);
    let result: __in_out_result_4ac1 =
        rt::zeroed!(__copy_impl).call_5a7b(range.first, range.second, __unwrap_iter_4d10(__out_first));
    __in_out_result_4ac1 {
        __in_: __rewrap_range_8aad(__first, result.__in_),
        __out_: __rewrap_iter_a3aa(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fa6c(
    __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __out_first: *mut InstructionOperand,
) -> __in_out_result_edad {
    let range = __unwrap_range_0b89(__first, __last);
    let result: __in_out_result_edad =
        rt::zeroed!(__copy_impl).call_d57b(range.first, range.second, __unwrap_iter_cdf1(__out_first));
    __in_out_result_edad {
        __in_: __rewrap_range_8e8a(__first, result.__in_),
        __out_: __rewrap_iter_243f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9fae(
    __first: *const WriteBarrierKind,
    __last: *const WriteBarrierKind,
    __out_first: *mut WriteBarrierKind,
) -> __in_out_result_5315 {
    let range = __unwrap_range_de55(__first, __last);
    let result: __in_out_result_5315 =
        rt::zeroed!(__copy_impl).call_1f44(range.first, range.second, __unwrap_iter_6ae7(__out_first));
    __in_out_result_5315 {
        __in_: __rewrap_range_7d54(__first, result.__in_),
        __out_: __rewrap_iter_3e77(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f0f1(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
    __out_first: *mut SharedOperator,
) -> __in_out_result_bda8 {
    let range = __unwrap_range_fdc0(__first, __last);
    let result: __in_out_result_bda8 =
        rt::zeroed!(__copy_impl).call_7bbb(range.first, range.second, __unwrap_iter_cae6(__out_first));
    __in_out_result_bda8 {
        __in_: __rewrap_range_a38b(__first, result.__in_),
        __out_: __rewrap_iter_31fb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_45e9(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __out_first: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> __in_out_result_b9c2 {
    let range = __unwrap_range_c925(__first, __last);
    let result: __in_out_result_b9c2 =
        rt::zeroed!(__copy_impl).call_89c7(range.first, range.second, __unwrap_iter_49f4(__out_first));
    __in_out_result_b9c2 {
        __in_: __rewrap_range_c747(__first, result.__in_),
        __out_: __rewrap_iter_3af8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1d43(
    __first: *const PureOperator,
    __last: *const PureOperator,
    __out_first: *mut PureOperator,
) -> __in_out_result_f072 {
    let range = __unwrap_range_473b(__first, __last);
    let result: __in_out_result_f072 =
        rt::zeroed!(__copy_impl).call_3639(range.first, range.second, __unwrap_iter_PureOperator_ptr_0603(__out_first));
    __in_out_result_f072 {
        __in_: __rewrap_range_fc16(__first, result.__in_),
        __out_: __rewrap_iter_PureOperator_ptr_934e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9698(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
    __out_first: *mut BinaryOperation,
) -> __in_out_result_a520 {
    let range = __unwrap_range_0e01(__first, __last);
    let result: __in_out_result_a520 =
        rt::zeroed!(__copy_impl).call_e7b8(range.first, range.second, __unwrap_iter_f30e(__out_first));
    __in_out_result_a520 {
        __in_: __rewrap_range_a777(__first, result.__in_),
        __out_: __rewrap_iter_1c22(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3770(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
    __out_first: *mut LoadWithToInt64Extension,
) -> __in_out_result_e6df {
    let range = __unwrap_range_767a(__first, __last);
    let result: __in_out_result_e6df =
        rt::zeroed!(__copy_impl).call_ddf1(range.first, range.second, __unwrap_iter_4172(__out_first));
    __in_out_result_e6df {
        __in_: __rewrap_range_aa3d(__first, result.__in_),
        __out_: __rewrap_iter_9251(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5e5e(
    __first: *const MachInst2,
    __last: *const MachInst2,
    __out_first: *mut MachInst2,
) -> __in_out_result_eae7 {
    let range = __unwrap_range_4457(__first, __last);
    let result: __in_out_result_eae7 = rt::zeroed!(__copy_impl).call_const_MachInst2_MachInst2_0(
        range.first,
        range.second,
        __unwrap_iter_MachInst2_ptr_24b6(__out_first),
    );
    __in_out_result_eae7 {
        __in_: __rewrap_range_ca67(__first, result.__in_),
        __out_: __rewrap_iter_MachInst2_ptr_be73(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d24d(
    __first: *const MemoryAccess,
    __last: *const MemoryAccess,
    __out_first: *mut MemoryAccess,
) -> __in_out_result_dd3a {
    let range = __unwrap_range_6773(__first, __last);
    let result: __in_out_result_dd3a =
        rt::zeroed!(__copy_impl).call_44c0(range.first, range.second, __unwrap_iter_MemoryAccess_ptr_0531(__out_first));
    __in_out_result_dd3a {
        __in_: __rewrap_range_38a7(__first, result.__in_),
        __out_: __rewrap_iter_MemoryAccess_ptr_47ab(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c004(
    __first: *const AddOrSub128,
    __last: *const AddOrSub128,
    __out_first: *mut AddOrSub128,
) -> __in_out_result_49e1 {
    let range = __unwrap_range_839b(__first, __last);
    let result: __in_out_result_49e1 = rt::zeroed!(__copy_impl).call_const_AddOrSub128_AddOrSub128_0(
        range.first,
        range.second,
        __unwrap_iter_AddOrSub128_ptr_f2dd(__out_first),
    );
    __in_out_result_49e1 {
        __in_: __rewrap_range_9b1e(__first, result.__in_),
        __out_: __rewrap_iter_AddOrSub128_ptr_29cf(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4f19(
    __first: *const ArchShuffle,
    __last: *const ArchShuffle,
    __out_first: *mut ArchShuffle,
) -> __in_out_result_036f {
    let range = __unwrap_range_e627(__first, __last);
    let result: __in_out_result_036f = rt::zeroed!(__copy_impl).call_const_ArchShuffle_ArchShuffle_0(
        range.first,
        range.second,
        __unwrap_iter_ArchShuffle_ptr_9fcd(__out_first),
    );
    __in_out_result_036f {
        __in_: __rewrap_range_6dfd(__first, result.__in_),
        __out_: __rewrap_iter_ArchShuffle_ptr_c797(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3546(
    __first: *const BoundedLoop,
    __last: *const BoundedLoop,
    __out_first: *mut BoundedLoop,
) -> __in_out_result_b4cf {
    let range = __unwrap_range_ba6b(__first, __last);
    let result: __in_out_result_b4cf = rt::zeroed!(__copy_impl).call_const_BoundedLoop_BoundedLoop_0(
        range.first,
        range.second,
        __unwrap_iter_BoundedLoop_ptr_1c70(__out_first),
    );
    __in_out_result_b4cf {
        __in_: __rewrap_range_5a29(__first, result.__in_),
        __out_: __rewrap_iter_BoundedLoop_ptr_69d1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d18b(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
    __out_first: *mut BoundedPartialLoop,
) -> __in_out_result_ed58 {
    let range = __unwrap_range_17e2(__first, __last);
    let result: __in_out_result_ed58 =
        rt::zeroed!(__copy_impl).call_913b(range.first, range.second, __unwrap_iter_4f5b(__out_first));
    __in_out_result_ed58 {
        __in_: __rewrap_range_d132(__first, result.__in_),
        __out_: __rewrap_iter_8bb8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3b55(
    __first: *const Float32Type,
    __last: *const Float32Type,
    __out_first: *mut Float32Type,
) -> __in_out_result_29a2 {
    let range = __unwrap_range_aeb4(__first, __last);
    let result: __in_out_result_29a2 = rt::zeroed!(__copy_impl).call_const_Float32Type_Float32Type_0(
        range.first,
        range.second,
        __unwrap_iter_Float32Type_ptr_5678(__out_first),
    );
    __in_out_result_29a2 {
        __in_: __rewrap_range_fccd(__first, result.__in_),
        __out_: __rewrap_iter_Float32Type_ptr_6dfc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b11e(
    __first: *const Float64Type,
    __last: *const Float64Type,
    __out_first: *mut Float64Type,
) -> __in_out_result_ab2f {
    let range = __unwrap_range_d472(__first, __last);
    let result: __in_out_result_ab2f = rt::zeroed!(__copy_impl).call_const_Float64Type_Float64Type_0(
        range.first,
        range.second,
        __unwrap_iter_Float64Type_ptr_0330(__out_first),
    );
    __in_out_result_ab2f {
        __in_: __rewrap_range_857c(__first, result.__in_),
        __out_: __rewrap_iter_Float64Type_ptr_d54c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_01bd(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
    __out_first: *mut OverflowBinopOp,
) -> __in_out_result_9556 {
    let range = __unwrap_range_9b10(__first, __last);
    let result: __in_out_result_9556 =
        rt::zeroed!(__copy_impl).call_62f6(range.first, range.second, __unwrap_iter_e9b2(__out_first));
    __in_out_result_9556 {
        __in_: __rewrap_range_04b1(__first, result.__in_),
        __out_: __rewrap_iter_7e90(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b568(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
    __out_first: *mut ShuffleWithZeroInput,
) -> __in_out_result_df13 {
    let range = __unwrap_range_5c2e(__first, __last);
    let result: __in_out_result_df13 =
        rt::zeroed!(__copy_impl).call_1773(range.first, range.second, __unwrap_iter_3e3f(__out_first));
    __in_out_result_df13 {
        __in_: __rewrap_range_d48f(__first, result.__in_),
        __out_: __rewrap_iter_09fa(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_22f1(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
    __out_first: *mut SwizzleConstants,
) -> __in_out_result_e4de {
    let range = __unwrap_range_656d(__first, __last);
    let result: __in_out_result_e4de =
        rt::zeroed!(__copy_impl).call_2907(range.first, range.second, __unwrap_iter_36b0(__out_first));
    __in_out_result_e4de {
        __in_: __rewrap_range_74cd(__first, result.__in_),
        __out_: __rewrap_iter_210f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1cd8(
    __first: *const Word32Type,
    __last: *const Word32Type,
    __out_first: *mut Word32Type,
) -> __in_out_result_ad2c {
    let range = __unwrap_range_f595(__first, __last);
    let result: __in_out_result_ad2c = rt::zeroed!(__copy_impl).call_const_Word32Type_Word32Type_0(
        range.first,
        range.second,
        __unwrap_iter_Word32Type_ptr_b654(__out_first),
    );
    __in_out_result_ad2c {
        __in_: __rewrap_range_e1eb(__first, result.__in_),
        __out_: __rewrap_iter_Word32Type_ptr_6ab3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cf92(
    __first: *const Word64Type,
    __last: *const Word64Type,
    __out_first: *mut Word64Type,
) -> __in_out_result_296c {
    let range = __unwrap_range_be84(__first, __last);
    let result: __in_out_result_296c = rt::zeroed!(__copy_impl).call_const_Word64Type_Word64Type_0(
        range.first,
        range.second,
        __unwrap_iter_Word64Type_ptr_df55(__out_first),
    );
    __in_out_result_296c {
        __in_: __rewrap_range_019c(__first, result.__in_),
        __out_: __rewrap_iter_Word64Type_ptr_fe9e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9e34(
    __first: *const Flag,
    __last: *const Flag,
    __out_first: *mut Flag,
) -> __in_out_result_const_Flag_ptr_Flag_ptr {
    let range = __unwrap_range_const_Flag_ptr_const_Flag_ptr(__first, __last);
    let result: __in_out_result_const_Flag_ptr_Flag_ptr = rt::zeroed!(__copy_impl).call_const_Flag_Flag_0(
        range.first,
        range.second,
        __unwrap_iter_Flag_ptr_3d36(__out_first),
    );
    __in_out_result_const_Flag_ptr_Flag_ptr {
        __in_: __rewrap_range_const_Flag_ptr_e5a9(__first, result.__in_),
        __out_: __rewrap_iter_Flag_ptr_0e89(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_eca3(
    __first: *const AddressType,
    __last: *const AddressType,
    __out_first: *mut AddressType,
) -> __in_out_result_62fd {
    let range = __unwrap_range_2fda(__first, __last);
    let result: __in_out_result_62fd = rt::zeroed!(__copy_impl).call_const_AddressType_AddressType_0(
        range.first,
        range.second,
        __unwrap_iter_AddressType_ptr_a6d4(__out_first),
    );
    __in_out_result_62fd {
        __in_: __rewrap_range_6b7e(__first, result.__in_),
        __out_: __rewrap_iter_AddressType_ptr_5162(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_648a(
    __first: *const CompileType,
    __last: *const CompileType,
    __out_first: *mut CompileType,
) -> __in_out_result_ce04 {
    let range = __unwrap_range_2ced(__first, __last);
    let result: __in_out_result_ce04 = rt::zeroed!(__copy_impl).call_const_CompileType_CompileType_0(
        range.first,
        range.second,
        __unwrap_iter_CompileType_ptr_1694(__out_first),
    );
    __in_out_result_ce04 {
        __in_: __rewrap_range_8a66(__first, result.__in_),
        __out_: __rewrap_iter_CompileType_ptr_d9c1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6fee(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
    __out_first: *mut DebugSideTable_Entry_Value,
) -> __in_out_result_const_Value_ptr_Value_ptr {
    let range = __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_5cbc1(__first, __last);
    let result: __in_out_result_const_Value_ptr_Value_ptr = rt::zeroed!(__copy_impl).call_const_Value_Value_0(
        range.first,
        range.second,
        __unwrap_iter_Value_ptr_a5dc(__out_first),
    );
    __in_out_result_const_Value_ptr_Value_ptr {
        __in_: __rewrap_range_const_Value_ptr_3ea8(__first, result.__in_),
        __out_: __rewrap_iter_Value_ptr_1acc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fa57(
    __first: *const FuzzExtMulPairwiseTree,
    __last: *const FuzzExtMulPairwiseTree,
    __out_first: *mut FuzzExtMulPairwiseTree,
) -> __in_out_result_ac40 {
    let range = __unwrap_range_056e(__first, __last);
    let result: __in_out_result_ac40 =
        rt::zeroed!(__copy_impl).call_a03b(range.first, range.second, __unwrap_iter_296b(__out_first));
    __in_out_result_ac40 {
        __in_: __rewrap_range_c74a(__first, result.__in_),
        __out_: __rewrap_iter_5414(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c89f(
    __first: *const GenericKind,
    __last: *const GenericKind,
    __out_first: *mut GenericKind,
) -> __in_out_result_6c1c {
    let range = __unwrap_range_34ab(__first, __last);
    let result: __in_out_result_6c1c = rt::zeroed!(__copy_impl).call_const_GenericKind_GenericKind_0(
        range.first,
        range.second,
        __unwrap_iter_GenericKind_ptr_79cc(__out_first),
    );
    __in_out_result_6c1c {
        __in_: __rewrap_range_49f1(__first, result.__in_),
        __out_: __rewrap_iter_GenericKind_ptr_b41c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_12e0(
    __first: *const Nullability,
    __last: *const Nullability,
    __out_first: *mut Nullability,
) -> __in_out_result_b4c0 {
    let range = __unwrap_range_8e4b(__first, __last);
    let result: __in_out_result_b4c0 = rt::zeroed!(__copy_impl).call_const_Nullability_Nullability_0(
        range.first,
        range.second,
        __unwrap_iter_Nullability_ptr_a5ff(__out_first),
    );
    __in_out_result_b4c0 {
        __in_: __rewrap_range_076b(__first, result.__in_),
        __out_: __rewrap_iter_Nullability_ptr_8a3a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b73e(
    __first: *const TrapHandlerStyle,
    __last: *const TrapHandlerStyle,
    __out_first: *mut TrapHandlerStyle,
) -> __in_out_result_f77f {
    let range = __unwrap_range_fac5(__first, __last);
    let result: __in_out_result_f77f =
        rt::zeroed!(__copy_impl).call_ef8d(range.first, range.second, __unwrap_iter_7f6f(__out_first));
    __in_out_result_f77f {
        __in_: __rewrap_range_af38(__first, result.__in_),
        __out_: __rewrap_iter_4e11(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5975(
    __first: *const WasmCodeRange,
    __last: *const WasmCodeRange,
    __out_first: *mut WasmCodeRange,
) -> __in_out_result_1be3 {
    let range = __unwrap_range_e8b5(__first, __last);
    let result: __in_out_result_1be3 =
        rt::zeroed!(__copy_impl).call_603e(range.first, range.second, __unwrap_iter_eb1e(__out_first));
    __in_out_result_1be3 {
        __in_: __rewrap_range_45e7(__first, result.__in_),
        __out_: __rewrap_iter_2ae8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_14bd(
    __first: *const WasmOpcode,
    __last: *const WasmOpcode,
    __out_first: *mut WasmOpcode,
) -> __in_out_result_d1f6 {
    let range = __unwrap_range_0ddb(__first, __last);
    let result: __in_out_result_d1f6 = rt::zeroed!(__copy_impl).call_const_WasmOpcode_WasmOpcode_0(
        range.first,
        range.second,
        __unwrap_iter_WasmOpcode_ptr_c6f9(__out_first),
    );
    __in_out_result_d1f6 {
        __in_: __rewrap_range_ab47(__first, result.__in_),
        __out_: __rewrap_iter_WasmOpcode_ptr_0b58(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ba6b(
    __first: *const WasmValue,
    __last: *const WasmValue,
    __out_first: *mut WasmValue,
) -> __in_out_result_f40b {
    let range = __unwrap_range_294a(__first, __last);
    let result: __in_out_result_f40b = rt::zeroed!(__copy_impl).call_const_WasmValue_WasmValue_0(
        range.first,
        range.second,
        __unwrap_iter_WasmValue_ptr_04f5(__out_first),
    );
    __in_out_result_f40b {
        __in_: __rewrap_range_35ec(__first, result.__in_),
        __out_: __rewrap_iter_WasmValue_ptr_55a0(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4ec3(
    __first: *const FieldType,
    __last: *const FieldType,
    __out_first: *mut FieldType,
) -> __in_out_result_02b7 {
    let range = __unwrap_range_ddd9(__first, __last);
    let result: __in_out_result_02b7 = rt::zeroed!(__copy_impl).call_const_FieldType_FieldType_0(
        range.first,
        range.second,
        __unwrap_iter_FieldType_ptr_731e(__out_first),
    );
    __in_out_result_02b7 {
        __in_: __rewrap_range_01d2(__first, result.__in_),
        __out_: __rewrap_iter_FieldType_ptr_c8ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5819(
    __first: *const ValType,
    __last: *const ValType,
    __out_first: *mut ValType,
) -> __in_out_result_const_ValType_ptr_ValType_ptr {
    let range = __unwrap_range_e15c(__first, __last);
    let result: __in_out_result_const_ValType_ptr_ValType_ptr = rt::zeroed!(__copy_impl).call_const_ValType_ValType_0(
        range.first,
        range.second,
        __unwrap_iter_ValType_ptr_b4a4(__out_first),
    );
    __in_out_result_const_ValType_ptr_ValType_ptr {
        __in_: __rewrap_range_fc31(__first, result.__in_),
        __out_: __rewrap_iter_ValType_ptr_adc3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1a10(
    __first: *mut f64,
    __last: *mut f64,
    __out_first: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    let range = __unwrap_range_f64_ptr_f64_ptr(__first, __last);
    let result: __in_out_result_f64_ptr_f64_ptr =
        rt::zeroed!(__copy_impl).call_f64_f64_0(range.first, range.second, __unwrap_iter_f64_ptr_78d3(__out_first));
    __in_out_result_f64_ptr_f64_ptr {
        __in_: __rewrap_range_f64_ptr_f64_ptr_f64_ptr(__first, result.__in_),
        __out_: __rewrap_iter_f64_ptr_f64_ptr_3aa2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bc73(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __out_first: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let range = __unwrap_range_Edge_ptr_Edge_ptr(__first, __last);
    let result: __in_out_result_Edge_ptr_Edge_ptr =
        rt::zeroed!(__copy_impl).call_Edge_Edge_0(range.first, range.second, __unwrap_iter_Edge_ptr_98a1(__out_first));
    __in_out_result_Edge_ptr_Edge_ptr {
        __in_: __rewrap_range_Edge_ptr_Edge_ptr_Edge_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Edge_ptr_0e66(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0e17(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __out_first: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    let range = __unwrap_range_i32_ptr_ptr_i32_ptr_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_ptr_i32_ptr_ptr = rt::zeroed!(__copy_impl).call_i32_ptr_i32_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_ptr_7e1d(__out_first),
    );
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __in_: __rewrap_range_i32_ptr_ptr_6a77(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_ptr_27c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c10(
    __first: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __out_first: *mut SparseArray_i32_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
    let range =
        __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_23c52(__first, __last);
    let result: __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 = rt::zeroed!(__copy_impl)
        .__Cr_call_IndexValue_IndexValue_0_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_co_2c607(
            range.first,
            range.second,
            __unwrap_iter_IndexValue_ptr_e040(__out_first),
        );
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
        __in_: __rewrap_range_IndexValue_ptr_cb6d(__first, result.__in_),
        __out_: __rewrap_iter_IndexValue_ptr_c4d4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b01a(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __last: *mut SparseArray_Thread_ptr_IndexValue,
    __out_first: *mut SparseArray_Thread_ptr_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
    let range =
        __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_9c06c(__first, __last);
    let result: __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa = rt::zeroed!(__copy_impl)
        .__Cr_call_IndexValue_IndexValue_0_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_co_85952(
            range.first,
            range.second,
            __unwrap_iter_IndexValue_ptr_a7a1(__out_first),
        );
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
        __in_: __rewrap_range_IndexValue_ptr_e800(__first, result.__in_),
        __out_: __rewrap_iter_IndexValue_ptr_9dcc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_930c(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
    __out_first: __bit_iterator_vector_bool_0,
) -> __in_out_result_9b43 {
    let range = __unwrap_range_f51d(__first, __last);
    let result = __copy_impl::call_f05a(range.first, range.second, __unwrap_iter_0918(__out_first));
    __in_out_result_9b43 {
        __in_: __rewrap_range_bdaa(__first, result.__in_),
        __out_: __rewrap_iter_c126(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5c10(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __out_first: __wrap_iter_i8_ptr,
) -> __in_out_result_b639 {
    let range = __unwrap_range_93a3(__first, __last);
    let result: crate::lib::__algorithm::in_out_result::__in_out_result_const_i8_ptr_i8_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_f3eef(
            range.first,
            range.second,
            __unwrap_iter_4941(__out_first),
        );
    __in_out_result_b639 {
        __in_: __rewrap_range_41d4(__first, result.__in_),
        __out_: __rewrap_iter_daa9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9e70(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __last: __wrap_iter_const_CopyableAny_ptr,
    __out_first: *mut CopyableAny,
) -> __in_out_result_47f3 {
    let range = __unwrap_range_5654(__first, __last);
    let result: __in_out_result_de6b =
        rt::zeroed!(__copy_impl).call_5b8b(range.first, range.second, __unwrap_iter_CopyableAny_ptr_24dd(__out_first));
    __in_out_result_47f3 {
        __in_: __rewrap_range_0905(__first, result.__in_),
        __out_: __rewrap_iter_CopyableAny_ptr_3754(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_94f9(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
    __out_first: *mut DictionaryEntry_string,
) -> __in_out_result_52a0 {
    let range = __unwrap_range_3f64(__first, __last);
    let result: __in_out_result_1e6a =
        rt::zeroed!(__copy_impl).call_4731(range.first, range.second, __unwrap_iter_0edc(__out_first));
    __in_out_result_52a0 {
        __in_: __rewrap_range_f06d(__first, result.__in_),
        __out_: __rewrap_iter_453a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9eff(
    __first: __wrap_iter_761e,
    __last: __wrap_iter_761e,
    __out_first: *mut DictionaryEntry_vector_i32,
) -> __in_out_result_f9dd {
    let range = __unwrap_range_d019(__first, __last);
    let result: __in_out_result_8705 =
        rt::zeroed!(__copy_impl).call_5e6e(range.first, range.second, __unwrap_iter_5b6a(__out_first));
    __in_out_result_f9dd {
        __in_: __rewrap_range_6d07(__first, result.__in_),
        __out_: __rewrap_iter_658a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4066(
    __first: __wrap_iter_37a1,
    __last: __wrap_iter_37a1,
    __out_first: *mut DictionaryEntry_vector_u8,
) -> __in_out_result_2c3e {
    let range = __unwrap_range_4bd4(__first, __last);
    let result: __in_out_result_1ea8 =
        rt::zeroed!(__copy_impl).call_b112(range.first, range.second, __unwrap_iter_d943(__out_first));
    __in_out_result_2c3e {
        __in_: __rewrap_range_b9c8(__first, result.__in_),
        __out_: __rewrap_iter_a727(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8618(
    __first: __wrap_iter_85cb,
    __last: __wrap_iter_85cb,
    __out_first: *mut DictionaryEntry_vector_u16,
) -> __in_out_result_a911 {
    let range = __unwrap_range_1146(__first, __last);
    let result: __in_out_result_aad0 =
        rt::zeroed!(__copy_impl).call_7748(range.first, range.second, __unwrap_iter_98bc(__out_first));
    __in_out_result_a911 {
        __in_: __rewrap_range_623a(__first, result.__in_),
        __out_: __rewrap_iter_40ef(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1e68(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __out_first: *mut i32,
) -> __in_out_result_e89a {
    let range = __unwrap_range_8b04(__first, __last);
    let result: __in_out_result_const_i32_ptr_i32_ptr = rt::zeroed!(__copy_impl).call_const_i32_i32_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_75bc(__out_first),
    );
    __in_out_result_e89a {
        __in_: __rewrap_range_7a1d(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3470(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __out_first: __wrap_iter_i32_ptr,
) -> __in_out_result_720e {
    let range = __unwrap_range_8b04(__first, __last);
    let result: __in_out_result_const_i32_ptr_i32_ptr =
        rt::zeroed!(__copy_impl).call_const_i32_i32_0(range.first, range.second, __unwrap_iter_1c2c(__out_first));
    __in_out_result_720e {
        __in_: __rewrap_range_7a1d(__first, result.__in_),
        __out_: __rewrap_iter_f84f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_32f5(
    __first: __wrap_iter_const_i16_ptr,
    __last: __wrap_iter_const_i16_ptr,
    __out_first: *mut i16,
) -> __in_out_result_b103 {
    let range = __unwrap_range_ef47(__first, __last);
    let result: __in_out_result_const_i16_ptr_i16_ptr = rt::zeroed!(__copy_impl).call_const_i16_i16_0(
        range.first,
        range.second,
        __unwrap_iter_i16_ptr_66f4(__out_first),
    );
    __in_out_result_b103 {
        __in_: __rewrap_range_090e(__first, result.__in_),
        __out_: __rewrap_iter_i16_ptr_i16_ptr_016d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ec90(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __out_first: __Cr___wrap_iter_u16_ptr_d44c5,
) -> __in_out_result_ac58 {
    let range = __unwrap_range_f78f(__first, __last);
    let result: __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a = rt::zeroed!(__copy_impl)
        .__Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_001e8(
            range.first,
            range.second,
            __unwrap_iter_25c8(__out_first),
        );
    __in_out_result_ac58 {
        __in_: __rewrap_range_03db(__first, result.__in_),
        __out_: __rewrap_iter_bc8b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_be0a(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __out_first: *mut u16,
) -> __in_out_result_3bab {
    let range = __unwrap_range_f78f(__first, __last);
    let result: __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a = rt::zeroed!(__copy_impl)
        .__Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_001e8(
            range.first,
            range.second,
            __unwrap_iter_u16_ptr_e878(__out_first),
        );
    __in_out_result_3bab {
        __in_: __rewrap_range_03db(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2684(
    __first: __wrap_iter_const_FieldType_ptr,
    __last: __wrap_iter_const_FieldType_ptr,
    __out_first: *mut FieldType,
) -> __in_out_result_48cd {
    let range = __unwrap_range_7283(__first, __last);
    let result: __in_out_result_02b7 = rt::zeroed!(__copy_impl).call_const_FieldType_FieldType_0(
        range.first,
        range.second,
        __unwrap_iter_FieldType_ptr_731e(__out_first),
    );
    __in_out_result_48cd {
        __in_: __rewrap_range_4b72(__first, result.__in_),
        __out_: __rewrap_iter_FieldType_ptr_c8ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_22f4(
    __first: __wrap_iter_const_ValType_ptr,
    __last: __wrap_iter_const_ValType_ptr,
    __out_first: *mut ValType,
) -> __in_out_result_33ea {
    let range = __unwrap_range_6f4f(__first, __last);
    let result: __in_out_result_const_ValType_ptr_ValType_ptr = rt::zeroed!(__copy_impl).call_const_ValType_ValType_0(
        range.first,
        range.second,
        __unwrap_iter_ValType_ptr_b4a4(__out_first),
    );
    __in_out_result_33ea {
        __in_: __rewrap_range_184e(__first, result.__in_),
        __out_: __rewrap_iter_ValType_ptr_adc3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a853(
    __first: __wrap_iter_Edge_ptr,
    __last: __wrap_iter_Edge_ptr,
    __out_first: *mut RegexpDFA_Edge,
) -> __in_out_result___wrap_iter_Edge_ptr_Edge_ptr {
    let range = __unwrap_range_222d(__first, __last);
    let result: __in_out_result_Edge_ptr_Edge_ptr =
        rt::zeroed!(__copy_impl).call_Edge_Edge_0(range.first, range.second, __unwrap_iter_Edge_ptr_98a1(__out_first));
    __in_out_result___wrap_iter_Edge_ptr_Edge_ptr {
        __in_: __rewrap_range_4bc6(__first, result.__in_),
        __out_: __rewrap_iter_Edge_ptr_0e66(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7e46(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __out_first: *mut i32,
) -> __in_out_result___wrap_iter_i32_ptr_i32_ptr {
    let range = __unwrap_range_8454(__first, __last);
    let result: __in_out_result_i32_ptr_i32_ptr =
        rt::zeroed!(__copy_impl).call_i32_i32_0(range.first, range.second, __unwrap_iter_i32_ptr_75bc(__out_first));
    __in_out_result___wrap_iter_i32_ptr_i32_ptr {
        __in_: __rewrap_range_c4bd(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c6b5(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_710b {
    let range = __unwrap_range_89db(__first, __last);
    let result: __in_out_result_551b =
        rt::zeroed!(__copy_impl).call_8419(range.first, range.second, __unwrap_iter_f071(__out_first));
    __in_out_result_710b {
        __in_: __rewrap_range_2c68(__first, result.__in_),
        __out_: __rewrap_iter_066a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0b03(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __last: __wrap_iter_Handle_FixedArray_ptr,
    __out_first: *mut Handle_FixedArray,
) -> __in_out_result_1f23 {
    let range = __unwrap_range_9e83(__first, __last);
    let result: __in_out_result_a2c0 =
        rt::zeroed!(__copy_impl).call_ef08(range.first, range.second, __unwrap_iter_36f0(__out_first));
    __in_out_result_1f23 {
        __in_: __rewrap_range_2978(__first, result.__in_),
        __out_: __rewrap_iter_e4e6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d37c(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __out_first: *mut MemoryRange,
) -> __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
    let range = __unwrap_range_MemoryRange_ptr_MemoryRange_ptr(__first, __last);
    let result: __in_out_result_MemoryRange_ptr_MemoryRange_ptr = rt::zeroed!(__copy_impl)
        .call_MemoryRange_MemoryRange_0(range.first, range.second, __unwrap_iter_MemoryRange_ptr_d051(__out_first));
    __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
        __in_: __rewrap_range_MemoryRange_ptr_2e73(__first, result.__in_),
        __out_: __rewrap_iter_MemoryRange_ptr_12e0(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5622(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    let range = __unwrap_range_d5eb(__first, __last);
    let result: __in_out_result_551b =
        rt::zeroed!(__copy_impl).call_8419(range.first, range.second, __unwrap_iter_f071(__out_first));
    __in_out_result_551b {
        __in_: __rewrap_range_34ea(__first, result.__in_),
        __out_: __rewrap_iter_066a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5518(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __out_first: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    let range = __unwrap_range_42de(__first, __last);
    let result: __in_out_result_a2c0 =
        rt::zeroed!(__copy_impl).call_ef08(range.first, range.second, __unwrap_iter_36f0(__out_first));
    __in_out_result_a2c0 {
        __in_: __rewrap_range_8854(__first, result.__in_),
        __out_: __rewrap_iter_e4e6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d390(
    __first: *const *mut HeapEntry,
    __last: *const *mut HeapEntry,
    __out_first: *mut *mut HeapEntry,
) -> __in_out_result_49a1 {
    let range = __unwrap_range_d3fb(__first, __last);
    let result: __in_out_result_49a1 =
        rt::zeroed!(__copy_impl).call_40af(range.first, range.second, __unwrap_iter_4575(__out_first));
    __in_out_result_49a1 {
        __in_: __rewrap_range_e362(__first, result.__in_),
        __out_: __rewrap_iter_f94b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_379b(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_be3a(__first, __last);
    let result: __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_83afb(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_b02b(__out_first),
        );
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_523b(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_0c71(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ead3(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __out_first: *mut *mut Symbol,
) -> __in_out_result_7536 {
    let range = __unwrap_range_5023(__first, __last);
    let result: __in_out_result_7536 = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Symbol_ptr_Symbol_ptr_0_Symbol_ptr_ptr_Symbol_ptr_ptr_Symbol_ptr_ptr_co_421c7(
            range.first,
            range.second,
            __unwrap_iter_Symbol_ptr_ptr_8a96(__out_first),
        );
    __in_out_result_7536 {
        __in_: __rewrap_range_2266(__first, result.__in_),
        __out_: __rewrap_iter_Symbol_ptr_ptr_3717(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f767(
    __first: *mut GenericKind,
    __last: *mut GenericKind,
    __out_first: *mut GenericKind,
) -> __in_out_result_GenericKind_ptr_GenericKind_ptr {
    let range = __unwrap_range_GenericKind_ptr_GenericKind_ptr(__first, __last);
    let result: __in_out_result_GenericKind_ptr_GenericKind_ptr = rt::zeroed!(__copy_impl)
        .call_GenericKind_GenericKind_0(range.first, range.second, __unwrap_iter_GenericKind_ptr_79cc(__out_first));
    __in_out_result_GenericKind_ptr_GenericKind_ptr {
        __in_: __rewrap_range_GenericKind_ptr_0372(__first, result.__in_),
        __out_: __rewrap_iter_GenericKind_ptr_b41c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_80bc(
    __first: *mut WasmOpcode,
    __last: *mut WasmOpcode,
    __out_first: *mut WasmOpcode,
) -> __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
    let range = __unwrap_range_WasmOpcode_ptr_WasmOpcode_ptr(__first, __last);
    let result: __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr = rt::zeroed!(__copy_impl).call_WasmOpcode_WasmOpcode_0(
        range.first,
        range.second,
        __unwrap_iter_WasmOpcode_ptr_c6f9(__out_first),
    );
    __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
        __in_: __rewrap_range_WasmOpcode_ptr_0925(__first, result.__in_),
        __out_: __rewrap_iter_WasmOpcode_ptr_0b58(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5840(
    __first: *mut WasmValue,
    __last: *mut WasmValue,
    __out_first: *mut WasmValue,
) -> __in_out_result_WasmValue_ptr_WasmValue_ptr {
    let range = __unwrap_range_WasmValue_ptr_WasmValue_ptr(__first, __last);
    let result: __in_out_result_WasmValue_ptr_WasmValue_ptr = rt::zeroed!(__copy_impl).call_WasmValue_WasmValue_0(
        range.first,
        range.second,
        __unwrap_iter_WasmValue_ptr_04f5(__out_first),
    );
    __in_out_result_WasmValue_ptr_WasmValue_ptr {
        __in_: __rewrap_range_WasmValue_ptr_d06a(__first, result.__in_),
        __out_: __rewrap_iter_WasmValue_ptr_55a0(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5b53(
    __first: *const *mut rt::c_void,
    __last: *const *mut rt::c_void,
    __out_first: *mut *mut rt::c_void,
) -> __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
    let range = __unwrap_range_245b(__first, __last);
    let result: __in_out_result_const_void_ptr_ptr_void_ptr_ptr = rt::zeroed!(__copy_impl)
        .call_const_void_ptr_void_ptr_0(range.first, range.second, __unwrap_iter_void_ptr_ptr_ae20(__out_first));
    __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
        __in_: __rewrap_range_9fc3(__first, result.__in_),
        __out_: __rewrap_iter_void_ptr_ptr_c3b9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e4b8(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result_Value_ptr_Value_ptr {
    let range = __unwrap_range_Value_ptr_Value_ptr(__first, __last);
    let result: __in_out_result_Value_ptr_Value_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Value_ptr_Value_ptr_Value_ptr(range.first, range.second, __unwrap_iter_Value_ptr_1916(__out_first));
    __in_out_result_Value_ptr_Value_ptr {
        __in_: __rewrap_range_Value_ptr_Value_ptr_Value_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Value_ptr_2eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a7bb(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __out_first: *mut CopyableAny,
) -> __in_out_result_CopyableAny_ptr_CopyableAny_ptr {
    let range = __unwrap_range_CopyableAny_ptr_CopyableAny_ptr(__first, __last);
    let result: __in_out_result_CopyableAny_ptr_CopyableAny_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_CopyableAny_ptr_82e8(range.first, range.second, __unwrap_iter_CopyableAny_ptr_24dd(__out_first));
    __in_out_result_CopyableAny_ptr_CopyableAny_ptr {
        __in_: __rewrap_range_CopyableAny_ptr_7d4e(__first, result.__in_),
        __out_: __rewrap_iter_CopyableAny_ptr_3754(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5b69(
    __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
    __out_first: *mut DictionaryEntry_string,
) -> __in_out_result_bd83 {
    let range = __unwrap_range_586e(__first, __last);
    let result: __in_out_result_bd83 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ef37(
        range.first,
        range.second,
        __unwrap_iter_0edc(__out_first),
    );
    __in_out_result_bd83 {
        __in_: __rewrap_range_d174(__first, result.__in_),
        __out_: __rewrap_iter_453a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e6c6(
    __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
    __out_first: *mut DictionaryEntry_vector_i32,
) -> __in_out_result_0489 {
    let range = __unwrap_range_3e3d(__first, __last);
    let result: __in_out_result_0489 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_d225(
        range.first,
        range.second,
        __unwrap_iter_5b6a(__out_first),
    );
    __in_out_result_0489 {
        __in_: __rewrap_range_6d77(__first, result.__in_),
        __out_: __rewrap_iter_658a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f429(
    __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
    __out_first: *mut DictionaryEntry_vector_u8,
) -> __in_out_result_5892 {
    let range = __unwrap_range_af2c(__first, __last);
    let result: __in_out_result_5892 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_2bcc(
        range.first,
        range.second,
        __unwrap_iter_d943(__out_first),
    );
    __in_out_result_5892 {
        __in_: __rewrap_range_95f0(__first, result.__in_),
        __out_: __rewrap_iter_a727(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d47d(
    __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
    __out_first: *mut DictionaryEntry_vector_u16,
) -> __in_out_result_bada {
    let range = __unwrap_range_98ec(__first, __last);
    let result: __in_out_result_bada = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_9a64(
        range.first,
        range.second,
        __unwrap_iter_98bc(__out_first),
    );
    __in_out_result_bada {
        __in_: __rewrap_range_8867(__first, result.__in_),
        __out_: __rewrap_iter_40ef(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_24b1(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __out_first: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    let range = __unwrap_range_FuzzTest_ptr_ptr_6b61(__first, __last);
    let result: __in_out_result_FuzzTest_ptr_ptr_ee9f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_FuzzTest_ptr_FuzzTest_ptr_0(range.first, range.second, __unwrap_iter_FuzzTest_ptr_ptr_2ac6(__out_first));
    __in_out_result_FuzzTest_ptr_ptr_ee9f {
        __in_: __rewrap_range_FuzzTest_ptr_ptr_53f5(__first, result.__in_),
        __out_: __rewrap_iter_FuzzTest_ptr_ptr_e491(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_97d7(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __out_first: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    let range = __unwrap_range_Input_ptr_ptr_Input_ptr_ptr(__first, __last);
    let result: __in_out_result_Input_ptr_ptr_Input_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Input_ptr_Input_ptr_0(range.first, range.second, __unwrap_iter_Input_ptr_ptr_eee9(__out_first));
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
        __in_: __rewrap_range_Input_ptr_ptr_dba9(__first, result.__in_),
        __out_: __rewrap_iter_Input_ptr_ptr_1291(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_69b7(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __out_first: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let range = __unwrap_range_Edge_ptr_Edge_ptr(__first, __last);
    let result: __in_out_result_Edge_ptr_Edge_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Edge_Edge_0(range.first, range.second, __unwrap_iter_Edge_ptr_98a1(__out_first));
    __in_out_result_Edge_ptr_Edge_ptr {
        __in_: __rewrap_range_Edge_ptr_Edge_ptr_Edge_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Edge_ptr_0e66(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6cf2(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __out_first: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    let range = __unwrap_range_0e1f(__first, __last);
    let result: __in_out_result_4298 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_State_ptr_ptr_State_ptr_ptr_0(range.first, range.second, __unwrap_iter_37cb(__out_first));
    __in_out_result_4298 {
        __in_: __rewrap_range_3e01(__first, result.__in_),
        __out_: __rewrap_iter_88b3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3425(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __out_first: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    let range = __unwrap_range_Thread_ptr_ptr_Thread_ptr_ptr(__first, __last);
    let result: __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Thread_ptr_Thread_ptr_0(range.first, range.second, __unwrap_iter_Thread_ptr_ptr_d8da(__out_first));
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
        __in_: __rewrap_range_Thread_ptr_ptr_ee10(__first, result.__in_),
        __out_: __rewrap_iter_Thread_ptr_ptr_ecbe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_13c7(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __out_first: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    let range = __unwrap_range_832a(__first, __last);
    let result: __in_out_result_ecd0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_cf54(
        range.first,
        range.second,
        __unwrap_iter_632a(__out_first),
    );
    __in_out_result_ecd0 {
        __in_: __rewrap_range_dabd(__first, result.__in_),
        __out_: __rewrap_iter_61e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3d24(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __out_first: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    let range = __unwrap_range_e7a5(__first, __last);
    let result: __in_out_result_da32 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_eae7(
        range.first,
        range.second,
        __unwrap_iter_6de4(__out_first),
    );
    __in_out_result_da32 {
        __in_: __rewrap_range_3e29(__first, result.__in_),
        __out_: __rewrap_iter_34ec(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d0d8(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __out_first: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    let range = __unwrap_range_876c(__first, __last);
    let result: __in_out_result_bf7f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1ae1(
        range.first,
        range.second,
        __unwrap_iter_34ee(__out_first),
    );
    __in_out_result_bf7f {
        __in_: __rewrap_range_2604(__first, result.__in_),
        __out_: __rewrap_iter_caca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9ab3(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __out_first: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    let range = __unwrap_range_1b0b(__first, __last);
    let result: __in_out_result_63dd = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_3531(
        range.first,
        range.second,
        __unwrap_iter_ceed(__out_first),
    );
    __in_out_result_63dd {
        __in_: __rewrap_range_d47d(__first, result.__in_),
        __out_: __rewrap_iter_7c8d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ad3e(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __out_first: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    let range = __unwrap_range_7591(__first, __last);
    let result: __in_out_result_a857 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_46db(
        range.first,
        range.second,
        __unwrap_iter_8ffc(__out_first),
    );
    __in_out_result_a857 {
        __in_: __rewrap_range_f5ce(__first, result.__in_),
        __out_: __rewrap_iter_f927(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3a8f(
    __first: *mut i16,
    __last: *mut i16,
    __out_first: *mut i16,
) -> __in_out_result_i16_ptr_i16_ptr {
    let range = __unwrap_range_i16_ptr_i16_ptr(__first, __last);
    let result: __in_out_result_i16_ptr_i16_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_i16_i16_0(
        range.first,
        range.second,
        __unwrap_iter_i16_ptr_66f4(__out_first),
    );
    __in_out_result_i16_ptr_i16_ptr {
        __in_: __rewrap_range_i16_ptr_i16_ptr_i16_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i16_ptr_i16_ptr_016d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2053(
    __first: *mut string_view,
    __last: *mut string_view,
    __out_first: *mut string_view,
) -> __in_out_result_string_view_ptr_string_view_ptr {
    let range = __unwrap_range_string_view_ptr_string_view_ptr(__first, __last);
    let result: __in_out_result_string_view_ptr_string_view_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_string_view_string_view_0(range.first, range.second, __unwrap_iter_string_view_ptr_1136(__out_first));
    __in_out_result_string_view_ptr_string_view_ptr {
        __in_: __rewrap_range_string_view_ptr_25c3(__first, result.__in_),
        __out_: __rewrap_iter_string_view_ptr_4283(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2462(
    __first: *mut u16,
    __last: *mut u16,
    __out_first: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let range = __unwrap_range_u16_ptr_u16_ptr(__first, __last);
    let result: __in_out_result_u16_ptr_u16_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_110_48172(
            range.first,
            range.second,
            __unwrap_iter_u16_ptr_e878(__out_first),
        );
    __in_out_result_u16_ptr_u16_ptr {
        __in_: __rewrap_range_u16_ptr_u16_ptr_u16_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1a29(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __out_first: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    let range = __unwrap_range_3521(__first, __last);
    let result: __in_out_result_f209 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_DriverActionSpec_b72a(
        range.first,
        range.second,
        __unwrap_iter_36a3(__out_first),
    );
    __in_out_result_f209 {
        __in_: __rewrap_range_5316(__first, result.__in_),
        __out_: __rewrap_iter_534d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6547(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __out_first: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    let range = __unwrap_range_EdgeSpec_ptr_EdgeSpec_ptr(__first, __last);
    let result: __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_EdgeSpec_EdgeSpec_0(range.first, range.second, __unwrap_iter_EdgeSpec_ptr_e5da(__out_first));
    __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
        __in_: __rewrap_range_EdgeSpec_ptr_56f7(__first, result.__in_),
        __out_: __rewrap_iter_EdgeSpec_ptr_5c75(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8997(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __out_first: *mut SourceModuleSpec,
) -> __in_out_result_b542 {
    let range = __unwrap_range_d3b9(__first, __last);
    let result: __in_out_result_b542 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_a051(
        range.first,
        range.second,
        __unwrap_iter_caca(__out_first),
    );
    __in_out_result_b542 {
        __in_: __rewrap_range_3c24(__first, result.__in_),
        __out_: __rewrap_iter_e43e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c7af(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __out_first: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    let range = __unwrap_range_StmtSpec_ptr_StmtSpec_ptr(__first, __last);
    let result: __in_out_result_StmtSpec_ptr_StmtSpec_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_StmtSpec_StmtSpec_0(range.first, range.second, __unwrap_iter_StmtSpec_ptr_3c72(__out_first));
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
        __in_: __rewrap_range_StmtSpec_ptr_952d(__first, result.__in_),
        __out_: __rewrap_iter_StmtSpec_ptr_e2e1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8726(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __out_first: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    let range = __unwrap_range_4288(__first, __last);
    let result: __in_out_result_9544 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_525c(
        range.first,
        range.second,
        __unwrap_iter_588a(__out_first),
    );
    __in_out_result_9544 {
        __in_: __rewrap_range_91a1(__first, result.__in_),
        __out_: __rewrap_iter_bd70(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8df9(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    let range = __unwrap_range_d5eb(__first, __last);
    let result: __in_out_result_551b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ed0f(
        range.first,
        range.second,
        __unwrap_iter_f071(__out_first),
    );
    __in_out_result_551b {
        __in_: __rewrap_range_34ea(__first, result.__in_),
        __out_: __rewrap_iter_066a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_eff7(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __out_first: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    let range = __unwrap_range_42de(__first, __last);
    let result: __in_out_result_a2c0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_eabe(
        range.first,
        range.second,
        __unwrap_iter_36f0(__out_first),
    );
    __in_out_result_a2c0 {
        __in_: __rewrap_range_8854(__first, result.__in_),
        __out_: __rewrap_iter_e4e6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b6e0(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __out_first: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    let range = __unwrap_range_4182(__first, __last);
    let result: __in_out_result_6c2f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_b40a(
        range.first,
        range.second,
        __unwrap_iter_7310(__out_first),
    );
    __in_out_result_6c2f {
        __in_: __rewrap_range_56bc(__first, result.__in_),
        __out_: __rewrap_iter_f352(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_04d9(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __out_first: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    let range = __unwrap_range_d301(__first, __last);
    let result: __in_out_result_1728 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f95a(
        range.first,
        range.second,
        __unwrap_iter_7d58(__out_first),
    );
    __in_out_result_1728 {
        __in_: __rewrap_range_4446(__first, result.__in_),
        __out_: __rewrap_iter_5ca6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e6be(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __out_first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    let range = __unwrap_range_df7a(__first, __last);
    let result: __in_out_result_62bd = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_b5d9(
        range.first,
        range.second,
        __unwrap_iter_7339(__out_first),
    );
    __in_out_result_62bd {
        __in_: __rewrap_range_a8aa(__first, result.__in_),
        __out_: __rewrap_iter_f08c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8ba6(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __out_first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    let range = __unwrap_range_5bde(__first, __last);
    let result: __in_out_result_60e2 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_59dc(
        range.first,
        range.second,
        __unwrap_iter_5398(__out_first),
    );
    __in_out_result_60e2 {
        __in_: __rewrap_range_8ff4(__first, result.__in_),
        __out_: __rewrap_iter_a01e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5c5f(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __out_first: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    let range = __unwrap_range_5768(__first, __last);
    let result: __in_out_result_d6c7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_f0cf(
        range.first,
        range.second,
        __unwrap_iter_771c(__out_first),
    );
    __in_out_result_d6c7 {
        __in_: __rewrap_range_5466(__first, result.__in_),
        __out_: __rewrap_iter_d1cc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_eae7(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __out_first: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    let range = __unwrap_range_60c3(__first, __last);
    let result: __in_out_result_a59f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ac34(
        range.first,
        range.second,
        __unwrap_iter_a662(__out_first),
    );
    __in_out_result_a59f {
        __in_: __rewrap_range_c544(__first, result.__in_),
        __out_: __rewrap_iter_d7ad(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cf72(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __out_first: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    let range = __unwrap_range_294b(__first, __last);
    let result: __in_out_result_f862 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_c1e1(
        range.first,
        range.second,
        __unwrap_iter_4aa3(__out_first),
    );
    __in_out_result_f862 {
        __in_: __rewrap_range_7e4e(__first, result.__in_),
        __out_: __rewrap_iter_63e6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_779c(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    let range = __unwrap_range_a206(__first, __last);
    let result: __in_out_result_d3f4 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_d911(
        range.first,
        range.second,
        __unwrap_iter_47e6(__out_first),
    );
    __in_out_result_d3f4 {
        __in_: __rewrap_range_9d9a(__first, result.__in_),
        __out_: __rewrap_iter_6d96(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b9d5(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __out_first: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    let range = __unwrap_range_FuzzBinopOp_ptr_FuzzBinopOp_ptr(__first, __last);
    let result: __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_FuzzBinopOp_FuzzBinopOp_0(range.first, range.second, __unwrap_iter_FuzzBinopOp_ptr_a788(__out_first));
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
        __in_: __rewrap_range_FuzzBinopOp_ptr_2af1(__first, result.__in_),
        __out_: __rewrap_iter_FuzzBinopOp_ptr_8827(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ddfc(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __out_first: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    let range = __unwrap_range_FieldType_ptr_FieldType_ptr(__first, __last);
    let result: __in_out_result_FieldType_ptr_FieldType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_FieldType_FieldType_0(range.first, range.second, __unwrap_iter_FieldType_ptr_731e(__out_first));
    __in_out_result_FieldType_ptr_FieldType_ptr {
        __in_: __rewrap_range_FieldType_ptr_5980(__first, result.__in_),
        __out_: __rewrap_iter_FieldType_ptr_c8ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5267(
    __first: *mut Module,
    __last: *mut Module,
    __out_first: *mut Module,
) -> __in_out_result_Module_ptr_Module_ptr {
    let range = __unwrap_range_Module_ptr_Module_ptr(__first, __last);
    let result: __in_out_result_Module_ptr_Module_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Module_ptr_Module_ptr_Module_ptr(range.first, range.second, __unwrap_iter_Module_ptr_ebd7(__out_first));
    __in_out_result_Module_ptr_Module_ptr {
        __in_: __rewrap_range_Module_ptr_Module_ptr_Module_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Module_ptr_fa5d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2ac9(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __out_first: *mut RecursionGroup,
) -> __in_out_result_8e86 {
    let range = __unwrap_range_a429(__first, __last);
    let result: __in_out_result_8e86 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_2611(
        range.first,
        range.second,
        __unwrap_iter_d0eb(__out_first),
    );
    __in_out_result_8e86 {
        __in_: __rewrap_range_c802(__first, result.__in_),
        __out_: __rewrap_iter_6c89(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f0ad(
    __first: *mut SubType,
    __last: *mut SubType,
    __out_first: *mut SubType,
) -> __in_out_result_SubType_ptr_SubType_ptr {
    let range = __unwrap_range_SubType_ptr_SubType_ptr(__first, __last);
    let result: __in_out_result_SubType_ptr_SubType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_SubType_ptr_bcf1(range.first, range.second, __unwrap_iter_SubType_ptr_b029(__out_first));
    __in_out_result_SubType_ptr_SubType_ptr {
        __in_: __rewrap_range_SubType_ptr_93ae(__first, result.__in_),
        __out_: __rewrap_iter_SubType_ptr_4b4b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2443(
    __first: *mut ValType,
    __last: *mut ValType,
    __out_first: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    let range = __unwrap_range_ValType_ptr_ValType_ptr(__first, __last);
    let result: __in_out_result_ValType_ptr_ValType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_ValType_ValType_0(range.first, range.second, __unwrap_iter_ValType_ptr_b4a4(__out_first));
    __in_out_result_ValType_ptr_ValType_ptr {
        __in_: __rewrap_range_ValType_ptr_e935(__first, result.__in_),
        __out_: __rewrap_iter_ValType_ptr_adc3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cc0d(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result_Value_ptr_Value_ptr {
    let range = __unwrap_range_Value_ptr_Value_ptr(__first, __last);
    let result: __in_out_result_Value_ptr_Value_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Value_ptr_Value_ptr_Value_ptr(range.first, range.second, __unwrap_iter_Value_ptr_1916(__out_first));
    __in_out_result_Value_ptr_Value_ptr {
        __in_: __rewrap_range_Value_ptr_Value_ptr_Value_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Value_ptr_2eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2272(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __out_first: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    let range = __unwrap_range_FuzzTest_ptr_ptr_6b61(__first, __last);
    let result: __in_out_result_FuzzTest_ptr_ptr_ee9f = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_FuzzTest_ptr_FuzzTest_ptr_0(range.first, range.second, __unwrap_iter_FuzzTest_ptr_ptr_2ac6(__out_first));
    __in_out_result_FuzzTest_ptr_ptr_ee9f {
        __in_: __rewrap_range_FuzzTest_ptr_ptr_53f5(__first, result.__in_),
        __out_: __rewrap_iter_FuzzTest_ptr_ptr_e491(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_07a9(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __out_first: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    let range = __unwrap_range_Input_ptr_ptr_Input_ptr_ptr(__first, __last);
    let result: __in_out_result_Input_ptr_ptr_Input_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Input_ptr_Input_ptr_0(range.first, range.second, __unwrap_iter_Input_ptr_ptr_eee9(__out_first));
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
        __in_: __rewrap_range_Input_ptr_ptr_dba9(__first, result.__in_),
        __out_: __rewrap_iter_Input_ptr_ptr_1291(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e1d2(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __out_first: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    let range = __unwrap_range_Edge_ptr_Edge_ptr(__first, __last);
    let result: __in_out_result_Edge_ptr_Edge_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Edge_Edge_0(
        range.first,
        range.second,
        __unwrap_iter_Edge_ptr_98a1(__out_first),
    );
    __in_out_result_Edge_ptr_Edge_ptr {
        __in_: __rewrap_range_Edge_ptr_Edge_ptr_Edge_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Edge_ptr_0e66(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_030b(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    __out_first: *mut ASTNode,
) -> __in_out_result_ASTNode_ptr_ASTNode_ptr {
    let range = __unwrap_range_ASTNode_ptr_ASTNode_ptr(__first, __last);
    let result: __in_out_result_ASTNode_ptr_ASTNode_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_ASTNode_ptr_2f02(range.first, range.second, __unwrap_iter_ASTNode_ptr_cce2(__out_first));
    __in_out_result_ASTNode_ptr_ASTNode_ptr {
        __in_: __rewrap_range_ASTNode_ptr_a447(__first, result.__in_),
        __out_: __rewrap_iter_ASTNode_ptr_f805(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b8b8(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __out_first: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    let range = __unwrap_range_0e1f(__first, __last);
    let result: __in_out_result_4298 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_State_ptr_ptr_State_ptr_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_37cb(__out_first),
    );
    __in_out_result_4298 {
        __in_: __rewrap_range_3e01(__first, result.__in_),
        __out_: __rewrap_iter_88b3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fef9(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __out_first: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    let range = __unwrap_range_Thread_ptr_ptr_Thread_ptr_ptr(__first, __last);
    let result: __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Thread_ptr_Thread_ptr_0(range.first, range.second, __unwrap_iter_Thread_ptr_ptr_d8da(__out_first));
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
        __in_: __rewrap_range_Thread_ptr_ptr_ee10(__first, result.__in_),
        __out_: __rewrap_iter_Thread_ptr_ptr_ecbe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_53a9(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __out_first: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    let range = __unwrap_range_832a(__first, __last);
    let result: __in_out_result_ecd0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ef05(
        range.first,
        range.second,
        __unwrap_iter_632a(__out_first),
    );
    __in_out_result_ecd0 {
        __in_: __rewrap_range_dabd(__first, result.__in_),
        __out_: __rewrap_iter_61e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a94c(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __out_first: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    let range = __unwrap_range_e7a5(__first, __last);
    let result: __in_out_result_da32 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_a7e6(
        range.first,
        range.second,
        __unwrap_iter_6de4(__out_first),
    );
    __in_out_result_da32 {
        __in_: __rewrap_range_3e29(__first, result.__in_),
        __out_: __rewrap_iter_34ec(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1e0a(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __out_first: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    let range = __unwrap_range_876c(__first, __last);
    let result: __in_out_result_bf7f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_aedb(
        range.first,
        range.second,
        __unwrap_iter_34ee(__out_first),
    );
    __in_out_result_bf7f {
        __in_: __rewrap_range_2604(__first, result.__in_),
        __out_: __rewrap_iter_caca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b824(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __out_first: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    let range = __unwrap_range_1b0b(__first, __last);
    let result: __in_out_result_63dd = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_6e2d(
        range.first,
        range.second,
        __unwrap_iter_ceed(__out_first),
    );
    __in_out_result_63dd {
        __in_: __rewrap_range_d47d(__first, result.__in_),
        __out_: __rewrap_iter_7c8d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8a2f(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __out_first: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    let range = __unwrap_range_7591(__first, __last);
    let result: __in_out_result_a857 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b2c9(
        range.first,
        range.second,
        __unwrap_iter_8ffc(__out_first),
    );
    __in_out_result_a857 {
        __in_: __rewrap_range_f5ce(__first, result.__in_),
        __out_: __rewrap_iter_f927(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6236(
    __first: *mut pair_usize_i32,
    __last: *mut pair_usize_i32,
    __out_first: __wrap_iter_pair_usize_i32_ptr,
) -> __in_out_result_d22a {
    let range = __unwrap_range_3d7a(__first, __last);
    let result: __in_out_result_2420 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_c4ff(
        range.first,
        range.second,
        __unwrap_iter_9630(__out_first),
    );
    __in_out_result_d22a {
        __in_: __rewrap_range_57a8(__first, result.__in_),
        __out_: __rewrap_iter_9771(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7b17(
    __first: reverse_iterator_pair_usize_i32_ptr,
    __last: reverse_iterator_pair_usize_i32_ptr,
    __out_first: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
) -> __in_out_result_8c18 {
    let range = __unwrap_range_9a36(__first, __last);
    let result: __in_out_result_8c18 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_bc94(
        range.first,
        range.second,
        __unwrap_iter_d66c(__out_first),
    );
    __in_out_result_8c18 {
        __in_: __rewrap_range_f105(__first, result.__in_),
        __out_: __rewrap_iter_4821(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6983(
    __first: *mut u8,
    __last: *mut u8,
    __out_first: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    let range = __unwrap_range_u8_ptr_u8_ptr(__first, __last);
    let result: __in_out_result_u8_ptr_u8_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_u8_u8_0(
        range.first,
        range.second,
        __unwrap_iter_u8_ptr_6b9a(__out_first),
    );
    __in_out_result_u8_ptr_u8_ptr {
        __in_: __rewrap_range_u8_ptr_u8_ptr_u8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f274(
    __first: *mut u16,
    __last: *mut u16,
    __out_first: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let range = __unwrap_range_u16_ptr_u16_ptr(__first, __last);
    let result: __in_out_result_u16_ptr_u16_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_u16_u16_0(
        range.first,
        range.second,
        __unwrap_iter_u16_ptr_e878(__out_first),
    );
    __in_out_result_u16_ptr_u16_ptr {
        __in_: __rewrap_range_u16_ptr_u16_ptr_u16_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9995(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __out_first: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    let range = __unwrap_range_3521(__first, __last);
    let result: __in_out_result_f209 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_DriverActionSpec_f76b(
        range.first,
        range.second,
        __unwrap_iter_36a3(__out_first),
    );
    __in_out_result_f209 {
        __in_: __rewrap_range_5316(__first, result.__in_),
        __out_: __rewrap_iter_534d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f227(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __out_first: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    let range = __unwrap_range_EdgeSpec_ptr_EdgeSpec_ptr(__first, __last);
    let result: __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_EdgeSpec_EdgeSpec_0(range.first, range.second, __unwrap_iter_EdgeSpec_ptr_e5da(__out_first));
    __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
        __in_: __rewrap_range_EdgeSpec_ptr_56f7(__first, result.__in_),
        __out_: __rewrap_iter_EdgeSpec_ptr_5c75(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b16a(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __out_first: *mut SourceModuleSpec,
) -> __in_out_result_b542 {
    let range = __unwrap_range_d3b9(__first, __last);
    let result: __in_out_result_b542 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_d062(
        range.first,
        range.second,
        __unwrap_iter_caca(__out_first),
    );
    __in_out_result_b542 {
        __in_: __rewrap_range_3c24(__first, result.__in_),
        __out_: __rewrap_iter_e43e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_64db(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __out_first: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    let range = __unwrap_range_StmtSpec_ptr_StmtSpec_ptr(__first, __last);
    let result: __in_out_result_StmtSpec_ptr_StmtSpec_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_StmtSpec_StmtSpec_0(range.first, range.second, __unwrap_iter_StmtSpec_ptr_3c72(__out_first));
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
        __in_: __rewrap_range_StmtSpec_ptr_952d(__first, result.__in_),
        __out_: __rewrap_iter_StmtSpec_ptr_e2e1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b648(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __out_first: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    let range = __unwrap_range_4288(__first, __last);
    let result: __in_out_result_9544 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_72b4(
        range.first,
        range.second,
        __unwrap_iter_588a(__out_first),
    );
    __in_out_result_9544 {
        __in_: __rewrap_range_91a1(__first, result.__in_),
        __out_: __rewrap_iter_bd70(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8609(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    let range = __unwrap_range_d5eb(__first, __last);
    let result: __in_out_result_551b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f8d6(
        range.first,
        range.second,
        __unwrap_iter_f071(__out_first),
    );
    __in_out_result_551b {
        __in_: __rewrap_range_34ea(__first, result.__in_),
        __out_: __rewrap_iter_066a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8c44(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __out_first: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    let range = __unwrap_range_4182(__first, __last);
    let result: __in_out_result_6c2f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_7a53(
        range.first,
        range.second,
        __unwrap_iter_7310(__out_first),
    );
    __in_out_result_6c2f {
        __in_: __rewrap_range_56bc(__first, result.__in_),
        __out_: __rewrap_iter_f352(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0c0e(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __out_first: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    let range = __unwrap_range_d301(__first, __last);
    let result: __in_out_result_1728 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8d61(
        range.first,
        range.second,
        __unwrap_iter_7d58(__out_first),
    );
    __in_out_result_1728 {
        __in_: __rewrap_range_4446(__first, result.__in_),
        __out_: __rewrap_iter_5ca6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8680(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __out_first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    let range = __unwrap_range_df7a(__first, __last);
    let result: __in_out_result_62bd = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_4c84(
        range.first,
        range.second,
        __unwrap_iter_7339(__out_first),
    );
    __in_out_result_62bd {
        __in_: __rewrap_range_a8aa(__first, result.__in_),
        __out_: __rewrap_iter_f08c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a367(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __out_first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    let range = __unwrap_range_5bde(__first, __last);
    let result: __in_out_result_60e2 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_d28e(
        range.first,
        range.second,
        __unwrap_iter_5398(__out_first),
    );
    __in_out_result_60e2 {
        __in_: __rewrap_range_8ff4(__first, result.__in_),
        __out_: __rewrap_iter_a01e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_15d7(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __out_first: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    let range = __unwrap_range_5768(__first, __last);
    let result: __in_out_result_d6c7 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_ed11(
        range.first,
        range.second,
        __unwrap_iter_771c(__out_first),
    );
    __in_out_result_d6c7 {
        __in_: __rewrap_range_5466(__first, result.__in_),
        __out_: __rewrap_iter_d1cc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a42f(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __out_first: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    let range = __unwrap_range_60c3(__first, __last);
    let result: __in_out_result_a59f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b7ee(
        range.first,
        range.second,
        __unwrap_iter_a662(__out_first),
    );
    __in_out_result_a59f {
        __in_: __rewrap_range_c544(__first, result.__in_),
        __out_: __rewrap_iter_d7ad(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_efec(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __out_first: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    let range = __unwrap_range_294b(__first, __last);
    let result: __in_out_result_f862 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_7d99(
        range.first,
        range.second,
        __unwrap_iter_4aa3(__out_first),
    );
    __in_out_result_f862 {
        __in_: __rewrap_range_7e4e(__first, result.__in_),
        __out_: __rewrap_iter_63e6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6d2b(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    let range = __unwrap_range_a206(__first, __last);
    let result: __in_out_result_d3f4 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_4907(
        range.first,
        range.second,
        __unwrap_iter_47e6(__out_first),
    );
    __in_out_result_d3f4 {
        __in_: __rewrap_range_9d9a(__first, result.__in_),
        __out_: __rewrap_iter_6d96(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cfca(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __out_first: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    let range = __unwrap_range_FuzzBinopOp_ptr_FuzzBinopOp_ptr(__first, __last);
    let result: __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_FuzzBinopOp_FuzzBinopOp_0(range.first, range.second, __unwrap_iter_FuzzBinopOp_ptr_a788(__out_first));
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
        __in_: __rewrap_range_FuzzBinopOp_ptr_2af1(__first, result.__in_),
        __out_: __rewrap_iter_FuzzBinopOp_ptr_8827(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d9ca(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __out_first: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    let range = __unwrap_range_FieldType_ptr_FieldType_ptr(__first, __last);
    let result: __in_out_result_FieldType_ptr_FieldType_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_FieldType_FieldType_0(range.first, range.second, __unwrap_iter_FieldType_ptr_731e(__out_first));
    __in_out_result_FieldType_ptr_FieldType_ptr {
        __in_: __rewrap_range_FieldType_ptr_5980(__first, result.__in_),
        __out_: __rewrap_iter_FieldType_ptr_c8ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b9c8(
    __first: *mut Module,
    __last: *mut Module,
    __out_first: *mut Module,
) -> __in_out_result_Module_ptr_Module_ptr {
    let range = __unwrap_range_Module_ptr_Module_ptr(__first, __last);
    let result: __in_out_result_Module_ptr_Module_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Module_ptr_Module_ptr_Module_ptr(range.first, range.second, __unwrap_iter_Module_ptr_ebd7(__out_first));
    __in_out_result_Module_ptr_Module_ptr {
        __in_: __rewrap_range_Module_ptr_Module_ptr_Module_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Module_ptr_fa5d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cc66(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __out_first: *mut RecursionGroup,
) -> __in_out_result_8e86 {
    let range = __unwrap_range_a429(__first, __last);
    let result: __in_out_result_8e86 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e3dd(
        range.first,
        range.second,
        __unwrap_iter_d0eb(__out_first),
    );
    __in_out_result_8e86 {
        __in_: __rewrap_range_c802(__first, result.__in_),
        __out_: __rewrap_iter_6c89(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_32a2(
    __first: *mut SubType,
    __last: *mut SubType,
    __out_first: *mut SubType,
) -> __in_out_result_SubType_ptr_SubType_ptr {
    let range = __unwrap_range_SubType_ptr_SubType_ptr(__first, __last);
    let result: __in_out_result_SubType_ptr_SubType_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_SubType_ptr_2188(range.first, range.second, __unwrap_iter_SubType_ptr_b029(__out_first));
    __in_out_result_SubType_ptr_SubType_ptr {
        __in_: __rewrap_range_SubType_ptr_93ae(__first, result.__in_),
        __out_: __rewrap_iter_SubType_ptr_4b4b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8cf4(
    __first: *mut ValType,
    __last: *mut ValType,
    __out_first: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    let range = __unwrap_range_ValType_ptr_ValType_ptr(__first, __last);
    let result: __in_out_result_ValType_ptr_ValType_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_ValType_ValType_0(range.first, range.second, __unwrap_iter_ValType_ptr_b4a4(__out_first));
    __in_out_result_ValType_ptr_ValType_ptr {
        __in_: __rewrap_range_ValType_ptr_e935(__first, result.__in_),
        __out_: __rewrap_iter_ValType_ptr_adc3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a456(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __out_first: *mut *mut rt::c_void,
) -> __in_out_result_void_ptr_ptr_void_ptr_ptr {
    let range = __unwrap_range_void_ptr_ptr_void_ptr_ptr(__first, __last);
    let result: __in_out_result_void_ptr_ptr_void_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_void_ptr_void_ptr_0(range.first, range.second, __unwrap_iter_void_ptr_ptr_ae20(__out_first));
    __in_out_result_void_ptr_ptr_void_ptr_ptr {
        __in_: __rewrap_range_void_ptr_ptr_a70b(__first, result.__in_),
        __out_: __rewrap_iter_void_ptr_ptr_c3b9(__out_first, result.__out_),
    }
}
