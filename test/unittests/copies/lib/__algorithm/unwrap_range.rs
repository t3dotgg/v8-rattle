//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::lib::__vector::vector::vector_string;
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
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_f84f, __rewrap_iter_string_view_ptr_4283, __rewrap_iter_u16_ptr_u16_ptr_246f, __unwrap_iter_1c2c,
    __unwrap_iter_6208, __unwrap_iter_const_bool_ptr_d6a9, __unwrap_iter_f92a, __unwrap_iter_i16_ptr_66f4,
    __unwrap_iter_string_view_ptr_1136, __unwrap_iter_u16_ptr_e878,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_ValueType_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_f64_ptr, __wrap_iter_i32_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    pair_a33b, pair_c5df, pair_const_i32_ptr_const_i32_ptr, pair_f64_ptr_f64_ptr, pair_i32_ptr_i32_ptr, pair_usize_i32,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::{Handle_FixedArray, Handle_JSArray};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::copies::lib::__utility::pair::pair_8f2c;
use crate::src::torque::earley_parser::Symbol;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__utility::pair::pair_const_path_ptr_const_path_ptr;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0026, __rewrap_iter_04a9, __rewrap_iter_05e7, __rewrap_iter_05f3, __rewrap_iter_066a,
    __rewrap_iter_1128, __rewrap_iter_122c, __rewrap_iter_127d, __rewrap_iter_13ef, __rewrap_iter_1d2b,
    __rewrap_iter_1dab, __rewrap_iter_268e, __rewrap_iter_2cb6, __rewrap_iter_3166, __rewrap_iter_32d6,
    __rewrap_iter_34ec, __rewrap_iter_3762, __rewrap_iter_393f, __rewrap_iter_40ef, __rewrap_iter_418c,
    __rewrap_iter_453a, __rewrap_iter_4780, __rewrap_iter_4814, __rewrap_iter_4b06, __rewrap_iter_4e5c,
    __rewrap_iter_534d, __rewrap_iter_5662, __rewrap_iter_57ba, __rewrap_iter_5868, __rewrap_iter_594a,
    __rewrap_iter_5ca6, __rewrap_iter_5f74, __rewrap_iter_61e3, __rewrap_iter_6365, __rewrap_iter_63e6,
    __rewrap_iter_658a, __rewrap_iter_65a7, __rewrap_iter_6648, __rewrap_iter_6bfe, __rewrap_iter_6c89,
    __rewrap_iter_6d96, __rewrap_iter_7033, __rewrap_iter_718e, __rewrap_iter_73c5, __rewrap_iter_74d3,
    __rewrap_iter_75b0, __rewrap_iter_7642, __rewrap_iter_76f1, __rewrap_iter_787c, __rewrap_iter_7c8d,
    __rewrap_iter_7eb1, __rewrap_iter_82b0, __rewrap_iter_84a7, __rewrap_iter_863c, __rewrap_iter_87b6,
    __rewrap_iter_88b3, __rewrap_iter_8a0e, __rewrap_iter_8a99, __rewrap_iter_8b84, __rewrap_iter_8e77,
    __rewrap_iter_8fec, __rewrap_iter_91ca, __rewrap_iter_91f4, __rewrap_iter_9246, __rewrap_iter_94d3,
    __rewrap_iter_9570, __rewrap_iter_98b8, __rewrap_iter_9d36, __rewrap_iter_9f32, __rewrap_iter_9f33,
    __rewrap_iter_9f4b, __rewrap_iter_ASTNode_ptr_f805, __rewrap_iter_CopyableAny_ptr_3754,
    __rewrap_iter_EdgeSpec_ptr_5c75, __rewrap_iter_Edge_ptr_0e66, __rewrap_iter_FieldType_ptr_c8ce,
    __rewrap_iter_FuzzBinopOp_ptr_8827, __rewrap_iter_FuzzTest_ptr_ptr_e491, __rewrap_iter_GenericKind_ptr_b41c,
    __rewrap_iter_IndexValue_ptr_9dcc, __rewrap_iter_IndexValue_ptr_c4d4, __rewrap_iter_Input_ptr_ptr_1291,
    __rewrap_iter_Module_ptr_fa5d, __rewrap_iter_StmtSpec_ptr_e2e1, __rewrap_iter_SubType_ptr_4b4b,
    __rewrap_iter_Thread_ptr_ptr_ecbe, __rewrap_iter_ValType_ptr_adc3, __rewrap_iter_Value_ptr_2eb3,
    __rewrap_iter_WasmOpcode_ptr_0b58, __rewrap_iter_WasmValue_ptr_55a0, __rewrap_iter_a01e, __rewrap_iter_a238,
    __rewrap_iter_a727, __rewrap_iter_a914, __rewrap_iter_b059, __rewrap_iter_b664, __rewrap_iter_b9d6,
    __rewrap_iter_ba86, __rewrap_iter_baf0, __rewrap_iter_bbb3, __rewrap_iter_bc6d, __rewrap_iter_bd70,
    __rewrap_iter_bfe1, __rewrap_iter_c03d, __rewrap_iter_c0c9, __rewrap_iter_c1ae, __rewrap_iter_c249,
    __rewrap_iter_c27d, __rewrap_iter_c393, __rewrap_iter_c62b, __rewrap_iter_caca, __rewrap_iter_cb89,
    __rewrap_iter_cdac, __rewrap_iter_cebe, __rewrap_iter_const_Chunk_ptr_9ffc, __rewrap_iter_const_Edge_ptr_60b2,
    __rewrap_iter_const_Flag_ptr_1b20, __rewrap_iter_const_OpKind_ptr_2e9c, __rewrap_iter_const_Value_ptr_4124,
    __rewrap_iter_const_bool_ptr_84e1, __rewrap_iter_const_i16_ptr_1c38, __rewrap_iter_const_i8_ptr_cbaf,
    __rewrap_iter_d1cc, __rewrap_iter_d43c, __rewrap_iter_d7ad, __rewrap_iter_dd75, __rewrap_iter_ddb3,
    __rewrap_iter_df19, __rewrap_iter_e1d0, __rewrap_iter_e306, __rewrap_iter_e36f, __rewrap_iter_e43e,
    __rewrap_iter_e49a, __rewrap_iter_e4e6, __rewrap_iter_e503, __rewrap_iter_e84b, __rewrap_iter_ea0e,
    __rewrap_iter_eb22, __rewrap_iter_ebba, __rewrap_iter_ee2d, __rewrap_iter_f08c, __rewrap_iter_f352,
    __rewrap_iter_f927, __rewrap_iter_f9d4, __rewrap_iter_ff10, __rewrap_iter_ff36, __rewrap_iter_ffcb,
    __rewrap_iter_i16_ptr_i16_ptr_016d, __rewrap_iter_void_ptr_ptr_c3b9, __unwrap_iter_009c, __unwrap_iter_01c2,
    __unwrap_iter_028e, __unwrap_iter_038b, __unwrap_iter_0463, __unwrap_iter_049d, __unwrap_iter_04eb,
    __unwrap_iter_0867, __unwrap_iter_08ec, __unwrap_iter_0a53, __unwrap_iter_0b16, __unwrap_iter_0b4d,
    __unwrap_iter_0bac, __unwrap_iter_0bf5, __unwrap_iter_0cb0, __unwrap_iter_0ccd, __unwrap_iter_0d09,
    __unwrap_iter_0e41, __unwrap_iter_0edc, __unwrap_iter_0efe, __unwrap_iter_1023, __unwrap_iter_125d,
    __unwrap_iter_1445, __unwrap_iter_151a, __unwrap_iter_1569, __unwrap_iter_1840, __unwrap_iter_18ac,
    __unwrap_iter_19cc, __unwrap_iter_1bcc, __unwrap_iter_1f20, __unwrap_iter_229c, __unwrap_iter_2300,
    __unwrap_iter_254b, __unwrap_iter_27d7, __unwrap_iter_2914, __unwrap_iter_2978, __unwrap_iter_2a52,
    __unwrap_iter_2d45, __unwrap_iter_2df3, __unwrap_iter_2fe2, __unwrap_iter_3021, __unwrap_iter_3215,
    __unwrap_iter_3223, __unwrap_iter_34ee, __unwrap_iter_3578, __unwrap_iter_3653, __unwrap_iter_36a3,
    __unwrap_iter_36f0, __unwrap_iter_37cb, __unwrap_iter_3810, __unwrap_iter_38e6, __unwrap_iter_3c48,
    __unwrap_iter_3c9f, __unwrap_iter_3e99, __unwrap_iter_40a4, __unwrap_iter_4100, __unwrap_iter_413f,
    __unwrap_iter_415f, __unwrap_iter_42f5, __unwrap_iter_44f4, __unwrap_iter_44f9, __unwrap_iter_45a1,
    __unwrap_iter_45ba, __unwrap_iter_47e6, __unwrap_iter_4842, __unwrap_iter_495f, __unwrap_iter_4961,
    __unwrap_iter_49cc, __unwrap_iter_4a49, __unwrap_iter_4aa3, __unwrap_iter_4ac5, __unwrap_iter_4c36,
    __unwrap_iter_4d30, __unwrap_iter_4dec, __unwrap_iter_4e3d, __unwrap_iter_4ec6, __unwrap_iter_4f10,
    __unwrap_iter_5037, __unwrap_iter_5157, __unwrap_iter_51da, __unwrap_iter_536d, __unwrap_iter_5398,
    __unwrap_iter_540b, __unwrap_iter_5556, __unwrap_iter_5810, __unwrap_iter_5825, __unwrap_iter_5866,
    __unwrap_iter_588a, __unwrap_iter_59dd, __unwrap_iter_5b6a, __unwrap_iter_5c99, __unwrap_iter_5d42,
    __unwrap_iter_5d7f, __unwrap_iter_5da1, __unwrap_iter_5e88, __unwrap_iter_60a3, __unwrap_iter_6180,
    __unwrap_iter_620e, __unwrap_iter_632a, __unwrap_iter_64f3, __unwrap_iter_6586, __unwrap_iter_6887,
    __unwrap_iter_68fe, __unwrap_iter_690d, __unwrap_iter_6918, __unwrap_iter_6a5c, __unwrap_iter_6a87,
    __unwrap_iter_6b73, __unwrap_iter_6da0, __unwrap_iter_6de4, __unwrap_iter_6df2, __unwrap_iter_6f1f,
    __unwrap_iter_6f48, __unwrap_iter_70a2, __unwrap_iter_71ca, __unwrap_iter_71d8, __unwrap_iter_7310,
    __unwrap_iter_7339, __unwrap_iter_7407, __unwrap_iter_75fd, __unwrap_iter_771c, __unwrap_iter_78e9,
    __unwrap_iter_79a7, __unwrap_iter_7cde, __unwrap_iter_7cfa, __unwrap_iter_7d0d, __unwrap_iter_7d44,
    __unwrap_iter_7d58, __unwrap_iter_7e29, __unwrap_iter_7fa3, __unwrap_iter_80e9, __unwrap_iter_8396,
    __unwrap_iter_8406, __unwrap_iter_87c8, __unwrap_iter_88ae, __unwrap_iter_894f, __unwrap_iter_8a2a,
    __unwrap_iter_8ab9, __unwrap_iter_8ffc, __unwrap_iter_91ee, __unwrap_iter_932e, __unwrap_iter_95ed,
    __unwrap_iter_9662, __unwrap_iter_98bc, __unwrap_iter_98c0, __unwrap_iter_99b5, __unwrap_iter_99be,
    __unwrap_iter_9ae1, __unwrap_iter_9af4, __unwrap_iter_ASTNode_ptr_cce2, __unwrap_iter_CopyableAny_ptr_24dd,
    __unwrap_iter_EdgeSpec_ptr_e5da, __unwrap_iter_Edge_ptr_98a1, __unwrap_iter_FieldType_ptr_731e,
    __unwrap_iter_FuzzBinopOp_ptr_a788, __unwrap_iter_FuzzTest_ptr_ptr_2ac6, __unwrap_iter_GenericKind_ptr_79cc,
    __unwrap_iter_IndexValue_ptr_a7a1, __unwrap_iter_IndexValue_ptr_e040, __unwrap_iter_Input_ptr_ptr_eee9,
    __unwrap_iter_Iterator__293d, __unwrap_iter_Module_ptr_ebd7, __unwrap_iter_StmtSpec_ptr_3c72,
    __unwrap_iter_SubType_ptr_b029, __unwrap_iter_Thread_ptr_ptr_d8da, __unwrap_iter_ValType_ptr_b4a4,
    __unwrap_iter_Value_ptr_1916, __unwrap_iter_WasmOpcode_ptr_c6f9, __unwrap_iter_WasmValue_ptr_04f5,
    __unwrap_iter_a209, __unwrap_iter_a276, __unwrap_iter_a4cc, __unwrap_iter_a636,
    __unwrap_iter_a636___wrap_iter_WasmValue_ptr, __unwrap_iter_a662, __unwrap_iter_a8f1, __unwrap_iter_a9b5,
    __unwrap_iter_abbf, __unwrap_iter_ade4, __unwrap_iter_ae0f, __unwrap_iter_aef1, __unwrap_iter_b4c9,
    __unwrap_iter_b533, __unwrap_iter_b5c2, __unwrap_iter_b5c7, __unwrap_iter_b99c, __unwrap_iter_bb41,
    __unwrap_iter_bd11, __unwrap_iter_be53, __unwrap_iter_bf8f, __unwrap_iter_c07d, __unwrap_iter_c0f3,
    __unwrap_iter_c105, __unwrap_iter_c150, __unwrap_iter_c158, __unwrap_iter_c15e, __unwrap_iter_c261,
    __unwrap_iter_c2fa, __unwrap_iter_c518, __unwrap_iter_c6f9, __unwrap_iter_c858, __unwrap_iter_c85b,
    __unwrap_iter_c991, __unwrap_iter_ca26, __unwrap_iter_caca, __unwrap_iter_cad4, __unwrap_iter_cae5,
    __unwrap_iter_cbef, __unwrap_iter_cce8, __unwrap_iter_ceed, __unwrap_iter_const_Chunk_ptr_01bb,
    __unwrap_iter_const_Edge_ptr_883b, __unwrap_iter_const_Flag_ptr_c40a, __unwrap_iter_const_OpKind_ptr_4950,
    __unwrap_iter_const_State_ptr_794f, __unwrap_iter_const_Value_ptr_31d4, __unwrap_iter_const_Value_ptr_ebb4,
    __unwrap_iter_const_i16_ptr_83eb, __unwrap_iter_const_i8_ptr_0d33, __unwrap_iter_d0ce, __unwrap_iter_d0eb,
    __unwrap_iter_d2df, __unwrap_iter_d3c2, __unwrap_iter_d5e7, __unwrap_iter_d61f, __unwrap_iter_d665,
    __unwrap_iter_d6d2, __unwrap_iter_d88e, __unwrap_iter_d8e4, __unwrap_iter_d943, __unwrap_iter_db69,
    __unwrap_iter_db9d, __unwrap_iter_de1d, __unwrap_iter_de65, __unwrap_iter_e0f7, __unwrap_iter_e2ee,
    __unwrap_iter_e514, __unwrap_iter_e69b, __unwrap_iter_e8bf, __unwrap_iter_eabd, __unwrap_iter_eafc,
    __unwrap_iter_eba0, __unwrap_iter_ecb5, __unwrap_iter_ed30, __unwrap_iter_f071, __unwrap_iter_f109,
    __unwrap_iter_f122, __unwrap_iter_f1bc, __unwrap_iter_f234, __unwrap_iter_f4d0, __unwrap_iter_f528,
    __unwrap_iter_f548, __unwrap_iter_f759, __unwrap_iter_f872, __unwrap_iter_f9f7, __unwrap_iter_fac0,
    __unwrap_iter_fb53, __unwrap_iter_fbfa, __unwrap_iter_fc7e, __unwrap_iter_fcb7, __unwrap_iter_fe46,
    __unwrap_iter_fe5b, __unwrap_iter_ff74, __unwrap_iter_fff0, __unwrap_iter_iterator_0075,
    __unwrap_iter_iterator_5934, __unwrap_iter_iterator_67c1, __unwrap_iter_iterator_7a9d, __unwrap_iter_iterator_ad75,
    __unwrap_iter_iterator_dbbc, __unwrap_iter_iterator_e28d, __unwrap_iter_void_ptr_ptr_ae20,
};
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::reverse_iterator_pair_usize_i32_ptr;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr,
    __wrap_iter_GenericKind_ptr, __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_NonTrivial_i32_ptr,
    __wrap_iter_WasmOpcode_ptr, __wrap_iter_WasmValue_ptr, __wrap_iter_const_AddressType_ptr,
    __wrap_iter_const_CompileType_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_FlagAndName_ptr, __wrap_iter_const_FunctionId_ptr,
    __wrap_iter_const_MachineType_ptr, __wrap_iter_const_SharedFlag_ptr, __wrap_iter_const_TrapHandlerStyle_ptr,
    __wrap_iter_const_ValType_ptr, __wrap_iter_const_WriteBarrierKind_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_const_path_ptr, __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6, __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169,
    __Cr_pair_const_Value_ptr_const_Value_ptr_13d62, __Cr_pair_const_Value_ptr_const_Value_ptr_44621,
    __Cr_pair_iterator_iterator_22bc0, __Cr_pair_iterator_iterator_42e88, __Cr_pair_iterator_iterator_4ef03,
    __Cr_pair_iterator_iterator_820f3, __Cr_pair_iterator_iterator_a4628, __Cr_pair_iterator_iterator_ae5c7,
    __Cr_pair_iterator_iterator_f18ce, pair_011c, pair_0152, pair_0268, pair_02d1, pair_031c, pair_03ab, pair_047b,
    pair_054d, pair_0559, pair_0565, pair_07fa, pair_09f0, pair_0a43, pair_0c0d, pair_0d6c, pair_0ef1, pair_0efc,
    pair_0f44, pair_1066, pair_11be, pair_12d1, pair_1781, pair_1789, pair_1c5f, pair_22bc, pair_248d, pair_24b0,
    pair_24db, pair_2650, pair_27a2, pair_29db, pair_2ae1, pair_2b0d, pair_2f0d, pair_2fa9, pair_31c9, pair_3273,
    pair_32a6, pair_3431, pair_3479, pair_35ef, pair_394c, pair_3bd7, pair_3e38, pair_3e7f, pair_40e6, pair_4133,
    pair_4177, pair_4215, pair_426e, pair_44bc, pair_4998, pair_4b5e, pair_4bbf, pair_4e19, pair_53b7, pair_543b,
    pair_559b, pair_559d, pair_5717, pair_581e, pair_5a80, pair_5aed, pair_5b60, pair_5c1f, pair_5e63, pair_5f12,
    pair_5f55, pair_5f73, pair_5fbb, pair_6020, pair_62fb, pair_6313, pair_635f, pair_649c, pair_6893, pair_6a65,
    pair_6c9b, pair_6d69, pair_6e40, pair_7185, pair_733c, pair_7535, pair_75c5, pair_7610, pair_7701, pair_7793,
    pair_7a4b, pair_7bf1, pair_7d7a, pair_7e07, pair_7e6b, pair_801c, pair_825f, pair_8272, pair_830f, pair_8310,
    pair_8369, pair_8436, pair_8532, pair_859a, pair_862c, pair_8785, pair_8887, pair_893b, pair_8961, pair_8ab4,
    pair_8b7c, pair_8e02, pair_8fdb, pair_90ce, pair_9340, pair_9474, pair_9609, pair_9670, pair_9900, pair_996e,
    pair_99cc, pair_99d3, pair_9dd7, pair_9ef5, pair_9fb8, pair_9fd5, pair_ASTNode_ptr_ASTNode_ptr,
    pair_CopyableAny_ptr_CopyableAny_ptr, pair_EdgeSpec_ptr_EdgeSpec_ptr, pair_Edge_ptr_Edge_ptr,
    pair_FieldType_ptr_FieldType_ptr, pair_FuzzBinopOp_ptr_FuzzBinopOp_ptr, pair_FuzzTest_ptr_ptr_e633,
    pair_GenericKind_ptr_GenericKind_ptr, pair_Input_ptr_ptr_Input_ptr_ptr, pair_Iterator__Iterator_,
    pair_Module_ptr_Module_ptr, pair_StmtSpec_ptr_StmtSpec_ptr, pair_SubType_ptr_SubType_ptr,
    pair_Thread_ptr_ptr_Thread_ptr_ptr, pair_ValType_ptr_ValType_ptr, pair_Value_ptr_Value_ptr,
    pair_WasmOpcode_ptr_WasmOpcode_ptr, pair_WasmValue_ptr_WasmValue_ptr, pair_a0fd, pair_a128, pair_a1ac, pair_a1e7,
    pair_a4af, pair_a50c, pair_a559, pair_a87c, pair_a8a0, pair_a90b, pair_acfc, pair_aea0, pair_af27, pair_b0d2,
    pair_b44c, pair_b459, pair_b536, pair_b58f, pair_b5a5, pair_b5fd, pair_b690, pair_ba0e, pair_ba38, pair_bac2,
    pair_bc1a, pair_bc7d, pair_bf23, pair_c1e0, pair_c2d3, pair_c2e2, pair_c416, pair_c465, pair_c79b, pair_c841,
    pair_c866, pair_c94a, pair_c97d, pair_c9d5, pair_ca0c, pair_ca3b, pair_cdce, pair_cefb,
    pair_const_Chunk_ptr_const_Chunk_ptr, pair_const_Edge_ptr_const_Edge_ptr, pair_const_Flag_ptr_const_Flag_ptr,
    pair_const_OpKind_ptr_ef14, pair_const_State_ptr_const_State_ptr, pair_const_UseCounterFeature_i32,
    pair_const_bool_ptr_const_bool_ptr, pair_const_i16_ptr_const_i16_ptr, pair_const_i8_ptr_const_i8_ptr, pair_d0f1,
    pair_d273, pair_d409, pair_d40d, pair_d53f, pair_d553, pair_d620, pair_d62f, pair_d7c1, pair_d8d1, pair_d9b1,
    pair_db5d, pair_db98, pair_dc10, pair_e0f7, pair_e143, pair_e400, pair_e403, pair_e47c, pair_e519, pair_e707,
    pair_e70d, pair_e729, pair_e84f, pair_eafd, pair_ec61, pair_f11b, pair_f27b, pair_f2aa, pair_f31a, pair_f4b8,
    pair_f64_usize, pair_f801, pair_f825, pair_f99f, pair_f9ca, pair_f9f1, pair_fa0c, pair_fa0f, pair_fc5a, pair_fd2d,
    pair_fe0d, pair_fe42, pair_fed0, pair_feda, pair_i16_ptr_i16_ptr, pair_raw_view_ptr_raw_view_ptr,
    pair_string_ByteSize, pair_string_view_ptr_string_view_ptr, pair_u16_ptr_u16_ptr, pair_vector_i32_vector_i32,
    pair_void_ptr_ptr_void_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Edge;
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny,
    tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string, tuple_string_CopyableAny,
    tuple_string_string, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54_iterator, raw_hash_set_939e_iterator, raw_hash_set_9456_iterator,
    raw_hash_set_FlatHashSetPolicy_u16_iterator, raw_hash_set_FlatHashSetPolicy_u32_iterator,
    raw_hash_set_FlatHashSetPolicy_u8_iterator, raw_hash_set_ea0c_iterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_Node_ptr;
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[inline]
pub unsafe fn __unwrap_range_Value_ptr_Value_ptr(__first: *mut Value, __last: *mut Value) -> pair_Value_ptr_Value_ptr {
    pair_Value_ptr_Value_ptr::new_Value_ptr_Value_ptr_0(
        __unwrap_iter_Value_ptr_1916(__first),
        __unwrap_iter_Value_ptr_1916(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_e098d(
    __first: raw_hash_set_2a54_iterator,
    __last: raw_hash_set_2a54_iterator,
) -> __Cr_pair_iterator_iterator_ae5c7 {
    __Cr_pair_iterator_iterator_ae5c7::new_iterator_iterator_0(
        __unwrap_iter_iterator_0075(__first),
        __unwrap_iter_iterator_0075(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_7daea(
    __first: raw_hash_set_9456_iterator,
    __last: raw_hash_set_9456_iterator,
) -> __Cr_pair_iterator_iterator_22bc0 {
    __Cr_pair_iterator_iterator_22bc0::new_iterator_iterator_0(
        __unwrap_iter_iterator_ad75(__first),
        __unwrap_iter_iterator_ad75(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_72a3e(
    __first: raw_hash_set_939e_iterator,
    __last: raw_hash_set_939e_iterator,
) -> __Cr_pair_iterator_iterator_4ef03 {
    __Cr_pair_iterator_iterator_4ef03::new_iterator_iterator_0(
        __unwrap_iter_iterator_5934(__first),
        __unwrap_iter_iterator_5934(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_858f9(
    __first: raw_hash_set_ea0c_iterator,
    __last: raw_hash_set_ea0c_iterator,
) -> __Cr_pair_iterator_iterator_820f3 {
    __Cr_pair_iterator_iterator_820f3::new_iterator_iterator_0(
        __unwrap_iter_iterator_e28d(__first),
        __unwrap_iter_iterator_e28d(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_f03a5(
    __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> __Cr_pair_iterator_iterator_42e88 {
    __Cr_pair_iterator_iterator_42e88::new_iterator_iterator_0(
        __unwrap_iter_iterator_dbbc(__first),
        __unwrap_iter_iterator_dbbc(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_79dd5(
    __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> __Cr_pair_iterator_iterator_a4628 {
    __Cr_pair_iterator_iterator_a4628::new_iterator_iterator_0(
        __unwrap_iter_iterator_7a9d(__first),
        __unwrap_iter_iterator_7a9d(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_834a9(
    __first: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> __Cr_pair_iterator_iterator_f18ce {
    __Cr_pair_iterator_iterator_f18ce::new_iterator_iterator_0(
        __unwrap_iter_iterator_67c1(__first),
        __unwrap_iter_iterator_67c1(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_0aac(
    __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> pair_4b5e {
    pair_4b5e::new_5e41(__unwrap_iter_6918(__first), __unwrap_iter_6918(__last))
}

#[inline]
pub unsafe fn __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_61723(
    __first: *const Value,
    __last: *const Value,
) -> __Cr_pair_const_Value_ptr_const_Value_ptr_44621 {
    __Cr_pair_const_Value_ptr_const_Value_ptr_44621::new_const_Value_ptr_24fd(
        __unwrap_iter_const_Value_ptr_ebb4(__first),
        __unwrap_iter_const_Value_ptr_ebb4(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_79e9(
    __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> pair_cefb {
    pair_cefb::new_ed65(__unwrap_iter_4100(__first), __unwrap_iter_4100(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ba74(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> pair_fc5a {
    pair_fc5a::new_c3f7(__unwrap_iter_c158(__first), __unwrap_iter_c158(__last))
}

#[inline]
pub unsafe fn __unwrap_range_563f(
    __first: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __last: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> pair_0a43 {
    pair_0a43::new_5750(__unwrap_iter_7fa3(__first), __unwrap_iter_7fa3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_28f7(
    __first: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __last: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> pair_75c5 {
    pair_75c5::new_0d0c(__unwrap_iter_eafc(__first), __unwrap_iter_eafc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2dfa(
    __first: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __last: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> pair_f27b {
    pair_f27b::new_84ae(__unwrap_iter_5556(__first), __unwrap_iter_5556(__last))
}

#[inline]
pub unsafe fn __unwrap_range_037a(
    __first: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __last: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> pair_aea0 {
    pair_aea0::new_01d4(__unwrap_iter_71d8(__first), __unwrap_iter_71d8(__last))
}

#[inline]
pub unsafe fn __unwrap_range_56ff(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> pair_4177 {
    pair_4177::new_8f91(__unwrap_iter_19cc(__first), __unwrap_iter_19cc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_bool_ptr_const_bool_ptr(
    __first: *const bool,
    __last: *const bool,
) -> pair_const_bool_ptr_const_bool_ptr {
    pair_const_bool_ptr_const_bool_ptr::new_const_bool_ptr_const_bool_ptr_0(
        __unwrap_iter_const_bool_ptr_d6a9(__first),
        __unwrap_iter_const_bool_ptr_d6a9(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_d018(__first: *const CustomSpaceIndex, __last: *const CustomSpaceIndex) -> pair_3431 {
    pair_3431::new_6d87(__unwrap_iter_9af4(__first), __unwrap_iter_9af4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5556(__first: *const CopyableAny, __last: *const CopyableAny) -> pair_559d {
    pair_559d::new_79bb(__unwrap_iter_e8bf(__first), __unwrap_iter_e8bf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d72c(
    __first: *const DictionaryEntry_string,
    __last: *const DictionaryEntry_string,
) -> pair_9670 {
    pair_9670::new_9708(__unwrap_iter_2978(__first), __unwrap_iter_2978(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c360(
    __first: *const DictionaryEntry_vector_i32,
    __last: *const DictionaryEntry_vector_i32,
) -> pair_f4b8 {
    pair_f4b8::new_e9b8(__unwrap_iter_038b(__first), __unwrap_iter_038b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_34d2(
    __first: *const DictionaryEntry_vector_u8,
    __last: *const DictionaryEntry_vector_u8,
) -> pair_a87c {
    pair_a87c::new_dd7c(__unwrap_iter_0d09(__first), __unwrap_iter_0d09(__last))
}

#[inline]
pub unsafe fn __unwrap_range_94a7(
    __first: *const DictionaryEntry_vector_u16,
    __last: *const DictionaryEntry_vector_u16,
) -> pair_8785 {
    pair_8785::new_ca94(__unwrap_iter_d88e(__first), __unwrap_iter_d88e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7a42(
    __first: *const ElementOfImplCorpusType,
    __last: *const ElementOfImplCorpusType,
) -> pair_07fa {
    pair_07fa::new_6147(__unwrap_iter_fbfa(__first), __unwrap_iter_fbfa(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_Edge_ptr_const_Edge_ptr(
    __first: *const RegexpDFA_Edge,
    __last: *const RegexpDFA_Edge,
) -> pair_const_Edge_ptr_const_Edge_ptr {
    pair_const_Edge_ptr_const_Edge_ptr::new_const_Edge_ptr_const_Edge_ptr_0(
        __unwrap_iter_const_Edge_ptr_883b(__first),
        __unwrap_iter_const_Edge_ptr_883b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_State_ptr_const_State_ptr(
    __first: *const RegexpDFA_State,
    __last: *const RegexpDFA_State,
) -> pair_const_State_ptr_const_State_ptr {
    pair_const_State_ptr_const_State_ptr::new_const_State_ptr_492b(
        __unwrap_iter_const_State_ptr_794f(__first),
        __unwrap_iter_const_State_ptr_794f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_a270(
    __first: *const RegexpDFA_State_StateTransition,
    __last: *const RegexpDFA_State_StateTransition,
) -> pair_3e7f {
    pair_3e7f::new_b55a(__unwrap_iter_c2fa(__first), __unwrap_iter_c2fa(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a6c6(__first: *const ASTNode, __last: *const ASTNode) -> pair_02d1 {
    pair_02d1::new_0916(__unwrap_iter_e2ee(__first), __unwrap_iter_e2ee(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0f78(__first: *const IRObject, __last: *const IRObject) -> pair_3273 {
    pair_3273::new_d3d4(__unwrap_iter_68fe(__first), __unwrap_iter_68fe(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_i16_ptr_const_i16_ptr(
    __first: *const i16,
    __last: *const i16,
) -> pair_const_i16_ptr_const_i16_ptr {
    pair_const_i16_ptr_const_i16_ptr::new_const_i16_ptr_const_i16_ptr_0(
        __unwrap_iter_const_i16_ptr_83eb(__first),
        __unwrap_iter_const_i16_ptr_83eb(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_i8_ptr_const_i8_ptr(
    __first: *const i8,
    __last: *const i8,
) -> pair_const_i8_ptr_const_i8_ptr {
    pair_const_i8_ptr_const_i8_ptr::new_const_i8_ptr_const_i8_ptr_0(
        __unwrap_iter_const_i8_ptr_0d33(__first),
        __unwrap_iter_const_i8_ptr_0d33(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_fc50(__first: *const array_f64_8, __last: *const array_f64_8) -> pair_0268 {
    pair_0268::new_6035(__unwrap_iter_f1bc(__first), __unwrap_iter_f1bc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0aa5(__first: *const array_f32_16, __last: *const array_f32_16) -> pair_bc7d {
    pair_bc7d::new_2228(__unwrap_iter_5037(__first), __unwrap_iter_5037(__last))
}

#[inline]
pub unsafe fn __unwrap_range_be21(__first: *const array_f32_8, __last: *const array_f32_8) -> pair_8fdb {
    pair_8fdb::new_c08d(__unwrap_iter_6f1f(__first), __unwrap_iter_6f1f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_90be(__first: *const array_i32_4, __last: *const array_i32_4) -> pair_03ab {
    pair_03ab::new_ded3(__unwrap_iter_c07d(__first), __unwrap_iter_c07d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1786(__first: *const array_i16_16, __last: *const array_i16_16) -> pair_8887 {
    pair_8887::new_97a2(__unwrap_iter_9ae1(__first), __unwrap_iter_9ae1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_57f6(__first: *const array_i8_32, __last: *const array_i8_32) -> pair_6a65 {
    pair_6a65::new_403d(__unwrap_iter_a8f1(__first), __unwrap_iter_a8f1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_495b(__first: *const array_u8_16, __last: *const array_u8_16) -> pair_6893 {
    pair_6893::new_47f8(__unwrap_iter_0e41(__first), __unwrap_iter_0e41(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2607(__first: *const array_u8_32, __last: *const array_u8_32) -> pair_e707 {
    pair_e707::new_af7a(__unwrap_iter_ed30(__first), __unwrap_iter_ed30(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c549(__first: *const array_usize_12, __last: *const array_usize_12) -> pair_b459 {
    pair_b459::new_b0d3(__unwrap_iter_1bcc(__first), __unwrap_iter_1bcc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_adb6(__first: *const array_usize_4, __last: *const array_usize_4) -> pair_7a4b {
    pair_7a4b::new_1df8(__unwrap_iter_fb53(__first), __unwrap_iter_fb53(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e3d5(__first: *const array_usize_8, __last: *const array_usize_8) -> pair_0c0d {
    pair_0c0d::new_186a(__unwrap_iter_3810(__first), __unwrap_iter_3810(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2a62(__first: *const array_u16_16, __last: *const array_u16_16) -> pair_feda {
    pair_feda::new_1e7d(__unwrap_iter_4ec6(__first), __unwrap_iter_4ec6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_070e(__first: *const list_CopyableAny, __last: *const list_CopyableAny) -> pair_99d3 {
    pair_99d3::new_c183(__unwrap_iter_4dec(__first), __unwrap_iter_4dec(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5553(
    __first: *const list_ElementOfImplCorpusType,
    __last: *const list_ElementOfImplCorpusType,
) -> pair_9dd7 {
    pair_9dd7::new_8de6(__unwrap_iter_d8e4(__first), __unwrap_iter_d8e4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_048a(__first: *const list_i32, __last: *const list_i32) -> pair_c94a {
    pair_c94a::new_9978(__unwrap_iter_44f9(__first), __unwrap_iter_44f9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a8b6(__first: *const list_tuple_i8, __last: *const list_tuple_i8) -> pair_a50c {
    pair_a50c::new_422d(__unwrap_iter_ae0f(__first), __unwrap_iter_ae0f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5098(__first: *const list_db77, __last: *const list_db77) -> pair_5f12 {
    pair_5f12::new_9ea4(__unwrap_iter_6b73(__first), __unwrap_iter_6b73(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0a7d(
    __first: *const list_tuple_ElementOfImplCorpusType_u8,
    __last: *const list_tuple_ElementOfImplCorpusType_u8,
) -> pair_7610 {
    pair_7610::new_d240(__unwrap_iter_ff74(__first), __unwrap_iter_ff74(__last))
}

#[inline]
pub unsafe fn __unwrap_range_931e(__first: *const list_6dd3, __last: *const list_6dd3) -> pair_fd2d {
    pair_fd2d::new_74d1(__unwrap_iter_2300(__first), __unwrap_iter_2300(__last))
}

#[inline]
pub unsafe fn __unwrap_range_60cf(
    __first: *const list_tuple_string_CopyableAny,
    __last: *const list_tuple_string_CopyableAny,
) -> pair_99cc {
    pair_99cc::new_76c3(__unwrap_iter_932e(__first), __unwrap_iter_932e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6b14(__first: *const list_ff33, __last: *const list_ff33) -> pair_c2d3 {
    pair_c2d3::new_14fd(__unwrap_iter_b533(__first), __unwrap_iter_b533(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d386(__first: *const list_98dd, __last: *const list_98dd) -> pair_8961 {
    pair_8961::new_eef7(__unwrap_iter_c0f3(__first), __unwrap_iter_c0f3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4910(__first: *const list_c7b7, __last: *const list_c7b7) -> pair_40e6 {
    pair_40e6::new_7484(__unwrap_iter_a209(__first), __unwrap_iter_a209(__last))
}

#[inline]
pub unsafe fn __unwrap_range_bad4(__first: *const list_c801, __last: *const list_c801) -> pair_bac2 {
    pair_bac2::new_ec10(__unwrap_iter_4f10(__first), __unwrap_iter_4f10(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c998(
    __first: *const list_tuple_u8_ElementOfImplCorpusType,
    __last: *const list_tuple_u8_ElementOfImplCorpusType,
) -> pair_8b7c {
    pair_8b7c::new_b97f(__unwrap_iter_95ed(__first), __unwrap_iter_95ed(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5982(__first: *const list_24c3, __last: *const list_24c3) -> pair_7701 {
    pair_7701::new_7db4(__unwrap_iter_fac0(__first), __unwrap_iter_fac0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_298a(
    __first: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
    __last: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
) -> pair_5a80 {
    pair_5a80::new_0632(__unwrap_iter_6a87(__first), __unwrap_iter_6a87(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7f2e(
    __first: *const pair_const_UseCounterFeature_i32,
    __last: *const pair_const_UseCounterFeature_i32,
) -> pair_7e07 {
    pair_7e07::new_8098(__unwrap_iter_8396(__first), __unwrap_iter_8396(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f5c6(__first: *const pair_f64_usize, __last: *const pair_f64_usize) -> pair_6c9b {
    pair_6c9b::new_f974(__unwrap_iter_6a5c(__first), __unwrap_iter_6a5c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1410(__first: *const pair_string_usize, __last: *const pair_string_usize) -> pair_d9b1 {
    pair_d9b1::new_1335(__unwrap_iter_7d0d(__first), __unwrap_iter_7d0d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8f92(
    __first: *const pair_string_ByteSize,
    __last: *const pair_string_ByteSize,
) -> pair_a4af {
    pair_a4af::new_4d59(__unwrap_iter_d61f(__first), __unwrap_iter_d61f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cef3(
    __first: *const pair_vector_i32_vector_i32,
    __last: *const pair_vector_i32_vector_i32,
) -> pair_11be {
    pair_11be::new_835c(__unwrap_iter_cad4(__first), __unwrap_iter_cad4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a7d1(__first: *const pair_3bd7, __last: *const pair_3bd7) -> pair_9474 {
    pair_9474::new_e21b(__unwrap_iter_894f(__first), __unwrap_iter_894f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6624(__first: *const tuple_bool, __last: *const tuple_bool) -> pair_f9ca {
    pair_f9ca::new_7c76(__unwrap_iter_0867(__first), __unwrap_iter_0867(__last))
}

#[inline]
pub unsafe fn __unwrap_range_23d4(__first: *const tuple_i8, __last: *const tuple_i8) -> pair_a1e7 {
    pair_a1e7::new_863e(__unwrap_iter_f528(__first), __unwrap_iter_f528(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5fed(
    __first: *const tuple_const_i8_ptr_i32,
    __last: *const tuple_const_i8_ptr_i32,
) -> pair_8310 {
    pair_8310::new_21a9(__unwrap_iter_2a52(__first), __unwrap_iter_2a52(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a65c(__first: *const tuple_f64, __last: *const tuple_f64) -> pair_9fd5 {
    pair_9fd5::new_fa76(__unwrap_iter_1840(__first), __unwrap_iter_1840(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8ed3(
    __first: *const tuple_CopyableAny_7dda,
    __last: *const tuple_CopyableAny_7dda,
) -> pair_f99f {
    pair_f99f::new_40cb(__unwrap_iter_eba0(__first), __unwrap_iter_eba0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f322(
    __first: *const tuple_CopyableAny_aefe,
    __last: *const tuple_CopyableAny_aefe,
) -> pair_e400 {
    pair_e400::new_599b(__unwrap_iter_7cde(__first), __unwrap_iter_7cde(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6ea9(
    __first: *const tuple_CopyableAny_CopyableAny,
    __last: *const tuple_CopyableAny_CopyableAny,
) -> pair_cdce {
    pair_cdce::new_cf6b(__unwrap_iter_db69(__first), __unwrap_iter_db69(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9f7c(__first: *const tuple_CopyableAny, __last: *const tuple_CopyableAny) -> pair_0f44 {
    pair_0f44::new_f8b6(__unwrap_iter_99be(__first), __unwrap_iter_99be(__last))
}

#[inline]
pub unsafe fn __unwrap_range_db5b(__first: *const tuple_b38f, __last: *const tuple_b38f) -> pair_e0f7 {
    pair_e0f7::new_abd5(__unwrap_iter_d5e7(__first), __unwrap_iter_d5e7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_290b(__first: *const tuple_1705, __last: *const tuple_1705) -> pair_a8a0 {
    pair_a8a0::new_0e97(__unwrap_iter_1f20(__first), __unwrap_iter_1f20(__last))
}

#[inline]
pub unsafe fn __unwrap_range_299d(__first: *const tuple_c20e, __last: *const tuple_c20e) -> pair_31c9 {
    pair_31c9::new_1a8f(__unwrap_iter_18ac(__first), __unwrap_iter_18ac(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a421(__first: *const tuple_5abf, __last: *const tuple_5abf) -> pair_24db {
    pair_24db::new_68b7(__unwrap_iter_a9b5(__first), __unwrap_iter_a9b5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7985(__first: *const tuple_8723, __last: *const tuple_8723) -> pair_c416 {
    pair_c416::new_a1af(__unwrap_iter_7407(__first), __unwrap_iter_7407(__last))
}

#[inline]
pub unsafe fn __unwrap_range_30a7(__first: *const tuple_59c5, __last: *const tuple_59c5) -> pair_c866 {
    pair_c866::new_c813(__unwrap_iter_a276(__first), __unwrap_iter_a276(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0aa6(__first: *const tuple_cefd, __last: *const tuple_cefd) -> pair_ba38 {
    pair_ba38::new_2d45(__unwrap_iter_49cc(__first), __unwrap_iter_49cc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c6cf(__first: *const tuple_225c, __last: *const tuple_225c) -> pair_dc10 {
    pair_dc10::new_9d21(__unwrap_iter_c105(__first), __unwrap_iter_c105(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0c2d(__first: *const tuple_292b, __last: *const tuple_292b) -> pair_733c {
    pair_733c::new_b147(__unwrap_iter_f759(__first), __unwrap_iter_f759(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1249(
    __first: *const tuple_ElementOfImplCorpusType_u8,
    __last: *const tuple_ElementOfImplCorpusType_u8,
) -> pair_d7c1 {
    pair_d7c1::new_59b1(__unwrap_iter_4d30(__first), __unwrap_iter_4d30(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3263(
    __first: *const tuple_ElementOfImplCorpusType,
    __last: *const tuple_ElementOfImplCorpusType,
) -> pair_24b0 {
    pair_24b0::new_0ddb(__unwrap_iter_5810(__first), __unwrap_iter_5810(__last))
}

#[inline]
pub unsafe fn __unwrap_range_af6e(
    __first: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __last: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> pair_394c {
    pair_394c::new_fb89(__unwrap_iter_6887(__first), __unwrap_iter_6887(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cae4(
    __first: *const tuple_i32_i32_tuple_i32,
    __last: *const tuple_i32_i32_tuple_i32,
) -> pair_d62f {
    pair_d62f::new_ccde(__unwrap_iter_495f(__first), __unwrap_iter_495f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5db9(
    __first: *const tuple_i32_i32_vector_u8_bool,
    __last: *const tuple_i32_i32_vector_u8_bool,
) -> pair_5717 {
    pair_5717::new_ab73(__unwrap_iter_009c(__first), __unwrap_iter_009c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f8b3(
    __first: *const tuple_i32_i32_vector_u8,
    __last: *const tuple_i32_i32_vector_u8,
) -> pair_b0d2 {
    pair_b0d2::new_7932(__unwrap_iter_3c9f(__first), __unwrap_iter_3c9f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_29e6(__first: *const tuple_i32, __last: *const tuple_i32) -> pair_c841 {
    pair_c841::new_1600(__unwrap_iter_99b5(__first), __unwrap_iter_99b5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_642d(__first: *const tuple_array_i32_4, __last: *const tuple_array_i32_4) -> pair_d0f1 {
    pair_d0f1::new_ab8c(__unwrap_iter_0cb0(__first), __unwrap_iter_0cb0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9f8a(
    __first: *const tuple_list_CopyableAny,
    __last: *const tuple_list_CopyableAny,
) -> pair_0efc {
    pair_0efc::new_238a(__unwrap_iter_abbf(__first), __unwrap_iter_abbf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9c33(
    __first: *const tuple_list_i32_list_i32,
    __last: *const tuple_list_i32_list_i32,
) -> pair_e729 {
    pair_e729::new_1610(__unwrap_iter_04eb(__first), __unwrap_iter_04eb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b29c(__first: *const tuple_fff1, __last: *const tuple_fff1) -> pair_fe0d {
    pair_fe0d::new_52f2(__unwrap_iter_4a49(__first), __unwrap_iter_4a49(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9d94(
    __first: *const tuple_list_tuple_string_CopyableAny,
    __last: *const tuple_list_tuple_string_CopyableAny,
) -> pair_7185 {
    pair_7185::new_e365(__unwrap_iter_98c0(__first), __unwrap_iter_98c0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f067(__first: *const tuple_4b37, __last: *const tuple_4b37) -> pair_c9d5 {
    pair_c9d5::new_f6a6(__unwrap_iter_e69b(__first), __unwrap_iter_e69b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_bc16(__first: *const tuple_7018, __last: *const tuple_7018) -> pair_b5fd {
    pair_b5fd::new_dc0e(__unwrap_iter_b99c(__first), __unwrap_iter_b99c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4d1a(__first: *const tuple_a178, __last: *const tuple_a178) -> pair_f825 {
    pair_f825::new_f112(__unwrap_iter_4842(__first), __unwrap_iter_4842(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6504(__first: *const tuple_5bd2, __last: *const tuple_5bd2) -> pair_0ef1 {
    pair_0ef1::new_fa2c(__unwrap_iter_f548(__first), __unwrap_iter_f548(__last))
}

#[inline]
pub unsafe fn __unwrap_range_df66(__first: *const tuple_44cc, __last: *const tuple_44cc) -> pair_eafd {
    pair_eafd::new_df35(__unwrap_iter_415f(__first), __unwrap_iter_415f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3af6(
    __first: *const tuple_string_CopyableAny,
    __last: *const tuple_string_CopyableAny,
) -> pair_d620 {
    pair_d620::new_9207(__unwrap_iter_f4d0(__first), __unwrap_iter_f4d0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a27b(
    __first: *const tuple_string_string,
    __last: *const tuple_string_string,
) -> pair_db5d {
    pair_db5d::new_1aa8(__unwrap_iter_f872(__first), __unwrap_iter_f872(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6b14_tuple_string_ptr(
    __first: *const tuple_string,
    __last: *const tuple_string,
) -> pair_5f55 {
    pair_5f55::new_1d68(__unwrap_iter_3e99(__first), __unwrap_iter_3e99(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d0fd(__first: *const tuple_8356, __last: *const tuple_8356) -> pair_8ab4 {
    pair_8ab4::new_b5cb(__unwrap_iter_4c36(__first), __unwrap_iter_4c36(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fd96(
    __first: *const tuple_tuple_CopyableAny,
    __last: *const tuple_tuple_CopyableAny,
) -> pair_09f0 {
    pair_09f0::new_a437(__unwrap_iter_536d(__first), __unwrap_iter_536d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_96e3(
    __first: *const tuple_tuple_ElementOfImplCorpusType,
    __last: *const tuple_tuple_ElementOfImplCorpusType,
) -> pair_426e {
    pair_426e::new_b66f(__unwrap_iter_ca26(__first), __unwrap_iter_ca26(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0186(__first: *const tuple_59d1, __last: *const tuple_59d1) -> pair_5f73 {
    pair_5f73::new_10d2(__unwrap_iter_c150(__first), __unwrap_iter_c150(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7795(__first: *const tuple_07ea, __last: *const tuple_07ea) -> pair_a128 {
    pair_a128::new_a4e2(__unwrap_iter_4961(__first), __unwrap_iter_4961(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c509(__first: *const tuple_e895, __last: *const tuple_e895) -> pair_4215 {
    pair_4215::new_77d2(__unwrap_iter_6586(__first), __unwrap_iter_6586(__last))
}

#[inline]
pub unsafe fn __unwrap_range_faf6(__first: *const tuple_7caf, __last: *const tuple_7caf) -> pair_c97d {
    pair_c97d::new_9ac6(__unwrap_iter_0a53(__first), __unwrap_iter_0a53(__last))
}

#[inline]
pub unsafe fn __unwrap_range_272d(__first: *const tuple_8365, __last: *const tuple_8365) -> pair_e84f {
    pair_e84f::new_54a3(__unwrap_iter_4ac5(__first), __unwrap_iter_4ac5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ce4c(__first: *const tuple_d73d, __last: *const tuple_d73d) -> pair_5b60 {
    pair_5b60::new_fcd6(__unwrap_iter_cae5(__first), __unwrap_iter_cae5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2405(__first: *const tuple_f893, __last: *const tuple_f893) -> pair_d553 {
    pair_d553::new_81b2(__unwrap_iter_60a3(__first), __unwrap_iter_60a3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ed12(
    __first: *const tuple_variant_Flag_Flag,
    __last: *const tuple_variant_Flag_Flag,
) -> pair_a1ac {
    pair_a1ac::new_7a8e(__unwrap_iter_229c(__first), __unwrap_iter_229c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_127b(
    __first: *const tuple_vector_i32_i32,
    __last: *const tuple_vector_i32_i32,
) -> pair_22bc {
    pair_22bc::new_b466(__unwrap_iter_f109(__first), __unwrap_iter_f109(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6a0b(
    __first: *const tuple_u8_ElementOfImplCorpusType,
    __last: *const tuple_u8_ElementOfImplCorpusType,
) -> pair_8436 {
    pair_8436::new_106c(__unwrap_iter_0ccd(__first), __unwrap_iter_0ccd(__last))
}

#[inline]
pub unsafe fn __unwrap_range_725b(__first: *const tuple_u32, __last: *const tuple_u32) -> pair_0152 {
    pair_0152::new_cf85(__unwrap_iter_049d(__first), __unwrap_iter_049d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b0bf(
    __first: *const variant_i8_ElementOfImplCorpusType,
    __last: *const variant_i8_ElementOfImplCorpusType,
) -> pair_2f0d {
    pair_2f0d::new_0ecc(__unwrap_iter_bb41(__first), __unwrap_iter_bb41(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6baf(
    __first: *const variant_CopyableAny_dc04,
    __last: *const variant_CopyableAny_dc04,
) -> pair_559b {
    pair_559b::new_9fa5(__unwrap_iter_64f3(__first), __unwrap_iter_64f3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3709(
    __first: *const variant_CopyableAny_f486,
    __last: *const variant_CopyableAny_f486,
) -> pair_054d {
    pair_054d::new_a6c1(__unwrap_iter_1023(__first), __unwrap_iter_1023(__last))
}

#[inline]
pub unsafe fn __unwrap_range_646b(__first: *const variant_ede0, __last: *const variant_ede0) -> pair_3e38 {
    pair_3e38::new_96c5(__unwrap_iter_87c8(__first), __unwrap_iter_87c8(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0433(
    __first: *const variant_ElementOfImplCorpusType_i32,
    __last: *const variant_ElementOfImplCorpusType_i32,
) -> pair_f31a {
    pair_f31a::new_7e0b(__unwrap_iter_3215(__first), __unwrap_iter_3215(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d6fd(__first: *const variant_d3fa, __last: *const variant_d3fa) -> pair_2ae1 {
    pair_2ae1::new_c967(__unwrap_iter_2df3(__first), __unwrap_iter_2df3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_167f(__first: *const variant_e1d0, __last: *const variant_e1d0) -> pair_b58f {
    pair_b58f::new_3f12(__unwrap_iter_0b16(__first), __unwrap_iter_0b16(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b203(
    __first: *const variant_ElementOfImplCorpusType_u32,
    __last: *const variant_ElementOfImplCorpusType_u32,
) -> pair_6d69 {
    pair_6d69::new_6022(__unwrap_iter_de1d(__first), __unwrap_iter_de1d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_95f3(__first: *const variant_09ab, __last: *const variant_09ab) -> pair_29db {
    pair_29db::new_3d15(__unwrap_iter_45ba(__first), __unwrap_iter_45ba(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a49d(__first: *const variant_00fe, __last: *const variant_00fe) -> pair_3479 {
    pair_3479::new_7c48(__unwrap_iter_f234(__first), __unwrap_iter_f234(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c56b(__first: *const variant_37e9, __last: *const variant_37e9) -> pair_12d1 {
    pair_12d1::new_648e(__unwrap_iter_6f48(__first), __unwrap_iter_6f48(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8940(__first: *const variant_1f78, __last: *const variant_1f78) -> pair_031c {
    pair_031c::new_744d(__unwrap_iter_0bac(__first), __unwrap_iter_0bac(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c093(__first: *const variant_Flag_Flag, __last: *const variant_Flag_Flag) -> pair_825f {
    pair_825f::new_45b9(__unwrap_iter_d665(__first), __unwrap_iter_d665(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ce76(__first: *const vector_Edge, __last: *const vector_Edge) -> pair_248d {
    pair_248d::new_cede(__unwrap_iter_79a7(__first), __unwrap_iter_79a7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_58f0(__first: *const vector_i32, __last: *const vector_i32) -> pair_ca0c {
    pair_ca0c::new_1c22(__unwrap_iter_3578(__first), __unwrap_iter_3578(__last))
}

#[inline]
pub unsafe fn __unwrap_range_853d(__first: *const vector_string, __last: *const vector_string) -> pair_d273 {
    pair_d273::new_bd8c(__unwrap_iter_51da(__first), __unwrap_iter_51da(__last))
}

#[inline]
pub unsafe fn __unwrap_range_310e(__first: *const Matcher_Node_ptr, __last: *const Matcher_Node_ptr) -> pair_862c {
    pair_862c::new_5c60(__unwrap_iter_d3c2(__first), __unwrap_iter_d3c2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_41f0(__first: *const DefaultExportKind, __last: *const DefaultExportKind) -> pair_f801 {
    pair_f801::new_4f30(__unwrap_iter_2914(__first), __unwrap_iter_2914(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0078(__first: *const DriverActionKind, __last: *const DriverActionKind) -> pair_8272 {
    pair_8272::new_0df4(__unwrap_iter_5c99(__first), __unwrap_iter_5c99(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cfba(__first: *const EdgeKind, __last: *const EdgeKind) -> pair_35ef {
    pair_35ef::new_4f15(__unwrap_iter_fff0(__first), __unwrap_iter_fff0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_OpKind_ptr_7301(
    __first: *const OpKind,
    __last: *const OpKind,
) -> pair_const_OpKind_ptr_ef14 {
    pair_const_OpKind_ptr_ef14::new_const_OpKind_ptr_aaab(
        __unwrap_iter_const_OpKind_ptr_4950(__first),
        __unwrap_iter_const_OpKind_ptr_4950(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_99e6(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
) -> pair_5fbb {
    pair_5fbb::new_c74a(__unwrap_iter_91ee(__first), __unwrap_iter_91ee(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9082(__first: *const ThenSettleKind, __last: *const ThenSettleKind) -> pair_0565 {
    pair_0565::new_3c19(__unwrap_iter_0b4d(__first), __unwrap_iter_0b4d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2072(__first: *const WrapperKind, __last: *const WrapperKind) -> pair_44bc {
    pair_44bc::new_6ac1(__unwrap_iter_fcb7(__first), __unwrap_iter_fcb7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fe4a(__first: *const Local_String_, __last: *const Local_String_) -> pair_a90b {
    pair_a90b::new_92d3(__unwrap_iter_88ae(__first), __unwrap_iter_88ae(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_Chunk_ptr_const_Chunk_ptr(
    __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> pair_const_Chunk_ptr_const_Chunk_ptr {
    pair_const_Chunk_ptr_const_Chunk_ptr::new_const_Chunk_ptr_5dda(
        __unwrap_iter_const_Chunk_ptr_01bb(__first),
        __unwrap_iter_const_Chunk_ptr_01bb(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_5cfb(__first: *const NonTrivial_i32, __last: *const NonTrivial_i32) -> pair_c79b {
    pair_c79b::new_b292(__unwrap_iter_028e(__first), __unwrap_iter_028e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d16f(__first: *const SharedFlag, __last: *const SharedFlag) -> pair_8e02 {
    pair_8e02::new_d800(__unwrap_iter_5d42(__first), __unwrap_iter_5d42(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6b31(
    __first: *const ScopeIterator_ScopeType,
    __last: *const ScopeIterator_ScopeType,
) -> pair_ca3b {
    pair_ca3b::new_be46(__unwrap_iter_a636(__first), __unwrap_iter_a636(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0a89(
    __first: *const InnerPointerResolutionTest_ObjectRequest,
    __last: *const InnerPointerResolutionTest_ObjectRequest,
) -> pair_d409 {
    pair_d409::new_d991(__unwrap_iter_c6f9(__first), __unwrap_iter_c6f9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_75e3(__first: *const SnapshotScopeId, __last: *const SnapshotScopeId) -> pair_b5a5 {
    pair_b5a5::new_6149(__unwrap_iter_5157(__first), __unwrap_iter_5157(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f017(__first: *const FlagAndName, __last: *const FlagAndName) -> pair_859a {
    pair_859a::new_2870(__unwrap_iter_7e29(__first), __unwrap_iter_7e29(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a604(__first: *const Handle_JSArray, __last: *const Handle_JSArray) -> pair_d53f {
    pair_d53f::new_0fcb(__unwrap_iter_ade4(__first), __unwrap_iter_ade4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0af6(
    __first: *const MicrotaskQueueTestConfig,
    __last: *const MicrotaskQueueTestConfig,
) -> pair_ba0e {
    pair_ba0e::new_72e1(__unwrap_iter_44f4(__first), __unwrap_iter_44f4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4dbd(__first: *const NumberFormatSpan, __last: *const NumberFormatSpan) -> pair_7d7a {
    pair_7d7a::new_4816(__unwrap_iter_d2df(__first), __unwrap_iter_d2df(__last))
}

#[inline]
pub unsafe fn __unwrap_range_03aa(__first: *const Runtime_FunctionId, __last: *const Runtime_FunctionId) -> pair_d8d1 {
    pair_d8d1::new_6ee2(__unwrap_iter_4e3d(__first), __unwrap_iter_4e3d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4ec2(__first: *const Tagged_Object, __last: *const Tagged_Object) -> pair_fe42 {
    pair_fe42::new_9378(__unwrap_iter_1569(__first), __unwrap_iter_1569(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2cba(__first: *const ParameterType, __last: *const ParameterType) -> pair_543b {
    pair_543b::new_1567(__unwrap_iter_5d7f(__first), __unwrap_iter_5d7f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_eebd(__first: *const AllocatedOperand, __last: *const AllocatedOperand) -> pair_90ce {
    pair_90ce::new_803b(__unwrap_iter_413f(__first), __unwrap_iter_413f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_88dd(__first: *const ConstantOperand, __last: *const ConstantOperand) -> pair_27a2 {
    pair_27a2::new_6f68(__unwrap_iter_eabd(__first), __unwrap_iter_eabd(__last))
}

#[inline]
pub unsafe fn __unwrap_range_afb6(__first: *const ElementAccess, __last: *const ElementAccess) -> pair_4998 {
    pair_4998::new_5155(__unwrap_iter_620e(__first), __unwrap_iter_620e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0b89(__first: *const InstructionOperand, __last: *const InstructionOperand) -> pair_a0fd {
    pair_a0fd::new_876a(__unwrap_iter_5da1(__first), __unwrap_iter_5da1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_de55(__first: *const WriteBarrierKind, __last: *const WriteBarrierKind) -> pair_2fa9 {
    pair_2fa9::new_d36d(__unwrap_iter_78e9(__first), __unwrap_iter_78e9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fdc0(__first: *const SharedOperator, __last: *const SharedOperator) -> pair_1066 {
    pair_1066::new_98b0(__unwrap_iter_c15e(__first), __unwrap_iter_c15e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c925(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> pair_649c {
    pair_649c::new_13ff(__unwrap_iter_3223(__first), __unwrap_iter_3223(__last))
}

#[inline]
pub unsafe fn __unwrap_range_473b(__first: *const PureOperator, __last: *const PureOperator) -> pair_fa0c {
    pair_fa0c::new_eac0(__unwrap_iter_690d(__first), __unwrap_iter_690d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0e01(__first: *const BinaryOperation, __last: *const BinaryOperation) -> pair_0559 {
    pair_0559::new_892e(__unwrap_iter_540b(__first), __unwrap_iter_540b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_767a(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
) -> pair_635f {
    pair_635f::new_82d4(__unwrap_iter_de65(__first), __unwrap_iter_de65(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4457(__first: *const MachInst2, __last: *const MachInst2) -> pair_9900 {
    pair_9900::new_f486(__unwrap_iter_fe46(__first), __unwrap_iter_fe46(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6773(__first: *const MemoryAccess, __last: *const MemoryAccess) -> pair_893b {
    pair_893b::new_fcd8(__unwrap_iter_5825(__first), __unwrap_iter_5825(__last))
}

#[inline]
pub unsafe fn __unwrap_range_839b(__first: *const AddOrSub128, __last: *const AddOrSub128) -> pair_4133 {
    pair_4133::new_48cd(__unwrap_iter_6df2(__first), __unwrap_iter_6df2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e627(__first: *const ArchShuffle, __last: *const ArchShuffle) -> pair_bc1a {
    pair_bc1a::new_e329(__unwrap_iter_fc7e(__first), __unwrap_iter_fc7e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ba6b(__first: *const BoundedLoop, __last: *const BoundedLoop) -> pair_53b7 {
    pair_53b7::new_5376(__unwrap_iter_e0f7(__first), __unwrap_iter_e0f7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_17e2(__first: *const BoundedPartialLoop, __last: *const BoundedPartialLoop) -> pair_b536 {
    pair_b536::new_0a8d(__unwrap_iter_c85b(__first), __unwrap_iter_c85b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_aeb4(__first: *const Float32Type, __last: *const Float32Type) -> pair_b44c {
    pair_b44c::new_f24e(__unwrap_iter_0efe(__first), __unwrap_iter_0efe(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d472(__first: *const Float64Type, __last: *const Float64Type) -> pair_581e {
    pair_581e::new_c0f9(__unwrap_iter_e514(__first), __unwrap_iter_e514(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9b10(__first: *const OverflowBinopOp, __last: *const OverflowBinopOp) -> pair_c2e2 {
    pair_c2e2::new_94c7(__unwrap_iter_db9d(__first), __unwrap_iter_db9d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5c2e(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
) -> pair_1781 {
    pair_1781::new_7210(__unwrap_iter_aef1(__first), __unwrap_iter_aef1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_656d(__first: *const SwizzleConstants, __last: *const SwizzleConstants) -> pair_62fb {
    pair_62fb::new_2233(__unwrap_iter_0bf5(__first), __unwrap_iter_0bf5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f595(__first: *const Word32Type, __last: *const Word32Type) -> pair_9fb8 {
    pair_9fb8::new_9650(__unwrap_iter_b5c7(__first), __unwrap_iter_b5c7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_be84(__first: *const Word64Type, __last: *const Word64Type) -> pair_f11b {
    pair_f11b::new_a5fe(__unwrap_iter_151a(__first), __unwrap_iter_151a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f688(__first: *const TestCaseData, __last: *const TestCaseData) -> pair_2b0d {
    pair_2b0d::new_4b21(__unwrap_iter_a4cc(__first), __unwrap_iter_a4cc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_Flag_ptr_const_Flag_ptr(
    __first: *const Flag,
    __last: *const Flag,
) -> pair_const_Flag_ptr_const_Flag_ptr {
    pair_const_Flag_ptr_const_Flag_ptr::new_const_Flag_ptr_const_Flag_ptr_0(
        __unwrap_iter_const_Flag_ptr_c40a(__first),
        __unwrap_iter_const_Flag_ptr_c40a(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_6589(
    __first: *const BreakHandler_BreakPoint,
    __last: *const BreakHandler_BreakPoint,
) -> pair_a559 {
    pair_a559::new_a43b(__unwrap_iter_40a4(__first), __unwrap_iter_40a4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6101(
    __first: *const CollectValuesBreakHandler_BreakpointValues,
    __last: *const CollectValuesBreakHandler_BreakpointValues,
) -> pair_32a6 {
    pair_32a6::new_bea7(__unwrap_iter_ecb5(__first), __unwrap_iter_ecb5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_218c(
    __first: *const DebugSideTableEntry,
    __last: *const DebugSideTableEntry,
) -> pair_ec61 {
    pair_ec61::new_19e8(__unwrap_iter_45a1(__first), __unwrap_iter_45a1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2fda(__first: *const AddressType, __last: *const AddressType) -> pair_e519 {
    pair_e519::new_e302(__unwrap_iter_d0ce(__first), __unwrap_iter_d0ce(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2ced(__first: *const CompileType, __last: *const CompileType) -> pair_1789 {
    pair_1789::new_c026(__unwrap_iter_bd11(__first), __unwrap_iter_bd11(__last))
}

#[inline]
pub unsafe fn __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_5cbc1(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
) -> __Cr_pair_const_Value_ptr_const_Value_ptr_13d62 {
    __Cr_pair_const_Value_ptr_const_Value_ptr_13d62::new_const_Value_ptr_e7a9(
        __unwrap_iter_const_Value_ptr_31d4(__first),
        __unwrap_iter_const_Value_ptr_31d4(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_056e(
    __first: *const FuzzExtMulPairwiseTree,
    __last: *const FuzzExtMulPairwiseTree,
) -> pair_5c1f {
    pair_5c1f::new_1ade(__unwrap_iter_c261(__first), __unwrap_iter_c261(__last))
}

#[inline]
pub unsafe fn __unwrap_range_34ab(__first: *const GenericKind, __last: *const GenericKind) -> pair_1c5f {
    pair_1c5f::new_3eaf(__unwrap_iter_38e6(__first), __unwrap_iter_38e6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8e4b(__first: *const Nullability, __last: *const Nullability) -> pair_2650 {
    pair_2650::new_52fc(__unwrap_iter_8a2a(__first), __unwrap_iter_8a2a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fac5(__first: *const TrapHandlerStyle, __last: *const TrapHandlerStyle) -> pair_7793 {
    pair_7793::new_e18c(__unwrap_iter_254b(__first), __unwrap_iter_254b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e8b5(__first: *const WasmCodeRange, __last: *const WasmCodeRange) -> pair_d40d {
    pair_d40d::new_5353(__unwrap_iter_1445(__first), __unwrap_iter_1445(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0ddb(__first: *const WasmOpcode, __last: *const WasmOpcode) -> pair_996e {
    pair_996e::new_14c7(__unwrap_iter_cce8(__first), __unwrap_iter_cce8(__last))
}

#[inline]
pub unsafe fn __unwrap_range_294a(__first: *const WasmValue, __last: *const WasmValue) -> pair_4bbf {
    pair_4bbf::new_4ad6(__unwrap_iter_6180(__first), __unwrap_iter_6180(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ddd9(__first: *const FieldType, __last: *const FieldType) -> pair_6020 {
    pair_6020::new_e90b(__unwrap_iter_8ab9(__first), __unwrap_iter_8ab9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5914(__first: *const RecursionGroup, __last: *const RecursionGroup) -> pair_047b {
    pair_047b::new_33fc(__unwrap_iter_2fe2(__first), __unwrap_iter_2fe2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c35b(__first: *const SubType, __last: *const SubType) -> pair_0d6c {
    pair_0d6c::new_8fd2(__unwrap_iter_80e9(__first), __unwrap_iter_80e9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e15c(__first: *const ValType, __last: *const ValType) -> pair_c1e0 {
    pair_c1e0::new_b07e(__unwrap_iter_d6d2(__first), __unwrap_iter_d6d2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_CopyableAny_ptr_CopyableAny_ptr(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
) -> pair_CopyableAny_ptr_CopyableAny_ptr {
    pair_CopyableAny_ptr_CopyableAny_ptr::new_CopyableAny_ptr_94af(
        __unwrap_iter_CopyableAny_ptr_24dd(__first),
        __unwrap_iter_CopyableAny_ptr_24dd(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_586e(
    __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
) -> pair_5aed {
    pair_5aed::new_7d1f(__unwrap_iter_0edc(__first), __unwrap_iter_0edc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3e3d(
    __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
) -> pair_6313 {
    pair_6313::new_13c2(__unwrap_iter_5b6a(__first), __unwrap_iter_5b6a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_af2c(
    __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
) -> pair_c465 {
    pair_c465::new_4483(__unwrap_iter_d943(__first), __unwrap_iter_d943(__last))
}

#[inline]
pub unsafe fn __unwrap_range_98ec(
    __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
) -> pair_7bf1 {
    pair_7bf1::new_e020(__unwrap_iter_98bc(__first), __unwrap_iter_98bc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_FuzzTest_ptr_ptr_6b61(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
) -> pair_FuzzTest_ptr_ptr_e633 {
    pair_FuzzTest_ptr_ptr_e633::new_FuzzTest_ptr_ptr_3c54(
        __unwrap_iter_FuzzTest_ptr_ptr_2ac6(__first),
        __unwrap_iter_FuzzTest_ptr_ptr_2ac6(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Input_ptr_ptr_Input_ptr_ptr(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
) -> pair_Input_ptr_ptr_Input_ptr_ptr {
    pair_Input_ptr_ptr_Input_ptr_ptr::new_Input_ptr_ptr_Input_ptr_ptr_0(
        __unwrap_iter_Input_ptr_ptr_eee9(__first),
        __unwrap_iter_Input_ptr_ptr_eee9(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Edge_ptr_Edge_ptr(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
) -> pair_Edge_ptr_Edge_ptr {
    pair_Edge_ptr_Edge_ptr::new_Edge_ptr_Edge_ptr_0(
        __unwrap_iter_Edge_ptr_98a1(__first),
        __unwrap_iter_Edge_ptr_98a1(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_ASTNode_ptr_ASTNode_ptr(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
) -> pair_ASTNode_ptr_ASTNode_ptr {
    pair_ASTNode_ptr_ASTNode_ptr::new_ASTNode_ptr_ASTNode_ptr_0(
        __unwrap_iter_ASTNode_ptr_cce2(__first),
        __unwrap_iter_ASTNode_ptr_cce2(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_0e1f(__first: *mut *mut *mut DFA_State, __last: *mut *mut *mut DFA_State) -> pair_9609 {
    pair_9609::new_2335(__unwrap_iter_37cb(__first), __unwrap_iter_37cb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Thread_ptr_ptr_Thread_ptr_ptr(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
) -> pair_Thread_ptr_ptr_Thread_ptr_ptr {
    pair_Thread_ptr_ptr_Thread_ptr_ptr::new_Thread_ptr_ptr_Thread_ptr_ptr_0(
        __unwrap_iter_Thread_ptr_ptr_d8da(__first),
        __unwrap_iter_Thread_ptr_ptr_d8da(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_23c52(
    __first: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
) -> __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169 {
    __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169::new_IndexValue_ptr_IndexValue_ptr_0(
        __unwrap_iter_IndexValue_ptr_e040(__first),
        __unwrap_iter_IndexValue_ptr_e040(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_35_9c06c(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __last: *mut SparseArray_Thread_ptr_IndexValue,
) -> __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6 {
    __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6::new_IndexValue_ptr_IndexValue_ptr_0(
        __unwrap_iter_IndexValue_ptr_a7a1(__first),
        __unwrap_iter_IndexValue_ptr_a7a1(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_832a(__first: *mut *mut WalkState_bool, __last: *mut *mut WalkState_bool) -> pair_011c {
    pair_011c::new_1e7e(__unwrap_iter_632a(__first), __unwrap_iter_632a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e7a5(__first: *mut *mut WalkState_i32, __last: *mut *mut WalkState_i32) -> pair_e47c {
    pair_e47c::new_f20b(__unwrap_iter_6de4(__first), __unwrap_iter_6de4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_876c(__first: *mut *mut WalkState_Frag, __last: *mut *mut WalkState_Frag) -> pair_af27 {
    pair_af27::new_d518(__unwrap_iter_34ee(__first), __unwrap_iter_34ee(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1b0b(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
) -> pair_7e6b {
    pair_7e6b::new_503c(__unwrap_iter_ceed(__first), __unwrap_iter_ceed(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7591(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
) -> pair_fed0 {
    pair_fed0::new_6ee0(__unwrap_iter_8ffc(__first), __unwrap_iter_8ffc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_i16_ptr_i16_ptr(__first: *mut i16, __last: *mut i16) -> pair_i16_ptr_i16_ptr {
    pair_i16_ptr_i16_ptr::new_i16_ptr_i16_ptr_0(__unwrap_iter_i16_ptr_66f4(__first), __unwrap_iter_i16_ptr_66f4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f51d(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
) -> pair_6e40 {
    pair_6e40::new_0a5a(__unwrap_iter_cbef(__first), __unwrap_iter_cbef(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5654(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __last: __wrap_iter_const_CopyableAny_ptr,
) -> pair_559d {
    pair_559d::new_79bb(__unwrap_iter_8406(__first), __unwrap_iter_8406(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3f64(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
) -> pair_9670 {
    pair_9670::new_9708(__unwrap_iter_27d7(__first), __unwrap_iter_27d7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d019(__first: __wrap_iter_761e, __last: __wrap_iter_761e) -> pair_f4b8 {
    pair_f4b8::new_e9b8(__unwrap_iter_c991(__first), __unwrap_iter_c991(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4bd4(__first: __wrap_iter_37a1, __last: __wrap_iter_37a1) -> pair_a87c {
    pair_a87c::new_dd7c(__unwrap_iter_5e88(__first), __unwrap_iter_5e88(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1146(__first: __wrap_iter_85cb, __last: __wrap_iter_85cb) -> pair_8785 {
    pair_8785::new_ca94(__unwrap_iter_3021(__first), __unwrap_iter_3021(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8b04(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
) -> pair_const_i32_ptr_const_i32_ptr {
    pair_const_i32_ptr_const_i32_ptr::new_const_i32_ptr_const_i32_ptr_0(
        __unwrap_iter_f92a(__first),
        __unwrap_iter_f92a(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_ef47(
    __first: __wrap_iter_const_i16_ptr,
    __last: __wrap_iter_const_i16_ptr,
) -> pair_const_i16_ptr_const_i16_ptr {
    pair_const_i16_ptr_const_i16_ptr::new_const_i16_ptr_const_i16_ptr_0(
        __unwrap_iter_7d44(__first),
        __unwrap_iter_7d44(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3a91(
    __first: __wrap_iter_const_path_ptr,
    __last: __wrap_iter_const_path_ptr,
) -> pair_const_path_ptr_const_path_ptr {
    pair_const_path_ptr_const_path_ptr::new_const_path_ptr_const_path_ptr_0(
        __unwrap_iter_59dd(__first),
        __unwrap_iter_59dd(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_d3a8(
    __first: __wrap_iter_const_SharedFlag_ptr,
    __last: __wrap_iter_const_SharedFlag_ptr,
) -> pair_8e02 {
    pair_8e02::new_d800(__unwrap_iter_c858(__first), __unwrap_iter_c858(__last))
}

#[inline]
pub unsafe fn __unwrap_range_de7e(
    __first: __wrap_iter_const_FlagAndName_ptr,
    __last: __wrap_iter_const_FlagAndName_ptr,
) -> pair_859a {
    pair_859a::new_2870(__unwrap_iter_0463(__first), __unwrap_iter_0463(__last))
}

#[inline]
pub unsafe fn __unwrap_range_630e(
    __first: __wrap_iter_const_MachineType_ptr,
    __last: __wrap_iter_const_MachineType_ptr,
) -> pair_c5df {
    pair_c5df::new_7335(__unwrap_iter_75fd(__first), __unwrap_iter_75fd(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2054(__first: __wrap_iter_36f7, __last: __wrap_iter_36f7) -> pair_ba0e {
    pair_ba0e::new_72e1(__unwrap_iter_71ca(__first), __unwrap_iter_71ca(__last))
}

#[inline]
pub unsafe fn __unwrap_range_13cc(
    __first: __wrap_iter_const_FunctionId_ptr,
    __last: __wrap_iter_const_FunctionId_ptr,
) -> pair_d8d1 {
    pair_d8d1::new_6ee2(__unwrap_iter_01c2(__first), __unwrap_iter_01c2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d0b8(
    __first: __wrap_iter_const_WriteBarrierKind_ptr,
    __last: __wrap_iter_const_WriteBarrierKind_ptr,
) -> pair_2fa9 {
    pair_2fa9::new_d36d(__unwrap_iter_08ec(__first), __unwrap_iter_08ec(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8f45(
    __first: __wrap_iter_const_AddressType_ptr,
    __last: __wrap_iter_const_AddressType_ptr,
) -> pair_e519 {
    pair_e519::new_e302(__unwrap_iter_fe5b(__first), __unwrap_iter_fe5b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3eb0(
    __first: __wrap_iter_const_CompileType_ptr,
    __last: __wrap_iter_const_CompileType_ptr,
) -> pair_1789 {
    pair_1789::new_c026(__unwrap_iter_3653(__first), __unwrap_iter_3653(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ce4d(
    __first: __wrap_iter_const_TrapHandlerStyle_ptr,
    __last: __wrap_iter_const_TrapHandlerStyle_ptr,
) -> pair_7793 {
    pair_7793::new_e18c(__unwrap_iter_125d(__first), __unwrap_iter_125d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8464(
    __first: __wrap_iter_const_ValueType_ptr,
    __last: __wrap_iter_const_ValueType_ptr,
) -> pair_a33b {
    pair_a33b::new_2639(__unwrap_iter_c518(__first), __unwrap_iter_c518(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7283(
    __first: __wrap_iter_const_FieldType_ptr,
    __last: __wrap_iter_const_FieldType_ptr,
) -> pair_6020 {
    pair_6020::new_e90b(__unwrap_iter_6da0(__first), __unwrap_iter_6da0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6f4f(
    __first: __wrap_iter_const_ValType_ptr,
    __last: __wrap_iter_const_ValType_ptr,
) -> pair_c1e0 {
    pair_c1e0::new_b07e(__unwrap_iter_42f5(__first), __unwrap_iter_42f5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cf4d(__first: __wrap_iter_f64_ptr, __last: __wrap_iter_f64_ptr) -> pair_f64_ptr_f64_ptr {
    pair_f64_ptr_f64_ptr::new_f64_ptr_f64_ptr_0(__unwrap_iter_6208(__first), __unwrap_iter_6208(__last))
}

#[inline]
pub unsafe fn __unwrap_range_222d(
    __first: __wrap_iter_Edge_ptr,
    __last: __wrap_iter_Edge_ptr,
) -> pair_Edge_ptr_Edge_ptr {
    pair_Edge_ptr_Edge_ptr::new_Edge_ptr_Edge_ptr_0(__unwrap_iter_b4c9(__first), __unwrap_iter_b4c9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8454(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) -> pair_i32_ptr_i32_ptr {
    pair_i32_ptr_i32_ptr::new_i32_ptr_i32_ptr_0(__unwrap_iter_1c2c(__first), __unwrap_iter_1c2c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_74e2(
    __first: __wrap_iter_raw_view_ptr,
    __last: __wrap_iter_raw_view_ptr,
) -> pair_raw_view_ptr_raw_view_ptr {
    pair_raw_view_ptr_raw_view_ptr::new_raw_view_ptr_raw_view_ptr_0(
        __unwrap_iter_b5c2(__first),
        __unwrap_iter_b5c2(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_89db(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
) -> pair_f9f1 {
    pair_f9f1::new_597b(__unwrap_iter_f9f7(__first), __unwrap_iter_f9f7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9e83(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __last: __wrap_iter_Handle_FixedArray_ptr,
) -> pair_8369 {
    pair_8369::new_6642(__unwrap_iter_5866(__first), __unwrap_iter_5866(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5e17(
    __first: __wrap_iter_GenericKind_ptr,
    __last: __wrap_iter_GenericKind_ptr,
) -> pair_GenericKind_ptr_GenericKind_ptr {
    pair_GenericKind_ptr_GenericKind_ptr::new_GenericKind_ptr_c2e4(
        __unwrap_iter_f122(__first),
        __unwrap_iter_f122(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_a05c(
    __first: __wrap_iter_WasmOpcode_ptr,
    __last: __wrap_iter_WasmOpcode_ptr,
) -> pair_WasmOpcode_ptr_WasmOpcode_ptr {
    pair_WasmOpcode_ptr_WasmOpcode_ptr::new_WasmOpcode_ptr_WasmOpcode_ptr_0(
        __unwrap_iter_70a2(__first),
        __unwrap_iter_70a2(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_9583(
    __first: __wrap_iter_WasmValue_ptr,
    __last: __wrap_iter_WasmValue_ptr,
) -> pair_WasmValue_ptr_WasmValue_ptr {
    pair_WasmValue_ptr_WasmValue_ptr::new_WasmValue_ptr_WasmValue_ptr_0(
        __unwrap_iter_a636___wrap_iter_WasmValue_ptr(__first),
        __unwrap_iter_a636___wrap_iter_WasmValue_ptr(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3d7a(__first: *mut pair_usize_i32, __last: *mut pair_usize_i32) -> pair_830f {
    pair_830f::new_3914(__unwrap_iter_be53(__first), __unwrap_iter_be53(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9a36(
    __first: reverse_iterator_pair_usize_i32_ptr,
    __last: reverse_iterator_pair_usize_i32_ptr,
) -> pair_4e19 {
    pair_4e19::new_8e6a(__unwrap_iter_9662(__first), __unwrap_iter_9662(__last))
}

#[inline]
pub unsafe fn __unwrap_range_string_view_ptr_string_view_ptr(
    __first: *mut string_view,
    __last: *mut string_view,
) -> pair_string_view_ptr_string_view_ptr {
    pair_string_view_ptr_string_view_ptr::new_string_view_ptr_819d(
        __unwrap_iter_string_view_ptr_1136(__first),
        __unwrap_iter_string_view_ptr_1136(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_u16_ptr_u16_ptr(__first: *mut u16, __last: *mut u16) -> pair_u16_ptr_u16_ptr {
    pair_u16_ptr_u16_ptr::new_u16_ptr_u16_ptr_0(__unwrap_iter_u16_ptr_e878(__first), __unwrap_iter_u16_ptr_e878(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3521(__first: *mut DriverActionSpec, __last: *mut DriverActionSpec) -> pair_5e63 {
    pair_5e63::new_776e(__unwrap_iter_36a3(__first), __unwrap_iter_36a3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_EdgeSpec_ptr_EdgeSpec_ptr(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
) -> pair_EdgeSpec_ptr_EdgeSpec_ptr {
    pair_EdgeSpec_ptr_EdgeSpec_ptr::new_EdgeSpec_ptr_EdgeSpec_ptr_0(
        __unwrap_iter_EdgeSpec_ptr_e5da(__first),
        __unwrap_iter_EdgeSpec_ptr_e5da(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_d3b9(__first: *mut SourceModuleSpec, __last: *mut SourceModuleSpec) -> pair_f2aa {
    pair_f2aa::new_2614(__unwrap_iter_caca(__first), __unwrap_iter_caca(__last))
}

#[inline]
pub unsafe fn __unwrap_range_StmtSpec_ptr_StmtSpec_ptr(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
) -> pair_StmtSpec_ptr_StmtSpec_ptr {
    pair_StmtSpec_ptr_StmtSpec_ptr::new_StmtSpec_ptr_StmtSpec_ptr_0(
        __unwrap_iter_StmtSpec_ptr_3c72(__first),
        __unwrap_iter_StmtSpec_ptr_3c72(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_4288(__first: *mut SyntheticModuleKind, __last: *mut SyntheticModuleKind) -> pair_9340 {
    pair_9340::new_cb37(__unwrap_iter_588a(__first), __unwrap_iter_588a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d5eb(__first: *mut NonTrivial_i32, __last: *mut NonTrivial_i32) -> pair_f9f1 {
    pair_f9f1::new_597b(__unwrap_iter_f071(__first), __unwrap_iter_f071(__last))
}

#[inline]
pub unsafe fn __unwrap_range_42de(__first: *mut Handle_FixedArray, __last: *mut Handle_FixedArray) -> pair_8369 {
    pair_8369::new_6642(__unwrap_iter_36f0(__first), __unwrap_iter_36f0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d3fb(__first: *const *mut HeapEntry, __last: *const *mut HeapEntry) -> pair_db98 {
    pair_db98::new_2c26(__unwrap_iter_3c48(__first), __unwrap_iter_3c48(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Iterator__Iterator_(
    __first: SparseBitVector_Iterator_,
    __last: SparseBitVector_Iterator_,
) -> pair_Iterator__Iterator_ {
    pair_Iterator__Iterator_::new_Iterator__Iterator__0(
        __unwrap_iter_Iterator__293d(__first),
        __unwrap_iter_Iterator__293d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_4182(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
) -> pair_e143 {
    pair_e143::new_fd7e(__unwrap_iter_7310(__first), __unwrap_iter_7310(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d301(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
) -> pair_fa0f {
    pair_fa0f::new_244a(__unwrap_iter_7d58(__first), __unwrap_iter_7d58(__last))
}

#[inline]
pub unsafe fn __unwrap_range_df7a(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> pair_e403 {
    pair_e403::new_b30b(__unwrap_iter_7339(__first), __unwrap_iter_7339(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5bde(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> pair_acfc {
    pair_acfc::new_8c21(__unwrap_iter_5398(__first), __unwrap_iter_5398(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5768(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
) -> pair_e70d {
    pair_e70d::new_d5d1(__unwrap_iter_771c(__first), __unwrap_iter_771c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_60c3(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> pair_bf23 {
    pair_bf23::new_bfe7(__unwrap_iter_a662(__first), __unwrap_iter_a662(__last))
}

#[inline]
pub unsafe fn __unwrap_range_294b(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
) -> pair_b690 {
    pair_b690::new_b155(__unwrap_iter_4aa3(__first), __unwrap_iter_4aa3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a206(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> pair_9ef5 {
    pair_9ef5::new_9594(__unwrap_iter_47e6(__first), __unwrap_iter_47e6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_be3a(__first: *const *mut Node, __last: *const *mut Node) -> pair_7535 {
    pair_7535::new_65c3(__unwrap_iter_bf8f(__first), __unwrap_iter_bf8f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5023(__first: *const *mut Symbol, __last: *const *mut Symbol) -> pair_8f2c {
    pair_8f2c::new_6732(__unwrap_iter_2d45(__first), __unwrap_iter_2d45(__last))
}

#[inline]
pub unsafe fn __unwrap_range_FuzzBinopOp_ptr_FuzzBinopOp_ptr(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
) -> pair_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    pair_FuzzBinopOp_ptr_FuzzBinopOp_ptr::new_FuzzBinopOp_ptr_1f97(
        __unwrap_iter_FuzzBinopOp_ptr_a788(__first),
        __unwrap_iter_FuzzBinopOp_ptr_a788(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_GenericKind_ptr_GenericKind_ptr(
    __first: *mut GenericKind,
    __last: *mut GenericKind,
) -> pair_GenericKind_ptr_GenericKind_ptr {
    pair_GenericKind_ptr_GenericKind_ptr::new_GenericKind_ptr_c2e4(
        __unwrap_iter_GenericKind_ptr_79cc(__first),
        __unwrap_iter_GenericKind_ptr_79cc(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_WasmOpcode_ptr_WasmOpcode_ptr(
    __first: *mut WasmOpcode,
    __last: *mut WasmOpcode,
) -> pair_WasmOpcode_ptr_WasmOpcode_ptr {
    pair_WasmOpcode_ptr_WasmOpcode_ptr::new_WasmOpcode_ptr_WasmOpcode_ptr_0(
        __unwrap_iter_WasmOpcode_ptr_c6f9(__first),
        __unwrap_iter_WasmOpcode_ptr_c6f9(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_WasmValue_ptr_WasmValue_ptr(
    __first: *mut WasmValue,
    __last: *mut WasmValue,
) -> pair_WasmValue_ptr_WasmValue_ptr {
    pair_WasmValue_ptr_WasmValue_ptr::new_WasmValue_ptr_WasmValue_ptr_0(
        __unwrap_iter_WasmValue_ptr_04f5(__first),
        __unwrap_iter_WasmValue_ptr_04f5(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_FieldType_ptr_FieldType_ptr(
    __first: *mut FieldType,
    __last: *mut FieldType,
) -> pair_FieldType_ptr_FieldType_ptr {
    pair_FieldType_ptr_FieldType_ptr::new_FieldType_ptr_FieldType_ptr_0(
        __unwrap_iter_FieldType_ptr_731e(__first),
        __unwrap_iter_FieldType_ptr_731e(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Module_ptr_Module_ptr(
    __first: *mut Module,
    __last: *mut Module,
) -> pair_Module_ptr_Module_ptr {
    pair_Module_ptr_Module_ptr::new_Module_ptr_Module_ptr_0(
        __unwrap_iter_Module_ptr_ebd7(__first),
        __unwrap_iter_Module_ptr_ebd7(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_a429(__first: *mut RecursionGroup, __last: *mut RecursionGroup) -> pair_8532 {
    pair_8532::new_712a(__unwrap_iter_d0eb(__first), __unwrap_iter_d0eb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_SubType_ptr_SubType_ptr(
    __first: *mut SubType,
    __last: *mut SubType,
) -> pair_SubType_ptr_SubType_ptr {
    pair_SubType_ptr_SubType_ptr::new_SubType_ptr_SubType_ptr_0(
        __unwrap_iter_SubType_ptr_b029(__first),
        __unwrap_iter_SubType_ptr_b029(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_ValType_ptr_ValType_ptr(
    __first: *mut ValType,
    __last: *mut ValType,
) -> pair_ValType_ptr_ValType_ptr {
    pair_ValType_ptr_ValType_ptr::new_ValType_ptr_ValType_ptr_0(
        __unwrap_iter_ValType_ptr_b4a4(__first),
        __unwrap_iter_ValType_ptr_b4a4(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_void_ptr_ptr_void_ptr_ptr(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
) -> pair_void_ptr_ptr_void_ptr_ptr {
    pair_void_ptr_ptr_void_ptr_ptr::new_void_ptr_ptr_void_ptr_ptr_0(
        __unwrap_iter_void_ptr_ptr_ae20(__first),
        __unwrap_iter_void_ptr_ptr_ae20(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_245b(__first: *const *mut rt::c_void, __last: *const *mut rt::c_void) -> pair_801c {
    pair_801c::new_f884(__unwrap_iter_7cfa(__first), __unwrap_iter_7cfa(__last))
}

#[inline]
pub unsafe fn __rewrap_range_Value_ptr_Value_ptr_Value_ptr(__orig_iter: *mut Value, __iter: *mut Value) -> *mut Value {
    __rewrap_iter_Value_ptr_2eb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_241e(
    __orig_iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __rewrap_iter_9f33(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_95aa(
    __orig_iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __rewrap_iter_dd75(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_602d(
    __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __rewrap_iter_cebe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5572(
    __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __rewrap_iter_75b0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_bool_ptr_c0e3(__orig_iter: *const bool, __iter: *const bool) -> *const bool {
    __rewrap_iter_const_bool_ptr_84e1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_02c0(
    __orig_iter: *const CustomSpaceIndex,
    __iter: *const CustomSpaceIndex,
) -> *const CustomSpaceIndex {
    __rewrap_iter_9f32(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a995(
    __orig_iter: *const ElementOfImplCorpusType,
    __iter: *const ElementOfImplCorpusType,
) -> *const ElementOfImplCorpusType {
    __rewrap_iter_94d3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Edge_ptr_3250(
    __orig_iter: *const RegexpDFA_Edge,
    __iter: *const RegexpDFA_Edge,
) -> *const RegexpDFA_Edge {
    __rewrap_iter_const_Edge_ptr_60b2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4984(__orig_iter: *const ASTNode, __iter: *const ASTNode) -> *const ASTNode {
    __rewrap_iter_bc6d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_i16_ptr_c94b(__orig_iter: *const i16, __iter: *const i16) -> *const i16 {
    __rewrap_iter_const_i16_ptr_1c38(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_i8_ptr_ea6a(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __rewrap_iter_const_i8_ptr_cbaf(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a085(__orig_iter: *const array_f64_8, __iter: *const array_f64_8) -> *const array_f64_8 {
    __rewrap_iter_84a7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a563(
    __orig_iter: *const array_f32_16,
    __iter: *const array_f32_16,
) -> *const array_f32_16 {
    __rewrap_iter_9d36(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f522(__orig_iter: *const array_f32_8, __iter: *const array_f32_8) -> *const array_f32_8 {
    __rewrap_iter_8a0e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_07c7(__orig_iter: *const array_i32_4, __iter: *const array_i32_4) -> *const array_i32_4 {
    __rewrap_iter_8b84(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bd17(
    __orig_iter: *const array_i16_16,
    __iter: *const array_i16_16,
) -> *const array_i16_16 {
    __rewrap_iter_e84b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3be3(__orig_iter: *const array_i8_32, __iter: *const array_i8_32) -> *const array_i8_32 {
    __rewrap_iter_7642(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1f9c(__orig_iter: *const array_u8_16, __iter: *const array_u8_16) -> *const array_u8_16 {
    __rewrap_iter_4814(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b575(__orig_iter: *const array_u8_32, __iter: *const array_u8_32) -> *const array_u8_32 {
    __rewrap_iter_eb22(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_64c2(
    __orig_iter: *const array_usize_12,
    __iter: *const array_usize_12,
) -> *const array_usize_12 {
    __rewrap_iter_05e7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2ca5(
    __orig_iter: *const array_usize_4,
    __iter: *const array_usize_4,
) -> *const array_usize_4 {
    __rewrap_iter_91f4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_97ad(
    __orig_iter: *const array_usize_8,
    __iter: *const array_usize_8,
) -> *const array_usize_8 {
    __rewrap_iter_c03d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0014(
    __orig_iter: *const array_u16_16,
    __iter: *const array_u16_16,
) -> *const array_u16_16 {
    __rewrap_iter_e36f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8c0e(
    __orig_iter: *const variant_i8_ElementOfImplCorpusType,
    __iter: *const variant_i8_ElementOfImplCorpusType,
) -> *const variant_i8_ElementOfImplCorpusType {
    __rewrap_iter_4b06(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f227(
    __orig_iter: *const variant_ElementOfImplCorpusType_i32,
    __iter: *const variant_ElementOfImplCorpusType_i32,
) -> *const variant_ElementOfImplCorpusType_i32 {
    __rewrap_iter_6bfe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a1d1(
    __orig_iter: *const variant_ElementOfImplCorpusType_u32,
    __iter: *const variant_ElementOfImplCorpusType_u32,
) -> *const variant_ElementOfImplCorpusType_u32 {
    __rewrap_iter_b059(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e5bc(
    __orig_iter: *const variant_Flag_Flag,
    __iter: *const variant_Flag_Flag,
) -> *const variant_Flag_Flag {
    __rewrap_iter_ff10(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d935(
    __orig_iter: *const DefaultExportKind,
    __iter: *const DefaultExportKind,
) -> *const DefaultExportKind {
    __rewrap_iter_ff36(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3dfb(
    __orig_iter: *const DriverActionKind,
    __iter: *const DriverActionKind,
) -> *const DriverActionKind {
    __rewrap_iter_74d3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a81d(__orig_iter: *const EdgeKind, __iter: *const EdgeKind) -> *const EdgeKind {
    __rewrap_iter_a914(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_OpKind_ptr_6e09(__orig_iter: *const OpKind, __iter: *const OpKind) -> *const OpKind {
    __rewrap_iter_const_OpKind_ptr_2e9c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8dcc(
    __orig_iter: *const SyntheticModuleKind,
    __iter: *const SyntheticModuleKind,
) -> *const SyntheticModuleKind {
    __rewrap_iter_91ca(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d0d7(
    __orig_iter: *const ThenSettleKind,
    __iter: *const ThenSettleKind,
) -> *const ThenSettleKind {
    __rewrap_iter_4e5c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_df00(__orig_iter: *const WrapperKind, __iter: *const WrapperKind) -> *const WrapperKind {
    __rewrap_iter_13ef(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a2cd(
    __orig_iter: *const Local_String_,
    __iter: *const Local_String_,
) -> *const Local_String_ {
    __rewrap_iter_73c5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Chunk_ptr_de5f(
    __orig_iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __rewrap_iter_const_Chunk_ptr_9ffc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9b7b(
    __orig_iter: *const NonTrivial_i32,
    __iter: *const NonTrivial_i32,
) -> *const NonTrivial_i32 {
    __rewrap_iter_6648(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2b8b(__orig_iter: *const SharedFlag, __iter: *const SharedFlag) -> *const SharedFlag {
    __rewrap_iter_bbb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3203(
    __orig_iter: *const ScopeIterator_ScopeType,
    __iter: *const ScopeIterator_ScopeType,
) -> *const ScopeIterator_ScopeType {
    __rewrap_iter_594a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8d91(
    __orig_iter: *const InnerPointerResolutionTest_ObjectRequest,
    __iter: *const InnerPointerResolutionTest_ObjectRequest,
) -> *const InnerPointerResolutionTest_ObjectRequest {
    __rewrap_iter_32d6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ed2c(
    __orig_iter: *const SnapshotScopeId,
    __iter: *const SnapshotScopeId,
) -> *const SnapshotScopeId {
    __rewrap_iter_787c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_701a(__orig_iter: *const FlagAndName, __iter: *const FlagAndName) -> *const FlagAndName {
    __rewrap_iter_8a99(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1d0a(
    __orig_iter: *const Handle_JSArray,
    __iter: *const Handle_JSArray,
) -> *const Handle_JSArray {
    __rewrap_iter_c1ae(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_670e(
    __orig_iter: *const MicrotaskQueueTestConfig,
    __iter: *const MicrotaskQueueTestConfig,
) -> *const MicrotaskQueueTestConfig {
    __rewrap_iter_3166(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_689f(
    __orig_iter: *const NumberFormatSpan,
    __iter: *const NumberFormatSpan,
) -> *const NumberFormatSpan {
    __rewrap_iter_ebba(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ee0d(
    __orig_iter: *const Runtime_FunctionId,
    __iter: *const Runtime_FunctionId,
) -> *const Runtime_FunctionId {
    __rewrap_iter_5f74(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_79b3(
    __orig_iter: *const Tagged_Object,
    __iter: *const Tagged_Object,
) -> *const Tagged_Object {
    __rewrap_iter_a238(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6d12(
    __orig_iter: *const ParameterType,
    __iter: *const ParameterType,
) -> *const ParameterType {
    __rewrap_iter_268e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c692(
    __orig_iter: *const AllocatedOperand,
    __iter: *const AllocatedOperand,
) -> *const AllocatedOperand {
    __rewrap_iter_82b0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_14d7(
    __orig_iter: *const ConstantOperand,
    __iter: *const ConstantOperand,
) -> *const ConstantOperand {
    __rewrap_iter_b664(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8aad(
    __orig_iter: *const ElementAccess,
    __iter: *const ElementAccess,
) -> *const ElementAccess {
    __rewrap_iter_04a9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8e8a(
    __orig_iter: *const InstructionOperand,
    __iter: *const InstructionOperand,
) -> *const InstructionOperand {
    __rewrap_iter_05f3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7d54(
    __orig_iter: *const WriteBarrierKind,
    __iter: *const WriteBarrierKind,
) -> *const WriteBarrierKind {
    __rewrap_iter_f9d4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a38b(
    __orig_iter: *const SharedOperator,
    __iter: *const SharedOperator,
) -> *const SharedOperator {
    __rewrap_iter_7eb1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c747(
    __orig_iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __rewrap_iter_bfe1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fc16(
    __orig_iter: *const PureOperator,
    __iter: *const PureOperator,
) -> *const PureOperator {
    __rewrap_iter_b9d6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a777(
    __orig_iter: *const BinaryOperation,
    __iter: *const BinaryOperation,
) -> *const BinaryOperation {
    __rewrap_iter_ee2d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_aa3d(
    __orig_iter: *const LoadWithToInt64Extension,
    __iter: *const LoadWithToInt64Extension,
) -> *const LoadWithToInt64Extension {
    __rewrap_iter_863c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ca67(__orig_iter: *const MachInst2, __iter: *const MachInst2) -> *const MachInst2 {
    __rewrap_iter_ea0e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_38a7(
    __orig_iter: *const MemoryAccess,
    __iter: *const MemoryAccess,
) -> *const MemoryAccess {
    __rewrap_iter_9246(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9b1e(__orig_iter: *const AddOrSub128, __iter: *const AddOrSub128) -> *const AddOrSub128 {
    __rewrap_iter_2cb6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6dfd(__orig_iter: *const ArchShuffle, __iter: *const ArchShuffle) -> *const ArchShuffle {
    __rewrap_iter_57ba(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5a29(__orig_iter: *const BoundedLoop, __iter: *const BoundedLoop) -> *const BoundedLoop {
    __rewrap_iter_c62b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d132(
    __orig_iter: *const BoundedPartialLoop,
    __iter: *const BoundedPartialLoop,
) -> *const BoundedPartialLoop {
    __rewrap_iter_cdac(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fccd(__orig_iter: *const Float32Type, __iter: *const Float32Type) -> *const Float32Type {
    __rewrap_iter_393f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_857c(__orig_iter: *const Float64Type, __iter: *const Float64Type) -> *const Float64Type {
    __rewrap_iter_76f1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_04b1(
    __orig_iter: *const OverflowBinopOp,
    __iter: *const OverflowBinopOp,
) -> *const OverflowBinopOp {
    __rewrap_iter_8fec(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d48f(
    __orig_iter: *const ShuffleWithZeroInput,
    __iter: *const ShuffleWithZeroInput,
) -> *const ShuffleWithZeroInput {
    __rewrap_iter_ffcb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_74cd(
    __orig_iter: *const SwizzleConstants,
    __iter: *const SwizzleConstants,
) -> *const SwizzleConstants {
    __rewrap_iter_d43c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e1eb(__orig_iter: *const Word32Type, __iter: *const Word32Type) -> *const Word32Type {
    __rewrap_iter_c393(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_019c(__orig_iter: *const Word64Type, __iter: *const Word64Type) -> *const Word64Type {
    __rewrap_iter_5662(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Flag_ptr_e5a9(__orig_iter: *const Flag, __iter: *const Flag) -> *const Flag {
    __rewrap_iter_const_Flag_ptr_1b20(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6b7e(__orig_iter: *const AddressType, __iter: *const AddressType) -> *const AddressType {
    __rewrap_iter_1dab(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8a66(__orig_iter: *const CompileType, __iter: *const CompileType) -> *const CompileType {
    __rewrap_iter_87b6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Value_ptr_3ea8(
    __orig_iter: *const DebugSideTable_Entry_Value,
    __iter: *const DebugSideTable_Entry_Value,
) -> *const DebugSideTable_Entry_Value {
    __rewrap_iter_const_Value_ptr_4124(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c74a(
    __orig_iter: *const FuzzExtMulPairwiseTree,
    __iter: *const FuzzExtMulPairwiseTree,
) -> *const FuzzExtMulPairwiseTree {
    __rewrap_iter_418c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_49f1(__orig_iter: *const GenericKind, __iter: *const GenericKind) -> *const GenericKind {
    __rewrap_iter_e1d0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_076b(__orig_iter: *const Nullability, __iter: *const Nullability) -> *const Nullability {
    __rewrap_iter_ddb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_af38(
    __orig_iter: *const TrapHandlerStyle,
    __iter: *const TrapHandlerStyle,
) -> *const TrapHandlerStyle {
    __rewrap_iter_9570(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_45e7(
    __orig_iter: *const WasmCodeRange,
    __iter: *const WasmCodeRange,
) -> *const WasmCodeRange {
    __rewrap_iter_e49a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ab47(__orig_iter: *const WasmOpcode, __iter: *const WasmOpcode) -> *const WasmOpcode {
    __rewrap_iter_122c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_35ec(__orig_iter: *const WasmValue, __iter: *const WasmValue) -> *const WasmValue {
    __rewrap_iter_3762(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_01d2(__orig_iter: *const FieldType, __iter: *const FieldType) -> *const FieldType {
    __rewrap_iter_4780(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fc31(__orig_iter: *const ValType, __iter: *const ValType) -> *const ValType {
    __rewrap_iter_65a7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_CopyableAny_ptr_7d4e(
    __orig_iter: *mut CopyableAny,
    __iter: *mut CopyableAny,
) -> *mut CopyableAny {
    __rewrap_iter_CopyableAny_ptr_3754(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d174(
    __orig_iter: *mut DictionaryEntry_string,
    __iter: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    __rewrap_iter_453a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6d77(
    __orig_iter: *mut DictionaryEntry_vector_i32,
    __iter: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    __rewrap_iter_658a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_95f0(
    __orig_iter: *mut DictionaryEntry_vector_u8,
    __iter: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    __rewrap_iter_a727(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8867(
    __orig_iter: *mut DictionaryEntry_vector_u16,
    __iter: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    __rewrap_iter_40ef(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_FuzzTest_ptr_ptr_53f5(
    __orig_iter: *mut *mut FuzzTest,
    __iter: *mut *mut FuzzTest,
) -> *mut *mut FuzzTest {
    __rewrap_iter_FuzzTest_ptr_ptr_e491(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Input_ptr_ptr_dba9(
    __orig_iter: *mut *mut FuzzTestFuzzerImpl_Input,
    __iter: *mut *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __rewrap_iter_Input_ptr_ptr_1291(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Edge_ptr_Edge_ptr_Edge_ptr(
    __orig_iter: *mut RegexpDFA_Edge,
    __iter: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __rewrap_iter_Edge_ptr_0e66(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ASTNode_ptr_a447(__orig_iter: *mut ASTNode, __iter: *mut ASTNode) -> *mut ASTNode {
    __rewrap_iter_ASTNode_ptr_f805(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3e01(
    __orig_iter: *mut *mut *mut DFA_State,
    __iter: *mut *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    __rewrap_iter_88b3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Thread_ptr_ptr_ee10(
    __orig_iter: *mut *mut NFA_Thread,
    __iter: *mut *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    __rewrap_iter_Thread_ptr_ptr_ecbe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_IndexValue_ptr_cb6d(
    __orig_iter: *mut SparseArray_i32_IndexValue,
    __iter: *mut SparseArray_i32_IndexValue,
) -> *mut SparseArray_i32_IndexValue {
    __rewrap_iter_IndexValue_ptr_c4d4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_IndexValue_ptr_e800(
    __orig_iter: *mut SparseArray_Thread_ptr_IndexValue,
    __iter: *mut SparseArray_Thread_ptr_IndexValue,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    __rewrap_iter_IndexValue_ptr_9dcc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_dabd(
    __orig_iter: *mut *mut WalkState_bool,
    __iter: *mut *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    __rewrap_iter_61e3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3e29(
    __orig_iter: *mut *mut WalkState_i32,
    __iter: *mut *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    __rewrap_iter_34ec(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2604(
    __orig_iter: *mut *mut WalkState_Frag,
    __iter: *mut *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    __rewrap_iter_caca(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d47d(
    __orig_iter: *mut *mut WalkState_Info_ptr,
    __iter: *mut *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    __rewrap_iter_7c8d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f5ce(
    __orig_iter: *mut *mut WalkState_Regexp_ptr,
    __iter: *mut *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    __rewrap_iter_f927(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_i16_ptr_i16_ptr_i16_ptr(__orig_iter: *mut i16, __iter: *mut i16) -> *mut i16 {
    __rewrap_iter_i16_ptr_i16_ptr_016d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bdaa(
    __orig_iter: __bit_iterator_vector_bool_1,
    __iter: __bit_iterator_vector_bool_1,
) -> __bit_iterator_vector_bool_1 {
    __rewrap_iter_e503(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0905(
    __orig_iter: __wrap_iter_const_CopyableAny_ptr,
    __iter: *const CopyableAny,
) -> __wrap_iter_const_CopyableAny_ptr {
    __rewrap_iter_e306(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f06d(
    __orig_iter: __wrap_iter_const_DictionaryEntry_string_ptr,
    __iter: *const DictionaryEntry_string,
) -> __wrap_iter_const_DictionaryEntry_string_ptr {
    __rewrap_iter_1d2b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6d07(
    __orig_iter: __wrap_iter_761e,
    __iter: *const DictionaryEntry_vector_i32,
) -> __wrap_iter_761e {
    __rewrap_iter_718e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b9c8(
    __orig_iter: __wrap_iter_37a1,
    __iter: *const DictionaryEntry_vector_u8,
) -> __wrap_iter_37a1 {
    __rewrap_iter_5868(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_623a(
    __orig_iter: __wrap_iter_85cb,
    __iter: *const DictionaryEntry_vector_u16,
) -> __wrap_iter_85cb {
    __rewrap_iter_0026(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7a1d(
    __orig_iter: __wrap_iter_const_i32_ptr,
    __iter: *const i32,
) -> __wrap_iter_const_i32_ptr {
    __rewrap_iter_1128(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_090e(
    __orig_iter: __wrap_iter_const_i16_ptr,
    __iter: *const i16,
) -> __wrap_iter_const_i16_ptr {
    __rewrap_iter_6365(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_03db(
    __orig_iter: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __iter: *const u16,
) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    __rewrap_iter_cb89(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4b72(
    __orig_iter: __wrap_iter_const_FieldType_ptr,
    __iter: *const FieldType,
) -> __wrap_iter_const_FieldType_ptr {
    __rewrap_iter_baf0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_184e(
    __orig_iter: __wrap_iter_const_ValType_ptr,
    __iter: *const ValType,
) -> __wrap_iter_const_ValType_ptr {
    __rewrap_iter_7033(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4bc6(
    __orig_iter: __wrap_iter_Edge_ptr,
    __iter: *mut RegexpDFA_Edge,
) -> __wrap_iter_Edge_ptr {
    __rewrap_iter_8e77(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c4bd(__orig_iter: __wrap_iter_i32_ptr, __iter: *mut i32) -> __wrap_iter_i32_ptr {
    __rewrap_iter_f84f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2c68(
    __orig_iter: __wrap_iter_NonTrivial_i32_ptr,
    __iter: *mut NonTrivial_i32,
) -> __wrap_iter_NonTrivial_i32_ptr {
    __rewrap_iter_c27d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2978(
    __orig_iter: __wrap_iter_Handle_FixedArray_ptr,
    __iter: *mut Handle_FixedArray,
) -> __wrap_iter_Handle_FixedArray_ptr {
    __rewrap_iter_127d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_57a8(
    __orig_iter: *mut pair_usize_i32,
    __iter: *mut pair_usize_i32,
) -> *mut pair_usize_i32 {
    __rewrap_iter_ba86(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f105(
    __orig_iter: reverse_iterator_pair_usize_i32_ptr,
    __iter: reverse_iterator_pair_usize_i32_ptr,
) -> reverse_iterator_pair_usize_i32_ptr {
    __rewrap_iter_df19(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_string_view_ptr_25c3(
    __orig_iter: *mut string_view,
    __iter: *mut string_view,
) -> *mut string_view {
    __rewrap_iter_string_view_ptr_4283(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_u16_ptr_u16_ptr_u16_ptr(__orig_iter: *mut u16, __iter: *mut u16) -> *mut u16 {
    __rewrap_iter_u16_ptr_u16_ptr_246f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5316(
    __orig_iter: *mut DriverActionSpec,
    __iter: *mut DriverActionSpec,
) -> *mut DriverActionSpec {
    __rewrap_iter_534d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_EdgeSpec_ptr_56f7(__orig_iter: *mut EdgeSpec, __iter: *mut EdgeSpec) -> *mut EdgeSpec {
    __rewrap_iter_EdgeSpec_ptr_5c75(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3c24(
    __orig_iter: *mut SourceModuleSpec,
    __iter: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __rewrap_iter_e43e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_StmtSpec_ptr_952d(__orig_iter: *mut StmtSpec, __iter: *mut StmtSpec) -> *mut StmtSpec {
    __rewrap_iter_StmtSpec_ptr_e2e1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_91a1(
    __orig_iter: *mut SyntheticModuleKind,
    __iter: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    __rewrap_iter_bd70(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_34ea(
    __orig_iter: *mut NonTrivial_i32,
    __iter: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __rewrap_iter_066a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8854(
    __orig_iter: *mut Handle_FixedArray,
    __iter: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    __rewrap_iter_e4e6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e362(
    __orig_iter: *const *mut HeapEntry,
    __iter: *const *mut HeapEntry,
) -> *const *mut HeapEntry {
    __rewrap_iter_c0c9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_56bc(
    __orig_iter: *mut *mut *mut FrameStateDescriptor,
    __iter: *mut *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    __rewrap_iter_f352(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4446(
    __orig_iter: *mut *mut *mut Instruction,
    __iter: *mut *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    __rewrap_iter_5ca6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a8aa(
    __orig_iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __rewrap_iter_f08c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8ff4(
    __orig_iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __rewrap_iter_a01e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5466(
    __orig_iter: *mut *mut SnapshotTable_i32_SnapshotData,
    __iter: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __rewrap_iter_d1cc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c544(
    __orig_iter: *mut *mut SnapshotTableEntry_bool_KeyData,
    __iter: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __rewrap_iter_d7ad(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7e4e(
    __orig_iter: *mut *mut SnapshotTableEntry_i32_Data,
    __iter: *mut *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    __rewrap_iter_63e6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9d9a(
    __orig_iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __rewrap_iter_6d96(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_523b(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __rewrap_iter_c249(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2266(__orig_iter: *const *mut Symbol, __iter: *const *mut Symbol) -> *const *mut Symbol {
    __rewrap_iter_98b8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_FuzzBinopOp_ptr_2af1(
    __orig_iter: *mut FuzzBinopOp,
    __iter: *mut FuzzBinopOp,
) -> *mut FuzzBinopOp {
    __rewrap_iter_FuzzBinopOp_ptr_8827(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_GenericKind_ptr_0372(
    __orig_iter: *mut GenericKind,
    __iter: *mut GenericKind,
) -> *mut GenericKind {
    __rewrap_iter_GenericKind_ptr_b41c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_WasmOpcode_ptr_0925(
    __orig_iter: *mut WasmOpcode,
    __iter: *mut WasmOpcode,
) -> *mut WasmOpcode {
    __rewrap_iter_WasmOpcode_ptr_0b58(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_WasmValue_ptr_d06a(__orig_iter: *mut WasmValue, __iter: *mut WasmValue) -> *mut WasmValue {
    __rewrap_iter_WasmValue_ptr_55a0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_FieldType_ptr_5980(__orig_iter: *mut FieldType, __iter: *mut FieldType) -> *mut FieldType {
    __rewrap_iter_FieldType_ptr_c8ce(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Module_ptr_Module_ptr_Module_ptr(
    __orig_iter: *mut Module,
    __iter: *mut Module,
) -> *mut Module {
    __rewrap_iter_Module_ptr_fa5d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c802(
    __orig_iter: *mut RecursionGroup,
    __iter: *mut RecursionGroup,
) -> *mut RecursionGroup {
    __rewrap_iter_6c89(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_SubType_ptr_93ae(__orig_iter: *mut SubType, __iter: *mut SubType) -> *mut SubType {
    __rewrap_iter_SubType_ptr_4b4b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ValType_ptr_e935(__orig_iter: *mut ValType, __iter: *mut ValType) -> *mut ValType {
    __rewrap_iter_ValType_ptr_adc3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_void_ptr_ptr_a70b(
    __orig_iter: *mut *mut rt::c_void,
    __iter: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    __rewrap_iter_void_ptr_ptr_c3b9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9fc3(
    __orig_iter: *const *mut rt::c_void,
    __iter: *const *mut rt::c_void,
) -> *const *mut rt::c_void {
    __rewrap_iter_9f4b(__orig_iter, __iter)
}
