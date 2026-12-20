//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::lib::__bit_reference::__bit_iterator_vector_bool_0;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::__utility::pair::{pair_const_i8_ptr_const_i8_ptr, pair_i32_i32};
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_impl___wrap_iter_const_i32_ptr_1, __unwrap_iter_impl___wrap_iter_const_u16_ptr_1,
    __unwrap_iter_impl___wrap_iter_const_u32_ptr_1, __unwrap_iter_impl___wrap_iter_i8_ptr_1,
    __unwrap_iter_impl_const_bool_ptr_1, __unwrap_iter_impl_i16_ptr_1, __unwrap_iter_impl_i8_ptr_1,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5,
    __wrap_iter_Tagged_Object_ptr, __wrap_iter_const_Entry_ptr, __wrap_iter_const_HeapBase_ptr_ptr,
    __wrap_iter_const_ValueType_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Chunk_Chunk_ptr_141_92ffa, __Cr___to_address_const_Value_Value_ptr_141_596dc,
    __Cr___to_address_i8_i8_ptr_141_6f51d, __to_address_NumberFormatSpan, __to_address_Tagged_Object,
    __to_address_WasmCodeRange, __to_address_WasmValue, __to_address___wrap_iter_const_i32_ptr_0,
    __to_address___wrap_iter_const_u16_ptr_0, __to_address___wrap_iter_const_u32_ptr_0,
    __to_address___wrap_iter_i8_ptr_0, __to_address_const_WasmCodeRange, __to_address_const_bool, __to_address_i16,
    __to_address_void_ptr,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_Node_ptr_cf3d, __tree_const_iterator_usize_1501, __tree_const_iterator_void_ptr_6bc2,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::__map_const_iterator_7d36;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::{Handle_FixedArray, Handle_JSArray};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_impl_Symbol_ptr_ptr_1, __unwrap_iter_impl_const_Symbol_ptr_ptr_1,
};
use crate::src::torque::earley_parser::Symbol;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::shared::copies::lib::__memory::pointer_traits::__to_address_vector_i32;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_i32, back_insert_iterator_vector_u16, back_insert_iterator_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_pair_usize_i32_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr,
    __wrap_iter_GenericKind_ptr, __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_NonTrivial_i32_ptr,
    __wrap_iter_SnapshotScopeId_ptr, __wrap_iter_StateTransition_ptr, __wrap_iter_WasmOpcode_ptr,
    __wrap_iter_WasmValue_ptr, __wrap_iter_b997, __wrap_iter_const_AddressType_ptr, __wrap_iter_const_CompileType_ptr,
    __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DebugSideTableEntry_ptr,
    __wrap_iter_const_DefaultExportKind_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_DriverActionKind_ptr, __wrap_iter_const_EdgeKind_ptr, __wrap_iter_const_FieldType_ptr,
    __wrap_iter_const_FlagAndName_ptr, __wrap_iter_const_FunctionId_ptr, __wrap_iter_const_GenericKind_ptr,
    __wrap_iter_const_MachineType_ptr, __wrap_iter_const_Nullability_ptr, __wrap_iter_const_NumberFormatSpan_ptr,
    __wrap_iter_const_OpKind_ptr, __wrap_iter_const_ScopeType_ptr, __wrap_iter_const_SharedFlag_ptr,
    __wrap_iter_const_SnapshotScopeId_ptr, __wrap_iter_const_SyntheticModuleKind_ptr,
    __wrap_iter_const_Tagged_Object_ptr, __wrap_iter_const_TestClass1_ptr, __wrap_iter_const_ThenSettleKind_ptr,
    __wrap_iter_const_TrapHandlerStyle_ptr, __wrap_iter_const_ValType_ptr, __wrap_iter_const_WasmOpcode_ptr,
    __wrap_iter_const_WrapperKind_ptr, __wrap_iter_const_WriteBarrierKind_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_const_path_ptr, __wrap_iter_pair_string_Regexp_ptr_ptr, __wrap_iter_pair_usize_i32_ptr,
    __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_IndexValue_IndexValue_ptr_141_2cd21, __Cr___to_address_IndexValue_IndexValue_ptr_141_42699,
    __Cr___to_address_SharedOperator_SharedOperator_ptr_141_138a8,
    __Cr___to_address_SharedOperator_SharedOperator_ptr_141_2079a,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_4112c,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c1d0e,
    __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c69ae,
    __Cr___to_address_TestCase_TestCase_ptr_141_3823b, __Cr___to_address_TestCase_TestCase_ptr_141_5c81b,
    __Cr___to_address_TestCase_TestCase_ptr_141_6613e, __Cr___to_address_TestCase_TestCase_ptr_141_661b3,
    __Cr___to_address_Value_Value_ptr_141_1c6d2, __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_583ba,
    __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_6c04f,
    __Cr___to_address_const_TestCase_TestCase_ptr_141_04168, __Cr___to_address_const_TestCase_TestCase_ptr_141_1455b,
    __Cr___to_address_const_TestCase_TestCase_ptr_141_63ecc, __Cr___to_address_const_TestCase_TestCase_ptr_141_95f12,
    __Cr___to_address_const_void_ptr_void_ptr_ptr_141_26c95, __to_address_0285, __to_address_0bb3, __to_address_0bd9,
    __to_address_0e3b, __to_address_0f03, __to_address_12db, __to_address_1405, __to_address_1519, __to_address_15ea,
    __to_address_1794, __to_address_1841, __to_address_1981, __to_address_1a28, __to_address_1a79, __to_address_1b54,
    __to_address_1c4f, __to_address_1d37, __to_address_1d9b, __to_address_1df5, __to_address_1e71, __to_address_1f36,
    __to_address_1fd2, __to_address_20dd, __to_address_2139, __to_address_213f, __to_address_2396, __to_address_25e9,
    __to_address_26e2, __to_address_2873, __to_address_2ca4, __to_address_2f63, __to_address_3181, __to_address_3496,
    __to_address_387a, __to_address_3b1b, __to_address_3d4d, __to_address_3d91, __to_address_435e, __to_address_44e2,
    __to_address_4512, __to_address_454a, __to_address_45ff, __to_address_461d, __to_address_46df, __to_address_4a46,
    __to_address_4b13, __to_address_4b38, __to_address_4bcc, __to_address_4ca7, __to_address_4d12, __to_address_4e9b,
    __to_address_4f6e, __to_address_50c8, __to_address_524e, __to_address_544f, __to_address_57aa, __to_address_5ac9,
    __to_address_5c84, __to_address_5e70, __to_address_643e, __to_address_64a7, __to_address_6be7, __to_address_73c7,
    __to_address_773c, __to_address_7864, __to_address_78bd, __to_address_7927, __to_address_7a5d, __to_address_7adf,
    __to_address_7c26, __to_address_7c77, __to_address_7c9e, __to_address_82d3, __to_address_846e, __to_address_87f1,
    __to_address_88a8, __to_address_8af4, __to_address_8c6b, __to_address_8cf2, __to_address_9272, __to_address_928f,
    __to_address_9387, __to_address_9434, __to_address_96c8, __to_address_9732, __to_address_9898, __to_address_9aef,
    __to_address_9af9, __to_address_9c7b, __to_address_9f50, __to_address_ASTNode, __to_address_AddOrSub128,
    __to_address_AddressType, __to_address_AllocatedOperand, __to_address_ArchShuffle, __to_address_BinaryOperation,
    __to_address_BoundedLoop, __to_address_BoundedPartialLoop, __to_address_BreakPoint, __to_address_BreakpointValues,
    __to_address_CompileType, __to_address_ConstantOperand, __to_address_CopyableAny, __to_address_CustomSpaceIndex,
    __to_address_DebugSideTableEntry, __to_address_DefaultExportKind, __to_address_DictionaryEntry_string,
    __to_address_DictionaryEntry_vector_i32, __to_address_DictionaryEntry_vector_u16,
    __to_address_DictionaryEntry_vector_u8, __to_address_DriverActionKind, __to_address_DriverActionSpec,
    __to_address_Edge, __to_address_EdgeKind, __to_address_EdgeSpec, __to_address_ElementAccess,
    __to_address_ElementOfImplCorpusType, __to_address_FieldType, __to_address_Flag, __to_address_FlagAndName,
    __to_address_Float32Type, __to_address_Float64Type, __to_address_FrameStateDescriptor_ptr_ptr,
    __to_address_FunctionId, __to_address_FuzzBinopOp, __to_address_FuzzExtMulPairwiseTree, __to_address_FuzzTest_ptr,
    __to_address_GenerationLimit, __to_address_GenericKind, __to_address_Handle_FixedArray,
    __to_address_Handle_JSArray, __to_address_IRObject, __to_address_Input_ptr, __to_address_Instruction_ptr_ptr,
    __to_address_LastEdgeAndCounter, __to_address_LoadWithToInt64Extension, __to_address_Local_String_,
    __to_address_MachInst2, __to_address_Matcher_Node_ptr, __to_address_MemoryAccess,
    __to_address_MicrotaskQueueTestConfig, __to_address_Module, __to_address_Node_ptr, __to_address_NonTrivial_i32,
    __to_address_Nullability, __to_address_ObjectRequest, __to_address_OldLimit, __to_address_OpKind,
    __to_address_OverflowBinopOp, __to_address_ParameterType, __to_address_PureOperator, __to_address_RecursionGroup,
    __to_address_ScopeType, __to_address_SharedFlag, __to_address_ShuffleWithZeroInput, __to_address_SnapshotScopeId,
    __to_address_SnapshotTableEntry_i32_Data_ptr, __to_address_SourceModuleSpec, __to_address_State,
    __to_address_StateTransition, __to_address_State_ptr_ptr, __to_address_StmtSpec, __to_address_SubType,
    __to_address_SwizzleConstants, __to_address_Symbol_ptr, __to_address_SyntheticModuleKind,
    __to_address_TestCaseData, __to_address_ThenSettleKind, __to_address_Thread_ptr, __to_address_TrapHandlerStyle,
    __to_address_ValType, __to_address_WalkState_Frag_ptr, __to_address_WalkState_Info_ptr_ptr,
    __to_address_WalkState_Regexp_ptr_ptr, __to_address_WalkState_bool_ptr, __to_address_WalkState_i32_ptr,
    __to_address_WasmOpcode, __to_address_Word32Type, __to_address_Word64Type, __to_address_WrapperKind,
    __to_address_WriteBarrierKind, __to_address_YoungLimit, __to_address___wrap_iter_Edge_ptr_0,
    __to_address___wrap_iter_GenericKind_ptr_0, __to_address___wrap_iter_NonTrivial_i32_ptr_0,
    __to_address___wrap_iter_Tagged_Object_ptr_0, __to_address___wrap_iter_WasmOpcode_ptr_0,
    __to_address___wrap_iter_WasmValue_ptr_0, __to_address___wrap_iter_const_EdgeKind_ptr_0,
    __to_address___wrap_iter_const_Entry_ptr_0, __to_address___wrap_iter_const_OpKind_ptr_0,
    __to_address___wrap_iter_const_ValType_ptr_0, __to_address___wrap_iter_const_Value_ptr_0,
    __to_address___wrap_iter_const_i16_ptr_0, __to_address___wrap_iter_const_path_ptr_0,
    __to_address___wrap_iter_pair_usize_i32_ptr_0, __to_address___wrap_iter_raw_view_ptr_0,
    __to_address___wrap_iter_u16_ptr_0, __to_address___wrap_iter_void_ptr_ptr_0, __to_address_a018, __to_address_a1a1,
    __to_address_a1f4, __to_address_a88f, __to_address_a8fa, __to_address_aa6a, __to_address_ab60, __to_address_ae6f,
    __to_address_array_f32_16, __to_address_array_f32_8, __to_address_array_f64_8, __to_address_array_i16_16,
    __to_address_array_i32_4, __to_address_array_i8_32, __to_address_array_u16_16, __to_address_array_u8_16,
    __to_address_array_u8_32, __to_address_array_usize_12, __to_address_array_usize_4, __to_address_array_usize_8,
    __to_address_b075, __to_address_b1c4, __to_address_b403, __to_address_b568, __to_address_be17, __to_address_be23,
    __to_address_bf7f, __to_address_c09f, __to_address_c0a6, __to_address_c131, __to_address_c161, __to_address_c38c,
    __to_address_c4f5, __to_address_c55d, __to_address_c63e, __to_address_cbbf, __to_address_cc72, __to_address_ccf9,
    __to_address_cf5e, __to_address_const_ASTNode, __to_address_const_AddOrSub128, __to_address_const_AddressType,
    __to_address_const_AllocatedOperand, __to_address_const_ArchShuffle, __to_address_const_BinaryOperation,
    __to_address_const_BoundedLoop, __to_address_const_BoundedPartialLoop, __to_address_const_BreakPoint,
    __to_address_const_BreakpointValues, __to_address_const_Chunk, __to_address_const_CompileType,
    __to_address_const_ConstantOperand, __to_address_const_CopyableAny, __to_address_const_CustomSpaceIndex,
    __to_address_const_DebugSideTableEntry, __to_address_const_DefaultExportKind,
    __to_address_const_DictionaryEntry_string, __to_address_const_DictionaryEntry_vector_i32,
    __to_address_const_DictionaryEntry_vector_u16, __to_address_const_DictionaryEntry_vector_u8,
    __to_address_const_DriverActionKind, __to_address_const_Edge, __to_address_const_EdgeKind,
    __to_address_const_ElementAccess, __to_address_const_ElementOfImplCorpusType, __to_address_const_FieldType,
    __to_address_const_Flag, __to_address_const_FlagAndName, __to_address_const_Float32Type,
    __to_address_const_Float64Type, __to_address_const_FunctionId, __to_address_const_FuzzExtMulPairwiseTree,
    __to_address_const_GenerationLimit, __to_address_const_GenericKind, __to_address_const_Handle_JSArray,
    __to_address_const_HeapEntry_ptr, __to_address_const_IRObject, __to_address_const_InstructionOperand,
    __to_address_const_LastEdgeAndCounter, __to_address_const_LoadWithToInt64Extension,
    __to_address_const_Local_String_, __to_address_const_MachInst2, __to_address_const_Matcher_Node_ptr,
    __to_address_const_MemoryAccess, __to_address_const_MicrotaskQueueTestConfig, __to_address_const_Node_ptr,
    __to_address_const_NonTrivial_i32, __to_address_const_Nullability, __to_address_const_NumberFormatSpan,
    __to_address_const_ObjectRequest, __to_address_const_OldLimit, __to_address_const_OpKind,
    __to_address_const_OverflowBinopOp, __to_address_const_ParameterType, __to_address_const_PureOperator,
    __to_address_const_RecursionGroup, __to_address_const_ScopeType, __to_address_const_SharedFlag,
    __to_address_const_ShuffleWithZeroInput, __to_address_const_SnapshotScopeId, __to_address_const_State,
    __to_address_const_StateTransition, __to_address_const_SubType, __to_address_const_SwizzleConstants,
    __to_address_const_Symbol_ptr, __to_address_const_SyntheticModuleKind, __to_address_const_Tagged_Object,
    __to_address_const_TestCaseData, __to_address_const_ThenSettleKind, __to_address_const_TrapHandlerStyle,
    __to_address_const_ValType, __to_address_const_Value, __to_address_const_WasmOpcode, __to_address_const_WasmValue,
    __to_address_const_Word32Type, __to_address_const_Word64Type, __to_address_const_WrapperKind,
    __to_address_const_WriteBarrierKind, __to_address_const_YoungLimit, __to_address_const_array_f32_16,
    __to_address_const_array_f32_8, __to_address_const_array_f64_8, __to_address_const_array_i16_16,
    __to_address_const_array_i32_4, __to_address_const_array_i8_32, __to_address_const_array_u16_16,
    __to_address_const_array_u8_16, __to_address_const_array_u8_32, __to_address_const_array_usize_12,
    __to_address_const_array_usize_4, __to_address_const_array_usize_8, __to_address_const_i16, __to_address_const_i8,
    __to_address_const_list_CopyableAny, __to_address_const_list_i32, __to_address_const_list_tuple_i8,
    __to_address_const_pair_f64_usize, __to_address_const_pair_string_ByteSize, __to_address_const_pair_string_usize,
    __to_address_const_pair_vector_i32_vector_i32, __to_address_const_tuple_CopyableAny,
    __to_address_const_tuple_array_i32_4, __to_address_const_tuple_bool, __to_address_const_tuple_const_i8_ptr_i32,
    __to_address_const_tuple_f64, __to_address_const_tuple_i32, __to_address_const_tuple_i32_i32_tuple_i32,
    __to_address_const_tuple_i32_i32_vector_u8, __to_address_const_tuple_i8, __to_address_const_tuple_list_CopyableAny,
    __to_address_const_tuple_list_i32_list_i32, __to_address_const_tuple_string,
    __to_address_const_tuple_string_CopyableAny, __to_address_const_tuple_string_string,
    __to_address_const_tuple_tuple_CopyableAny, __to_address_const_tuple_u32,
    __to_address_const_tuple_variant_Flag_Flag, __to_address_const_tuple_vector_i32_i32,
    __to_address_const_variant_Flag_Flag, __to_address_const_vector_Edge, __to_address_const_vector_i32,
    __to_address_const_vector_string, __to_address_d124, __to_address_d3a8, __to_address_d6f5, __to_address_d7cf,
    __to_address_d7e9, __to_address_d809, __to_address_da29, __to_address_da36, __to_address_dbbd, __to_address_dccb,
    __to_address_de57, __to_address_df81, __to_address_e57f, __to_address_e6c7, __to_address_e86d, __to_address_e9da,
    __to_address_ec60, __to_address_eceb, __to_address_ed3f, __to_address_ee56, __to_address_eff7, __to_address_f040,
    __to_address_f089, __to_address_f346, __to_address_f38d, __to_address_f3e2, __to_address_f526, __to_address_f619,
    __to_address_f766, __to_address_f79d, __to_address_fa57, __to_address_list_CopyableAny,
    __to_address_list_ElementOfImplCorpusType, __to_address_list_i32, __to_address_list_tuple_i8,
    __to_address_list_tuple_string_CopyableAny, __to_address_pair_const_UseCounterFeature_i32,
    __to_address_pair_const_i8_ptr_const_i8_ptr, __to_address_pair_f64_usize, __to_address_pair_string_ByteSize,
    __to_address_pair_string_usize, __to_address_pair_usize_i32, __to_address_pair_vector_i32_vector_i32,
    __to_address_tuple_CopyableAny, __to_address_tuple_CopyableAny_CopyableAny,
    __to_address_tuple_ElementOfImplCorpusType, __to_address_tuple_ElementOfImplCorpusType_u8,
    __to_address_tuple_array_i32_4, __to_address_tuple_bool, __to_address_tuple_const_i8_ptr_i32,
    __to_address_tuple_f64, __to_address_tuple_i32, __to_address_tuple_i32_i32_tuple_i32,
    __to_address_tuple_i32_i32_vector_u8, __to_address_tuple_i32_i32_vector_u8_bool, __to_address_tuple_i8,
    __to_address_tuple_list_CopyableAny, __to_address_tuple_list_i32_list_i32, __to_address_tuple_string,
    __to_address_tuple_string_CopyableAny, __to_address_tuple_string_string, __to_address_tuple_tuple_CopyableAny,
    __to_address_tuple_u32, __to_address_tuple_u8_ElementOfImplCorpusType, __to_address_tuple_variant_Flag_Flag,
    __to_address_tuple_vector_i32_i32, __to_address_variant_Flag_Flag, __to_address_vector_Edge,
    __to_address_vector_string,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_3bd7, pair_const_UseCounterFeature_i32, pair_f64_usize, pair_string_ByteSize, pair_string_Regexp_ptr,
    pair_vector_i32_vector_i32,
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
use crate::test_::unittests::copies::lib::map::__map_const_iterator_7125;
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

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_e88c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_83307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_7fe6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_cbfd3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_378a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_b220d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_iterator_0_ec0c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___bit_iterator_vector_bool_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___bit_iterator_vector_bool_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_dd8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_98ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_eb02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8d0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f6e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_46de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_back_insert_iterator_vector_u8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ac69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1482 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_029f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Iterator__0 {
    pub _empty: u8,
}

impl __unwrap_iter_impl___bit_iterator_vector_bool_0_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: __bit_iterator_vector_bool_0,
        __iter: __bit_iterator_vector_bool_0,
    ) -> __bit_iterator_vector_bool_0 {
        __iter
    }
}

impl __unwrap_iter_impl___bit_iterator_vector_bool_1_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: __bit_iterator_vector_bool_1,
        __iter: __bit_iterator_vector_bool_1,
    ) -> __bit_iterator_vector_bool_1 {
        __iter
    }
}

impl __unwrap_iter_impl_46de {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_vector_i32,
        __iter: back_insert_iterator_vector_i32,
    ) -> back_insert_iterator_vector_i32 {
        __iter
    }
}

impl __unwrap_iter_impl_back_insert_iterator_vector_u8_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_vector_u8,
        __iter: back_insert_iterator_vector_u8,
    ) -> back_insert_iterator_vector_u8 {
        __iter
    }
}

impl __unwrap_iter_impl_ac69 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_vector_u16,
        __iter: back_insert_iterator_vector_u16,
    ) -> back_insert_iterator_vector_u16 {
        __iter
    }
}

impl __unwrap_iter_impl_1482 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
        __iter: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
    ) -> reverse_iterator___wrap_iter_pair_usize_i32_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_029f {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_pair_usize_i32_ptr,
        __iter: reverse_iterator_pair_usize_i32_ptr,
    ) -> reverse_iterator_pair_usize_i32_ptr {
        __iter
    }
}

impl __Cr___unwrap_iter_impl_iterator_0_e88c1 {
    #[inline]
    pub unsafe fn __unwrap(__i: raw_hash_set_2a54_iterator) -> raw_hash_set_2a54_iterator { __i }
}

impl __Cr___unwrap_iter_impl_iterator_0_83307 {
    #[inline]
    pub unsafe fn __unwrap(__i: raw_hash_set_9456_iterator) -> raw_hash_set_9456_iterator { __i }
}

impl __Cr___unwrap_iter_impl_iterator_0_7fe6b {
    #[inline]
    pub unsafe fn __unwrap(__i: raw_hash_set_939e_iterator) -> raw_hash_set_939e_iterator { __i }
}

impl __Cr___unwrap_iter_impl_iterator_0_cbfd3 {
    #[inline]
    pub unsafe fn __unwrap(__i: raw_hash_set_ea0c_iterator) -> raw_hash_set_ea0c_iterator { __i }
}

impl __Cr___unwrap_iter_impl_iterator_0_378a0 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    ) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
        __i
    }
}

impl __Cr___unwrap_iter_impl_iterator_0_b220d {
    #[inline]
    pub unsafe fn __unwrap(
        __i: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    ) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
        __i
    }
}

impl __Cr___unwrap_iter_impl_iterator_0_ec0c0 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    ) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
        __i
    }
}

impl __unwrap_iter_impl___bit_iterator_vector_bool_0_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __bit_iterator_vector_bool_0) -> __bit_iterator_vector_bool_0 { __i }
}

impl __unwrap_iter_impl___bit_iterator_vector_bool_1_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __bit_iterator_vector_bool_1) -> __bit_iterator_vector_bool_1 { __i }
}

impl __unwrap_iter_impl_dd8d {
    #[inline]
    pub unsafe fn __unwrap(__i: __map_const_iterator_7d36) -> __map_const_iterator_7d36 { __i }
}

impl __unwrap_iter_impl_98ca {
    #[inline]
    pub unsafe fn __unwrap(__i: __map_const_iterator_7125) -> __map_const_iterator_7125 { __i }
}

impl __unwrap_iter_impl_eb02 {
    #[inline]
    pub unsafe fn __unwrap(__i: __tree_const_iterator_usize_1501) -> __tree_const_iterator_usize_1501 { __i }
}

impl __unwrap_iter_impl_8d0a {
    #[inline]
    pub unsafe fn __unwrap(__i: __tree_const_iterator_Node_ptr_cf3d) -> __tree_const_iterator_Node_ptr_cf3d { __i }
}

impl __unwrap_iter_impl_f6e1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __tree_const_iterator_void_ptr_6bc2) -> __tree_const_iterator_void_ptr_6bc2 { __i }
}

impl __unwrap_iter_impl_46de {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_vector_i32) -> back_insert_iterator_vector_i32 { __i }
}

impl __unwrap_iter_impl_back_insert_iterator_vector_u8_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_vector_u8) -> back_insert_iterator_vector_u8 { __i }
}

impl __unwrap_iter_impl_ac69 {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_vector_u16) -> back_insert_iterator_vector_u16 { __i }
}

impl __unwrap_iter_impl_1482 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
    ) -> reverse_iterator___wrap_iter_pair_usize_i32_ptr {
        __i
    }
}

impl __unwrap_iter_impl_029f {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_pair_usize_i32_ptr) -> reverse_iterator_pair_usize_i32_ptr { __i }
}

impl __unwrap_iter_impl_Iterator__0 {
    #[inline]
    pub unsafe fn __unwrap(__i: SparseBitVector_Iterator_) -> SparseBitVector_Iterator_ { __i }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_GenerationLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Value_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LastEdgeAndCounter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OldLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_TestCase_ptr_1_3d5a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_TestCase_ptr_1_902c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_TestCase_ptr_1_58755 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_TestCase_ptr_1_85402 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_YoungLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_GenerationLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_Value_ptr_1_4c4ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_LastEdgeAndCounter_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_OldLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_TestCase_ptr_1_14282 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_TestCase_ptr_1_71f85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_TestCase_ptr_1_230aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_TestCase_ptr_1_e5196 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_YoungLimit_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CustomSpaceIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2615 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6678 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e4f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3f47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1f8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Edge_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_State_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_StateTransition_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ASTNode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_IRObject_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_i16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_f64_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_f32_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_f32_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_i32_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_i16_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_i8_32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_u8_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_u8_32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_usize_12_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_usize_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_usize_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_array_u16_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_list_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_242e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_list_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_list_tuple_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1938 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7c5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_dedd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5e7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f0d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e5a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7631 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d711 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6219 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_504b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e8ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e38f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_f64_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_string_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_string_ByteSize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7c08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cb4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_bool_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7a0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d169 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8f9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6244 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e65e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_878e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d185 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5703 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1fd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ca4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b93c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7cdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_038e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d71d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c9a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cb42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_899b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_aae3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_653a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_array_i32_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8b51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e37e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2de2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_dc5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9412 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_94dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cd03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b5b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_783e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_94ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_string_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5fb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_baa1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_52be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_93f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6e74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6b20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e191 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c8b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b2ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_72f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ff90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_vector_i32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0f21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_tuple_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bd14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9ecd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fd33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_edd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_47e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4322 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3e58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b3f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fd34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7a24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5080 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_variant_Flag_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_vector_Edge_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_vector_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_vector_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Matcher_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_DefaultExportKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_DriverActionKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_EdgeKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_OpKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SyntheticModuleKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ThenSettleKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WrapperKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Local_String__ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Chunk_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_NonTrivial_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SharedFlag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ScopeType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ObjectRequest_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SnapshotScopeId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_FlagAndName_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Handle_JSArray_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_88ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_NumberFormatSpan_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_FunctionId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Tagged_Object_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ParameterType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_AllocatedOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ConstantOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ElementAccess_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_InstructionOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WriteBarrierKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_9b768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_20bf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_PureOperator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BinaryOperation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b329 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_MachInst2_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_MemoryAccess_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_AddOrSub128_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ArchShuffle_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BoundedLoop_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BoundedPartialLoop_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Float32Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Float64Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_OverflowBinopOp_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ShuffleWithZeroInput_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SwizzleConstants_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Word32Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Word64Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TestCaseData_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BreakPoint_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BreakpointValues_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_DebugSideTableEntry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_AddressType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CompileType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_const_Value_ptr_1_a3d20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d8da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_GenericKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Nullability_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TrapHandlerStyle_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WasmCodeRange_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WasmOpcode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WasmValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_FieldType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_RecursionGroup_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SubType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ValType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CustomSpaceIndex_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DictionaryEntry_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DictionaryEntry_vector_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DictionaryEntry_vector_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DictionaryEntry_vector_u16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ElementOfImplCorpusType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FuzzTest_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Input_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Edge_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_State_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_StateTransition_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ASTNode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_IRObject_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_State_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Thread_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_IndexValue_ptr_1_0a795 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_IndexValue_ptr_1_cdaa7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WalkState_bool_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WalkState_i32_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WalkState_Frag_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WalkState_Info_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WalkState_Regexp_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8a15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e5dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cdd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7104 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_18a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ea68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_i16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_path_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6dd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_27f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6dcc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_EdgeKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_OpKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f9be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_df55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_135c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d9c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_82b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_320d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_94f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d4d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2cdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1e55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2c67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2ea3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5bca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_80a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_114c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a4a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8153 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_Entry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_Value_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4665 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_63ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ac73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2609 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f59d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_086b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_ValType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b6cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Edge_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b4e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_raw_view_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5262 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_pair_usize_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_u16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_NonTrivial_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_01fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1ba9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Tagged_Object_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_GenericKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_WasmOpcode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_WasmValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_void_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_f64_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_f32_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_f32_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_i32_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_i16_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_i8_32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_u8_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_u8_32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_usize_12_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_usize_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_usize_8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_array_u16_16_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_list_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d88f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_list_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_list_tuple_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1f31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4a58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_80ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_92ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d1e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cb0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_97a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d50c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0b09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d748 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6f47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c81e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_f64_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_ByteSize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_32c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_usize_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_bool_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_const_i8_ptr_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_edce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_65a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c449 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3554 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7418 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3b30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6a4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d62e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5a9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c79f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3d86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cc1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cb32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8f25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_93ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_i32_i32_tuple_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c985 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_i32_i32_vector_u8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_array_i32_4_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_list_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_list_i32_list_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b538 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f9e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_abfb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bf8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d26a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fe57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1435 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_string_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_string_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6567 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2c2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_dc5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e16a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6d4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6592 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6638 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_69a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bb6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_variant_Flag_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_vector_i32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6b40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_tuple_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_a036 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2c4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9da9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1b89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_db64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d2d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_39ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_3a1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6909 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_18c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_8075 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_99f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_variant_Flag_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_Edge_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Matcher_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DefaultExportKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DriverActionKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DriverActionSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_EdgeKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_EdgeSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OpKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SourceModuleSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_StmtSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SyntheticModuleKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ThenSettleKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WrapperKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Local_String__ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Chunk_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_NonTrivial_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SharedFlag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ScopeType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ObjectRequest_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SnapshotScopeId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FlagAndName_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Handle_FixedArray_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Handle_JSArray_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_HeapEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MicrotaskQueueTestConfig_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_NumberFormatSpan_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FunctionId_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tagged_Object_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ParameterType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AllocatedOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ConstantOperand_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ElementAccess_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_573b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Instruction_ptr_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WriteBarrierKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SharedOperator_ptr_1_3d49f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SharedOperator_ptr_1_d3650 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PureOperator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BinaryOperation_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_LoadWithToInt64Extension_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MachInst2_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_MemoryAccess_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AddOrSub128_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ArchShuffle_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BoundedLoop_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BoundedPartialLoop_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Float32Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Float64Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OverflowBinopOp_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ShuffleWithZeroInput_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_158b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_0d97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c64e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SwizzleConstants_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Word32Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Word64Type_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TestCaseData_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Flag_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BreakPoint_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BreakpointValues_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_DebugSideTableEntry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AddressType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CompileType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FuzzBinopOp_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FuzzExtMulPairwiseTree_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_GenericKind_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Nullability_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TrapHandlerStyle_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmCodeRange_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmOpcode_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FieldType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Module_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_RecursionGroup_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SubType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ValType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_void_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_void_ptr_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_GenerationLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __unwrapped_iter: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_GenerationLimit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Value_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Value, __unwrapped_iter: *mut Value) -> *mut Value {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Value_Value_ptr_141_1c6d2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LastEdgeAndCounter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __unwrapped_iter: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LastEdgeAndCounter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OldLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __unwrapped_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OldLimit(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_58755 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __unwrapped_iter: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_TestCase_TestCase_ptr_141_6613e(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_3d5a3 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __unwrapped_iter: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_TestCase_TestCase_ptr_141_5c81b(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_902c8 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __unwrapped_iter: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_TestCase_TestCase_ptr_141_3823b(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_85402 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __unwrapped_iter: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_TestCase_TestCase_ptr_141_661b3(__orig_iter)))
    }
}

impl __unwrap_iter_impl_YoungLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __unwrapped_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_YoungLimit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_GenerationLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __unwrapped_iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_GenerationLimit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_LastEdgeAndCounter_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __unwrapped_iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_LastEdgeAndCounter(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_OldLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __unwrapped_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_OldLimit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_YoungLimit_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __unwrapped_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_YoungLimit(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_bool_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const bool, __unwrapped_iter: *const bool) -> *const bool {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_bool(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CustomSpaceIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CustomSpaceIndex,
        __unwrapped_iter: *const CustomSpaceIndex,
    ) -> *const CustomSpaceIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CustomSpaceIndex(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1f8a {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ElementOfImplCorpusType,
        __unwrapped_iter: *const ElementOfImplCorpusType,
    ) -> *const ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ElementOfImplCorpusType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const RegexpDFA_Edge,
        __unwrapped_iter: *const RegexpDFA_Edge,
    ) -> *const RegexpDFA_Edge {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Edge(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ASTNode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ASTNode, __unwrapped_iter: *const ASTNode) -> *const ASTNode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ASTNode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const i16, __unwrapped_iter: *const i16) -> *const i16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_i16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const i8, __unwrapped_iter: *const i8) -> *const i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_i8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_f64_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_f64_8,
        __unwrapped_iter: *const array_f64_8,
    ) -> *const array_f64_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_f64_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_f32_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_f32_16,
        __unwrapped_iter: *const array_f32_16,
    ) -> *const array_f32_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_f32_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_f32_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_f32_8,
        __unwrapped_iter: *const array_f32_8,
    ) -> *const array_f32_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_f32_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_i32_4,
        __unwrapped_iter: *const array_i32_4,
    ) -> *const array_i32_4 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_i32_4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_i16_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_i16_16,
        __unwrapped_iter: *const array_i16_16,
    ) -> *const array_i16_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_i16_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_i8_32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_i8_32,
        __unwrapped_iter: *const array_i8_32,
    ) -> *const array_i8_32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_i8_32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_u8_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_u8_16,
        __unwrapped_iter: *const array_u8_16,
    ) -> *const array_u8_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_u8_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_u8_32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_u8_32,
        __unwrapped_iter: *const array_u8_32,
    ) -> *const array_u8_32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_u8_32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_usize_12_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_usize_12,
        __unwrapped_iter: *const array_usize_12,
    ) -> *const array_usize_12 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_usize_12(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_usize_4_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_usize_4,
        __unwrapped_iter: *const array_usize_4,
    ) -> *const array_usize_4 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_usize_4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_usize_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_usize_8,
        __unwrapped_iter: *const array_usize_8,
    ) -> *const array_usize_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_usize_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_array_u16_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const array_u16_16,
        __unwrapped_iter: *const array_u16_16,
    ) -> *const array_u16_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_array_u16_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_bd14 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const variant_i8_ElementOfImplCorpusType,
        __unwrapped_iter: *const variant_i8_ElementOfImplCorpusType,
    ) -> *const variant_i8_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_2f63(__orig_iter)))
    }
}

impl __unwrap_iter_impl_edd2 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const variant_ElementOfImplCorpusType_i32,
        __unwrapped_iter: *const variant_ElementOfImplCorpusType_i32,
    ) -> *const variant_ElementOfImplCorpusType_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_8cf2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3e58 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const variant_ElementOfImplCorpusType_u32,
        __unwrapped_iter: *const variant_ElementOfImplCorpusType_u32,
    ) -> *const variant_ElementOfImplCorpusType_u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_e57f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const variant_Flag_Flag,
        __unwrapped_iter: *const variant_Flag_Flag,
    ) -> *const variant_Flag_Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_variant_Flag_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_DefaultExportKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DefaultExportKind,
        __unwrapped_iter: *const DefaultExportKind,
    ) -> *const DefaultExportKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_DefaultExportKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_DriverActionKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DriverActionKind,
        __unwrapped_iter: *const DriverActionKind,
    ) -> *const DriverActionKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_DriverActionKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const EdgeKind, __unwrapped_iter: *const EdgeKind) -> *const EdgeKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_EdgeKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const OpKind, __unwrapped_iter: *const OpKind) -> *const OpKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_OpKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SyntheticModuleKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SyntheticModuleKind,
        __unwrapped_iter: *const SyntheticModuleKind,
    ) -> *const SyntheticModuleKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SyntheticModuleKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ThenSettleKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ThenSettleKind,
        __unwrapped_iter: *const ThenSettleKind,
    ) -> *const ThenSettleKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ThenSettleKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WrapperKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const WrapperKind,
        __unwrapped_iter: *const WrapperKind,
    ) -> *const WrapperKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WrapperKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Local_String__ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Local_String_,
        __unwrapped_iter: *const Local_String_,
    ) -> *const Local_String_ {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Local_String_(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Chunk_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
        __unwrapped_iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Chunk(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const NonTrivial_i32,
        __unwrapped_iter: *const NonTrivial_i32,
    ) -> *const NonTrivial_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_NonTrivial_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SharedFlag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const SharedFlag, __unwrapped_iter: *const SharedFlag) -> *const SharedFlag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SharedFlag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ScopeType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ScopeIterator_ScopeType,
        __unwrapped_iter: *const ScopeIterator_ScopeType,
    ) -> *const ScopeIterator_ScopeType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ScopeType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ObjectRequest_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const InnerPointerResolutionTest_ObjectRequest,
        __unwrapped_iter: *const InnerPointerResolutionTest_ObjectRequest,
    ) -> *const InnerPointerResolutionTest_ObjectRequest {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ObjectRequest(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SnapshotScopeId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SnapshotScopeId,
        __unwrapped_iter: *const SnapshotScopeId,
    ) -> *const SnapshotScopeId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SnapshotScopeId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_FlagAndName_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const FlagAndName,
        __unwrapped_iter: *const FlagAndName,
    ) -> *const FlagAndName {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_FlagAndName(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Handle_JSArray_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Handle_JSArray,
        __unwrapped_iter: *const Handle_JSArray,
    ) -> *const Handle_JSArray {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Handle_JSArray(__orig_iter)))
    }
}

impl __unwrap_iter_impl_88ee {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const MicrotaskQueueTestConfig,
        __unwrapped_iter: *const MicrotaskQueueTestConfig,
    ) -> *const MicrotaskQueueTestConfig {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MicrotaskQueueTestConfig(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_NumberFormatSpan_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const NumberFormatSpan,
        __unwrapped_iter: *const NumberFormatSpan,
    ) -> *const NumberFormatSpan {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_NumberFormatSpan(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_FunctionId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Runtime_FunctionId,
        __unwrapped_iter: *const Runtime_FunctionId,
    ) -> *const Runtime_FunctionId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_FunctionId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Tagged_Object_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Tagged_Object,
        __unwrapped_iter: *const Tagged_Object,
    ) -> *const Tagged_Object {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Tagged_Object(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ParameterType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ParameterType,
        __unwrapped_iter: *const ParameterType,
    ) -> *const ParameterType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ParameterType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_AllocatedOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const AllocatedOperand,
        __unwrapped_iter: *const AllocatedOperand,
    ) -> *const AllocatedOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_AllocatedOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ConstantOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ConstantOperand,
        __unwrapped_iter: *const ConstantOperand,
    ) -> *const ConstantOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ConstantOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ElementAccess_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ElementAccess,
        __unwrapped_iter: *const ElementAccess,
    ) -> *const ElementAccess {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ElementAccess(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_InstructionOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const InstructionOperand,
        __unwrapped_iter: *const InstructionOperand,
    ) -> *const InstructionOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_InstructionOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WriteBarrierKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const WriteBarrierKind,
        __unwrapped_iter: *const WriteBarrierKind,
    ) -> *const WriteBarrierKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WriteBarrierKind(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_9b768 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SharedOperator,
        __unwrapped_iter: *const SharedOperator,
    ) -> *const SharedOperator {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_6c04f(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_20bf9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __unwrapped_iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_583ba(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_PureOperator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const PureOperator,
        __unwrapped_iter: *const PureOperator,
    ) -> *const PureOperator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_PureOperator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BinaryOperation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BinaryOperation,
        __unwrapped_iter: *const BinaryOperation,
    ) -> *const BinaryOperation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BinaryOperation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b329 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const LoadWithToInt64Extension,
        __unwrapped_iter: *const LoadWithToInt64Extension,
    ) -> *const LoadWithToInt64Extension {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_LoadWithToInt64Extension(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_MachInst2_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const MachInst2, __unwrapped_iter: *const MachInst2) -> *const MachInst2 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MachInst2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_MemoryAccess_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const MemoryAccess,
        __unwrapped_iter: *const MemoryAccess,
    ) -> *const MemoryAccess {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_MemoryAccess(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_AddOrSub128_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const AddOrSub128,
        __unwrapped_iter: *const AddOrSub128,
    ) -> *const AddOrSub128 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_AddOrSub128(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ArchShuffle_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ArchShuffle,
        __unwrapped_iter: *const ArchShuffle,
    ) -> *const ArchShuffle {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ArchShuffle(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BoundedLoop_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BoundedLoop,
        __unwrapped_iter: *const BoundedLoop,
    ) -> *const BoundedLoop {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BoundedLoop(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BoundedPartialLoop_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BoundedPartialLoop,
        __unwrapped_iter: *const BoundedPartialLoop,
    ) -> *const BoundedPartialLoop {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BoundedPartialLoop(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Float32Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Float32Type,
        __unwrapped_iter: *const Float32Type,
    ) -> *const Float32Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Float32Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Float64Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Float64Type,
        __unwrapped_iter: *const Float64Type,
    ) -> *const Float64Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Float64Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_OverflowBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const OverflowBinopOp,
        __unwrapped_iter: *const OverflowBinopOp,
    ) -> *const OverflowBinopOp {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_OverflowBinopOp(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ShuffleWithZeroInput_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ShuffleWithZeroInput,
        __unwrapped_iter: *const ShuffleWithZeroInput,
    ) -> *const ShuffleWithZeroInput {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ShuffleWithZeroInput(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SwizzleConstants_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const SwizzleConstants,
        __unwrapped_iter: *const SwizzleConstants,
    ) -> *const SwizzleConstants {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SwizzleConstants(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Word32Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Word32Type, __unwrapped_iter: *const Word32Type) -> *const Word32Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Word32Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Word64Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Word64Type, __unwrapped_iter: *const Word64Type) -> *const Word64Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Word64Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Flag, __unwrapped_iter: *const Flag) -> *const Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_AddressType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const AddressType,
        __unwrapped_iter: *const AddressType,
    ) -> *const AddressType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_AddressType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CompileType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CompileType,
        __unwrapped_iter: *const CompileType,
    ) -> *const CompileType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CompileType(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_const_Value_ptr_1_a3d20 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const DebugSideTable_Entry_Value,
        __unwrapped_iter: *const DebugSideTable_Entry_Value,
    ) -> *const DebugSideTable_Entry_Value {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_Value_Value_ptr_141_596dc(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d8da {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const FuzzExtMulPairwiseTree,
        __unwrapped_iter: *const FuzzExtMulPairwiseTree,
    ) -> *const FuzzExtMulPairwiseTree {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_FuzzExtMulPairwiseTree(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_GenericKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const GenericKind,
        __unwrapped_iter: *const GenericKind,
    ) -> *const GenericKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_GenericKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Nullability_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const Nullability,
        __unwrapped_iter: *const Nullability,
    ) -> *const Nullability {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Nullability(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_TrapHandlerStyle_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const TrapHandlerStyle,
        __unwrapped_iter: *const TrapHandlerStyle,
    ) -> *const TrapHandlerStyle {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_TrapHandlerStyle(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WasmCodeRange_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const WasmCodeRange,
        __unwrapped_iter: *const WasmCodeRange,
    ) -> *const WasmCodeRange {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WasmCodeRange(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WasmOpcode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const WasmOpcode, __unwrapped_iter: *const WasmOpcode) -> *const WasmOpcode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WasmOpcode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const WasmValue, __unwrapped_iter: *const WasmValue) -> *const WasmValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WasmValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_FieldType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const FieldType, __unwrapped_iter: *const FieldType) -> *const FieldType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_FieldType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ValType, __unwrapped_iter: *const ValType) -> *const ValType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ValType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CustomSpaceIndex_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CustomSpaceIndex,
        __unwrapped_iter: *mut CustomSpaceIndex,
    ) -> *mut CustomSpaceIndex {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CustomSpaceIndex(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut CopyableAny, __unwrapped_iter: *mut CopyableAny) -> *mut CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DictionaryEntry_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DictionaryEntry_string,
        __unwrapped_iter: *mut DictionaryEntry_string,
    ) -> *mut DictionaryEntry_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DictionaryEntry_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DictionaryEntry_vector_i32,
        __unwrapped_iter: *mut DictionaryEntry_vector_i32,
    ) -> *mut DictionaryEntry_vector_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DictionaryEntry_vector_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DictionaryEntry_vector_u8,
        __unwrapped_iter: *mut DictionaryEntry_vector_u8,
    ) -> *mut DictionaryEntry_vector_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DictionaryEntry_vector_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_u16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DictionaryEntry_vector_u16,
        __unwrapped_iter: *mut DictionaryEntry_vector_u16,
    ) -> *mut DictionaryEntry_vector_u16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DictionaryEntry_vector_u16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ElementOfImplCorpusType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ElementOfImplCorpusType,
        __unwrapped_iter: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ElementOfImplCorpusType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FuzzTest_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut FuzzTest,
        __unwrapped_iter: *mut *mut FuzzTest,
    ) -> *mut *mut FuzzTest {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FuzzTest_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Input_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut FuzzTestFuzzerImpl_Input,
        __unwrapped_iter: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> *mut *mut FuzzTestFuzzerImpl_Input {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Input_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut RegexpDFA_Edge,
        __unwrapped_iter: *mut RegexpDFA_Edge,
    ) -> *mut RegexpDFA_Edge {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Edge(__orig_iter)))
    }
}

impl __unwrap_iter_impl_State_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut RegexpDFA_State,
        __unwrapped_iter: *mut RegexpDFA_State,
    ) -> *mut RegexpDFA_State {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_State(__orig_iter)))
    }
}

impl __unwrap_iter_impl_StateTransition_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut RegexpDFA_State_StateTransition,
        __unwrapped_iter: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_StateTransition(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ASTNode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ASTNode, __unwrapped_iter: *mut ASTNode) -> *mut ASTNode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ASTNode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_IRObject_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut IRObject, __unwrapped_iter: *mut IRObject) -> *mut IRObject {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_IRObject(__orig_iter)))
    }
}

impl __unwrap_iter_impl_State_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut DFA_State,
        __unwrapped_iter: *mut *mut *mut DFA_State,
    ) -> *mut *mut *mut DFA_State {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_State_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Thread_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut NFA_Thread,
        __unwrapped_iter: *mut *mut NFA_Thread,
    ) -> *mut *mut NFA_Thread {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Thread_ptr(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_IndexValue_ptr_1_0a795 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SparseArray_i32_IndexValue,
        __unwrapped_iter: *mut SparseArray_i32_IndexValue,
    ) -> *mut SparseArray_i32_IndexValue {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_IndexValue_IndexValue_ptr_141_2cd21(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_IndexValue_ptr_1_cdaa7 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SparseArray_Thread_ptr_IndexValue,
        __unwrapped_iter: *mut SparseArray_Thread_ptr_IndexValue,
    ) -> *mut SparseArray_Thread_ptr_IndexValue {
        __orig_iter
            .offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_IndexValue_IndexValue_ptr_141_42699(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WalkState_bool_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WalkState_bool,
        __unwrapped_iter: *mut *mut WalkState_bool,
    ) -> *mut *mut WalkState_bool {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WalkState_bool_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WalkState_i32_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WalkState_i32,
        __unwrapped_iter: *mut *mut WalkState_i32,
    ) -> *mut *mut WalkState_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WalkState_i32_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WalkState_Frag_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WalkState_Frag,
        __unwrapped_iter: *mut *mut WalkState_Frag,
    ) -> *mut *mut WalkState_Frag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WalkState_Frag_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WalkState_Info_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WalkState_Info_ptr,
        __unwrapped_iter: *mut *mut WalkState_Info_ptr,
    ) -> *mut *mut WalkState_Info_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WalkState_Info_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WalkState_Regexp_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut WalkState_Regexp_ptr,
        __unwrapped_iter: *mut *mut WalkState_Regexp_ptr,
    ) -> *mut *mut WalkState_Regexp_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WalkState_Regexp_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut i16, __unwrapped_iter: *mut i16) -> *mut i16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_i16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut i8, __unwrapped_iter: *mut i8) -> *mut i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_i8_i8_ptr_141_6f51d(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter_i8_ptr, __unwrapped_iter: *mut i8) -> __wrap_iter_i8_ptr {
        __orig_iter.__Cr_op_add_isize_const_25494(rt::ptr_diff(
            __unwrapped_iter,
            __to_address___wrap_iter_i8_ptr_0(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_8a15 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_b997,
        __unwrapped_iter: *const BasicMember_GCed_50b4,
    ) -> __wrap_iter_b997 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_57aa(__orig_iter)))
    }
}

impl __unwrap_iter_impl_e5dc {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_CopyableAny_ptr,
        __unwrapped_iter: *const CopyableAny,
    ) -> __wrap_iter_const_CopyableAny_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_ee56(__orig_iter)))
    }
}

impl __unwrap_iter_impl_cdd6 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_DictionaryEntry_string_ptr,
        __unwrapped_iter: *const DictionaryEntry_string,
    ) -> __wrap_iter_const_DictionaryEntry_string_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_d124(__orig_iter)))
    }
}

impl __unwrap_iter_impl_7104 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_761e,
        __unwrapped_iter: *const DictionaryEntry_vector_i32,
    ) -> __wrap_iter_761e {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_2873(__orig_iter)))
    }
}

impl __unwrap_iter_impl_18a7 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_37a1,
        __unwrapped_iter: *const DictionaryEntry_vector_u8,
    ) -> __wrap_iter_37a1 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_2396(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ea68 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_85cb,
        __unwrapped_iter: *const DictionaryEntry_vector_u16,
    ) -> __wrap_iter_85cb {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_7a5d(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_i32_ptr,
        __unwrapped_iter: *const i32,
    ) -> __wrap_iter_const_i32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_i32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_i16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_i16_ptr,
        __unwrapped_iter: *const i16,
    ) -> __wrap_iter_const_i16_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_i16_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_u32_ptr,
        __unwrapped_iter: *const u32,
    ) -> __wrap_iter_const_u32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_u32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_u16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_const_u16_ptr_b8fd7,
        __unwrapped_iter: *const u16,
    ) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_u16_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_27f9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_DefaultExportKind_ptr,
        __unwrapped_iter: *const DefaultExportKind,
    ) -> __wrap_iter_const_DefaultExportKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_64a7(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6dcc {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_DriverActionKind_ptr,
        __unwrapped_iter: *const DriverActionKind,
    ) -> __wrap_iter_const_DriverActionKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_c4f5(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_EdgeKind_ptr,
        __unwrapped_iter: *const EdgeKind,
    ) -> __wrap_iter_const_EdgeKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_EdgeKind_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_OpKind_ptr,
        __unwrapped_iter: *const OpKind,
    ) -> __wrap_iter_const_OpKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_OpKind_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f9be {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_SyntheticModuleKind_ptr,
        __unwrapped_iter: *const SyntheticModuleKind,
    ) -> __wrap_iter_const_SyntheticModuleKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_ae6f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_df55 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_ThenSettleKind_ptr,
        __unwrapped_iter: *const ThenSettleKind,
    ) -> __wrap_iter_const_ThenSettleKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_0f03(__orig_iter)))
    }
}

impl __unwrap_iter_impl_135c {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_WrapperKind_ptr,
        __unwrapped_iter: *const WrapperKind,
    ) -> __wrap_iter_const_WrapperKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_7c77(__orig_iter)))
    }
}

impl __unwrap_iter_impl_4665 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_GenericKind_ptr,
        __unwrapped_iter: *const GenericKind,
    ) -> __wrap_iter_const_GenericKind_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_0e3b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_63ac {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_Nullability_ptr,
        __unwrapped_iter: *const Nullability,
    ) -> __wrap_iter_const_Nullability_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_1fd2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f59d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_WasmOpcode_ptr,
        __unwrapped_iter: *const WasmOpcode,
    ) -> __wrap_iter_const_WasmOpcode_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_5e70(__orig_iter)))
    }
}

impl __unwrap_iter_impl_086b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_FieldType_ptr,
        __unwrapped_iter: *const FieldType,
    ) -> __wrap_iter_const_FieldType_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_5c84(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_const_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_ValType_ptr,
        __unwrapped_iter: *const ValType,
    ) -> __wrap_iter_const_ValType_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_const_ValType_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b6cf {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_HeapBase_ptr_ptr,
        __unwrapped_iter: *const *mut HeapBase,
    ) -> __wrap_iter_const_HeapBase_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_fa57(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Edge_ptr,
        __unwrapped_iter: *mut RegexpDFA_Edge,
    ) -> __wrap_iter_Edge_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Edge_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_pair_usize_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_pair_usize_i32_ptr,
        __unwrapped_iter: *mut pair_usize_i32,
    ) -> __wrap_iter_pair_usize_i32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_pair_usize_i32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_u16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_u16_ptr_d44c5,
        __unwrapped_iter: *mut u16,
    ) -> __Cr___wrap_iter_u16_ptr_d44c5 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_u16_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_NonTrivial_i32_ptr,
        __unwrapped_iter: *mut NonTrivial_i32,
    ) -> __wrap_iter_NonTrivial_i32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_NonTrivial_i32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1ba9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Handle_FixedArray_ptr,
        __unwrapped_iter: *mut Handle_FixedArray,
    ) -> __wrap_iter_Handle_FixedArray_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_a018(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_void_ptr_ptr,
        __unwrapped_iter: *mut *mut rt::c_void,
    ) -> __wrap_iter_void_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_void_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_f64_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_f64_8, __unwrapped_iter: *mut array_f64_8) -> *mut array_f64_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_f64_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_f32_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_f32_16, __unwrapped_iter: *mut array_f32_16) -> *mut array_f32_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_f32_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_f32_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_f32_8, __unwrapped_iter: *mut array_f32_8) -> *mut array_f32_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_f32_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_i32_4, __unwrapped_iter: *mut array_i32_4) -> *mut array_i32_4 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_i32_4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_i16_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_i16_16, __unwrapped_iter: *mut array_i16_16) -> *mut array_i16_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_i16_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_i8_32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_i8_32, __unwrapped_iter: *mut array_i8_32) -> *mut array_i8_32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_i8_32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_u8_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_u8_16, __unwrapped_iter: *mut array_u8_16) -> *mut array_u8_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_u8_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_u8_32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_u8_32, __unwrapped_iter: *mut array_u8_32) -> *mut array_u8_32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_u8_32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_usize_12_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut array_usize_12,
        __unwrapped_iter: *mut array_usize_12,
    ) -> *mut array_usize_12 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_usize_12(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_usize_4_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut array_usize_4,
        __unwrapped_iter: *mut array_usize_4,
    ) -> *mut array_usize_4 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_usize_4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_usize_8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut array_usize_8,
        __unwrapped_iter: *mut array_usize_8,
    ) -> *mut array_usize_8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_usize_8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_array_u16_16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut array_u16_16, __unwrapped_iter: *mut array_u16_16) -> *mut array_u16_16 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_array_u16_16(__orig_iter)))
    }
}

impl __unwrap_iter_impl_list_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_CopyableAny,
        __unwrapped_iter: *mut list_CopyableAny,
    ) -> *mut list_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_list_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d88f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_ElementOfImplCorpusType,
        __unwrapped_iter: *mut list_ElementOfImplCorpusType,
    ) -> *mut list_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_list_ElementOfImplCorpusType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_list_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_i32, __unwrapped_iter: *mut list_i32) -> *mut list_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_list_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_list_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_tuple_i8,
        __unwrapped_iter: *mut list_tuple_i8,
    ) -> *mut list_tuple_i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_list_tuple_i8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1f31 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_db77, __unwrapped_iter: *mut list_db77) -> *mut list_db77 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f766(__orig_iter)))
    }
}

impl __unwrap_iter_impl_4a58 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_tuple_ElementOfImplCorpusType_u8,
        __unwrapped_iter: *mut list_tuple_ElementOfImplCorpusType_u8,
    ) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_46df(__orig_iter)))
    }
}

impl __unwrap_iter_impl_80ac {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_6dd3, __unwrapped_iter: *mut list_6dd3) -> *mut list_6dd3 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_b075(__orig_iter)))
    }
}

impl __unwrap_iter_impl_92ee {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_tuple_string_CopyableAny,
        __unwrapped_iter: *mut list_tuple_string_CopyableAny,
    ) -> *mut list_tuple_string_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_list_tuple_string_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d1e8 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_ff33, __unwrapped_iter: *mut list_ff33) -> *mut list_ff33 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1e71(__orig_iter)))
    }
}

impl __unwrap_iter_impl_cb0c {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_98dd, __unwrapped_iter: *mut list_98dd) -> *mut list_98dd {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_82d3(__orig_iter)))
    }
}

impl __unwrap_iter_impl_97a1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_c7b7, __unwrapped_iter: *mut list_c7b7) -> *mut list_c7b7 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_cc72(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d50c {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_c801, __unwrapped_iter: *mut list_c801) -> *mut list_c801 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1841(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0b09 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut list_tuple_u8_ElementOfImplCorpusType,
        __unwrapped_iter: *mut list_tuple_u8_ElementOfImplCorpusType,
    ) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_8c6b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d748 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut list_24c3, __unwrapped_iter: *mut list_24c3) -> *mut list_24c3 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_da29(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6f47 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_const_i8_ptr_const_i8_ptr,
        __unwrapped_iter: *mut pair_const_i8_ptr_const_i8_ptr,
    ) -> *mut pair_const_i8_ptr_const_i8_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_const_i8_ptr_const_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c81e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_const_UseCounterFeature_i32,
        __unwrapped_iter: *mut pair_const_UseCounterFeature_i32,
    ) -> *mut pair_const_UseCounterFeature_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_const_UseCounterFeature_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_f64_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_f64_usize,
        __unwrapped_iter: *mut pair_f64_usize,
    ) -> *mut pair_f64_usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_f64_usize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_usize,
        __unwrapped_iter: *mut pair_string_usize,
    ) -> *mut pair_string_usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_usize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_ByteSize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_ByteSize,
        __unwrapped_iter: *mut pair_string_ByteSize,
    ) -> *mut pair_string_ByteSize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_ByteSize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_vector_i32_vector_i32,
        __unwrapped_iter: *mut pair_vector_i32_vector_i32,
    ) -> *mut pair_vector_i32_vector_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_vector_i32_vector_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_32c0 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut pair_3bd7, __unwrapped_iter: *mut pair_3bd7) -> *mut pair_3bd7 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_643e(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_usize_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_usize_i32,
        __unwrapped_iter: *mut pair_usize_i32,
    ) -> *mut pair_usize_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_usize_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_bool_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_bool, __unwrapped_iter: *mut tuple_bool) -> *mut tuple_bool {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_bool(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_i8, __unwrapped_iter: *mut tuple_i8) -> *mut tuple_i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_i8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_const_i8_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_const_i8_ptr_i32,
        __unwrapped_iter: *mut tuple_const_i8_ptr_i32,
    ) -> *mut tuple_const_i8_ptr_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_const_i8_ptr_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_f64_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_f64, __unwrapped_iter: *mut tuple_f64) -> *mut tuple_f64 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_f64(__orig_iter)))
    }
}

impl __unwrap_iter_impl_edce {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_CopyableAny_7dda,
        __unwrapped_iter: *mut tuple_CopyableAny_7dda,
    ) -> *mut tuple_CopyableAny_7dda {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_4b13(__orig_iter)))
    }
}

impl __unwrap_iter_impl_65a2 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_CopyableAny_aefe,
        __unwrapped_iter: *mut tuple_CopyableAny_aefe,
    ) -> *mut tuple_CopyableAny_aefe {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_87f1(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c449 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_CopyableAny_CopyableAny,
        __unwrapped_iter: *mut tuple_CopyableAny_CopyableAny,
    ) -> *mut tuple_CopyableAny_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_CopyableAny_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_CopyableAny,
        __unwrapped_iter: *mut tuple_CopyableAny,
    ) -> *mut tuple_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3554 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_b38f, __unwrapped_iter: *mut tuple_b38f) -> *mut tuple_b38f {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_928f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_7418 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_1705, __unwrapped_iter: *mut tuple_1705) -> *mut tuple_1705 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_3b1b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3b30 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_c20e, __unwrapped_iter: *mut tuple_c20e) -> *mut tuple_c20e {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_4a46(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6a4f {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_5abf, __unwrapped_iter: *mut tuple_5abf) -> *mut tuple_5abf {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_d7e9(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d62e {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_8723, __unwrapped_iter: *mut tuple_8723) -> *mut tuple_8723 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_a1f4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5a9a {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_59c5, __unwrapped_iter: *mut tuple_59c5) -> *mut tuple_59c5 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7c26(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c79f {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_cefd, __unwrapped_iter: *mut tuple_cefd) -> *mut tuple_cefd {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_df81(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3d86 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_225c, __unwrapped_iter: *mut tuple_225c) -> *mut tuple_225c {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f38d(__orig_iter)))
    }
}

impl __unwrap_iter_impl_cc1c {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_292b, __unwrapped_iter: *mut tuple_292b) -> *mut tuple_292b {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_b568(__orig_iter)))
    }
}

impl __unwrap_iter_impl_cb32 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_ElementOfImplCorpusType_u8,
        __unwrapped_iter: *mut tuple_ElementOfImplCorpusType_u8,
    ) -> *mut tuple_ElementOfImplCorpusType_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_ElementOfImplCorpusType_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_8f25 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_ElementOfImplCorpusType,
        __unwrapped_iter: *mut tuple_ElementOfImplCorpusType,
    ) -> *mut tuple_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_ElementOfImplCorpusType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_93ce {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __unwrapped_iter: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1d37(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_i32_i32_tuple_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_i32_i32_tuple_i32,
        __unwrapped_iter: *mut tuple_i32_i32_tuple_i32,
    ) -> *mut tuple_i32_i32_tuple_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_i32_i32_tuple_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c985 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_i32_i32_vector_u8_bool,
        __unwrapped_iter: *mut tuple_i32_i32_vector_u8_bool,
    ) -> *mut tuple_i32_i32_vector_u8_bool {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_i32_i32_vector_u8_bool(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_i32_i32_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_i32_i32_vector_u8,
        __unwrapped_iter: *mut tuple_i32_i32_vector_u8,
    ) -> *mut tuple_i32_i32_vector_u8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_i32_i32_vector_u8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_i32, __unwrapped_iter: *mut tuple_i32) -> *mut tuple_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_array_i32_4,
        __unwrapped_iter: *mut tuple_array_i32_4,
    ) -> *mut tuple_array_i32_4 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_array_i32_4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_list_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_list_CopyableAny,
        __unwrapped_iter: *mut tuple_list_CopyableAny,
    ) -> *mut tuple_list_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_list_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_list_i32_list_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_list_i32_list_i32,
        __unwrapped_iter: *mut tuple_list_i32_list_i32,
    ) -> *mut tuple_list_i32_list_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_list_i32_list_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_b538 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_fff1, __unwrapped_iter: *mut tuple_fff1) -> *mut tuple_fff1 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_73c7(__orig_iter)))
    }
}

impl __unwrap_iter_impl_f9e1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_list_tuple_string_CopyableAny,
        __unwrapped_iter: *mut tuple_list_tuple_string_CopyableAny,
    ) -> *mut tuple_list_tuple_string_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1d9b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_abfb {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_4b37, __unwrapped_iter: *mut tuple_4b37) -> *mut tuple_4b37 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f526(__orig_iter)))
    }
}

impl __unwrap_iter_impl_bf8d {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_7018, __unwrapped_iter: *mut tuple_7018) -> *mut tuple_7018 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9387(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d26a {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_a178, __unwrapped_iter: *mut tuple_a178) -> *mut tuple_a178 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_dbbd(__orig_iter)))
    }
}

impl __unwrap_iter_impl_fe57 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_5bd2, __unwrapped_iter: *mut tuple_5bd2) -> *mut tuple_5bd2 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_50c8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1435 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_44cc, __unwrapped_iter: *mut tuple_44cc) -> *mut tuple_44cc {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_de57(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_string_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_string_CopyableAny,
        __unwrapped_iter: *mut tuple_string_CopyableAny,
    ) -> *mut tuple_string_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_string_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_string_string,
        __unwrapped_iter: *mut tuple_string_string,
    ) -> *mut tuple_string_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_string_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_string, __unwrapped_iter: *mut tuple_string) -> *mut tuple_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6567 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_8356, __unwrapped_iter: *mut tuple_8356) -> *mut tuple_8356 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_15ea(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_tuple_CopyableAny,
        __unwrapped_iter: *mut tuple_tuple_CopyableAny,
    ) -> *mut tuple_tuple_CopyableAny {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_tuple_CopyableAny(__orig_iter)))
    }
}

impl __unwrap_iter_impl_2c2c {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_tuple_ElementOfImplCorpusType,
        __unwrapped_iter: *mut tuple_tuple_ElementOfImplCorpusType,
    ) -> *mut tuple_tuple_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_a88f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_dc5f {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_59d1, __unwrapped_iter: *mut tuple_59d1) -> *mut tuple_59d1 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_25e9(__orig_iter)))
    }
}

impl __unwrap_iter_impl_e16a {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_07ea, __unwrapped_iter: *mut tuple_07ea) -> *mut tuple_07ea {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9c7b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6d4e {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_e895, __unwrapped_iter: *mut tuple_e895) -> *mut tuple_e895 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_45ff(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6592 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_7caf, __unwrapped_iter: *mut tuple_7caf) -> *mut tuple_7caf {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7adf(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6638 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_8365, __unwrapped_iter: *mut tuple_8365) -> *mut tuple_8365 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1c4f(__orig_iter)))
    }
}

impl __unwrap_iter_impl_69a8 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_d73d, __unwrapped_iter: *mut tuple_d73d) -> *mut tuple_d73d {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_96c8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_bb6d {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_f893, __unwrapped_iter: *mut tuple_f893) -> *mut tuple_f893 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ec60(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_variant_Flag_Flag,
        __unwrapped_iter: *mut tuple_variant_Flag_Flag,
    ) -> *mut tuple_variant_Flag_Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_variant_Flag_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_vector_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_vector_i32_i32,
        __unwrapped_iter: *mut tuple_vector_i32_i32,
    ) -> *mut tuple_vector_i32_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_vector_i32_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6b40 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_u8_ElementOfImplCorpusType,
        __unwrapped_iter: *mut tuple_u8_ElementOfImplCorpusType,
    ) -> *mut tuple_u8_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_u8_ElementOfImplCorpusType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_tuple_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut tuple_u32, __unwrapped_iter: *mut tuple_u32) -> *mut tuple_u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_tuple_u32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_a036 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_i8_ElementOfImplCorpusType,
        __unwrapped_iter: *mut variant_i8_ElementOfImplCorpusType,
    ) -> *mut variant_i8_ElementOfImplCorpusType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_eff7(__orig_iter)))
    }
}

impl __unwrap_iter_impl_2c4d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_CopyableAny_dc04,
        __unwrapped_iter: *mut variant_CopyableAny_dc04,
    ) -> *mut variant_CopyableAny_dc04 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_4e9b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9da9 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_CopyableAny_f486,
        __unwrapped_iter: *mut variant_CopyableAny_f486,
    ) -> *mut variant_CopyableAny_f486 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_4ca7(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1b89 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_ede0, __unwrapped_iter: *mut variant_ede0) -> *mut variant_ede0 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9f50(__orig_iter)))
    }
}

impl __unwrap_iter_impl_db64 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_ElementOfImplCorpusType_i32,
        __unwrapped_iter: *mut variant_ElementOfImplCorpusType_i32,
    ) -> *mut variant_ElementOfImplCorpusType_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9af9(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d2d2 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_d3fa, __unwrapped_iter: *mut variant_d3fa) -> *mut variant_d3fa {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_1a79(__orig_iter)))
    }
}

impl __unwrap_iter_impl_39ff {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_e1d0, __unwrapped_iter: *mut variant_e1d0) -> *mut variant_e1d0 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_a8fa(__orig_iter)))
    }
}

impl __unwrap_iter_impl_3a1f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_ElementOfImplCorpusType_u32,
        __unwrapped_iter: *mut variant_ElementOfImplCorpusType_u32,
    ) -> *mut variant_ElementOfImplCorpusType_u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7c9e(__orig_iter)))
    }
}

impl __unwrap_iter_impl_6909 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_09ab, __unwrapped_iter: *mut variant_09ab) -> *mut variant_09ab {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_f346(__orig_iter)))
    }
}

impl __unwrap_iter_impl_18c9 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_00fe, __unwrapped_iter: *mut variant_00fe) -> *mut variant_00fe {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_9434(__orig_iter)))
    }
}

impl __unwrap_iter_impl_8075 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_37e9, __unwrapped_iter: *mut variant_37e9) -> *mut variant_37e9 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_2ca4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_99f9 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut variant_1f78, __unwrapped_iter: *mut variant_1f78) -> *mut variant_1f78 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_b1c4(__orig_iter)))
    }
}

impl __unwrap_iter_impl_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_Flag_Flag,
        __unwrapped_iter: *mut variant_Flag_Flag,
    ) -> *mut variant_Flag_Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_variant_Flag_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut vector_Edge, __unwrapped_iter: *mut vector_Edge) -> *mut vector_Edge {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_Edge(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut vector_i32, __unwrapped_iter: *mut vector_i32) -> *mut vector_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut vector_string,
        __unwrapped_iter: *mut vector_string,
    ) -> *mut vector_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Matcher_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Matcher_Node_ptr,
        __unwrapped_iter: *mut Matcher_Node_ptr,
    ) -> *mut Matcher_Node_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Matcher_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DefaultExportKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DefaultExportKind,
        __unwrapped_iter: *mut DefaultExportKind,
    ) -> *mut DefaultExportKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DefaultExportKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DriverActionKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DriverActionKind,
        __unwrapped_iter: *mut DriverActionKind,
    ) -> *mut DriverActionKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DriverActionKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DriverActionSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DriverActionSpec,
        __unwrapped_iter: *mut DriverActionSpec,
    ) -> *mut DriverActionSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DriverActionSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut EdgeKind, __unwrapped_iter: *mut EdgeKind) -> *mut EdgeKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_EdgeKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_EdgeSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut EdgeSpec, __unwrapped_iter: *mut EdgeSpec) -> *mut EdgeSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_EdgeSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut OpKind, __unwrapped_iter: *mut OpKind) -> *mut OpKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OpKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SourceModuleSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SourceModuleSpec,
        __unwrapped_iter: *mut SourceModuleSpec,
    ) -> *mut SourceModuleSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SourceModuleSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_StmtSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut StmtSpec, __unwrapped_iter: *mut StmtSpec) -> *mut StmtSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_StmtSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SyntheticModuleKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SyntheticModuleKind,
        __unwrapped_iter: *mut SyntheticModuleKind,
    ) -> *mut SyntheticModuleKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SyntheticModuleKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ThenSettleKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ThenSettleKind,
        __unwrapped_iter: *mut ThenSettleKind,
    ) -> *mut ThenSettleKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ThenSettleKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WrapperKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut WrapperKind, __unwrapped_iter: *mut WrapperKind) -> *mut WrapperKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WrapperKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Local_String__ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Local_String_,
        __unwrapped_iter: *mut Local_String_,
    ) -> *mut Local_String_ {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Local_String_(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Chunk_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
        __unwrapped_iter: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_Chunk_Chunk_ptr_141_92ffa(__orig_iter)))
    }
}

impl __unwrap_iter_impl_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut NonTrivial_i32,
        __unwrapped_iter: *mut NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_NonTrivial_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SharedFlag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut SharedFlag, __unwrapped_iter: *mut SharedFlag) -> *mut SharedFlag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SharedFlag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ScopeType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ScopeIterator_ScopeType,
        __unwrapped_iter: *mut ScopeIterator_ScopeType,
    ) -> *mut ScopeIterator_ScopeType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ScopeType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ObjectRequest_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut InnerPointerResolutionTest_ObjectRequest,
        __unwrapped_iter: *mut InnerPointerResolutionTest_ObjectRequest,
    ) -> *mut InnerPointerResolutionTest_ObjectRequest {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ObjectRequest(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SnapshotScopeId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SnapshotScopeId,
        __unwrapped_iter: *mut SnapshotScopeId,
    ) -> *mut SnapshotScopeId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SnapshotScopeId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FlagAndName_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut FlagAndName, __unwrapped_iter: *mut FlagAndName) -> *mut FlagAndName {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FlagAndName(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Handle_FixedArray_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Handle_FixedArray,
        __unwrapped_iter: *mut Handle_FixedArray,
    ) -> *mut Handle_FixedArray {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Handle_FixedArray(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Handle_JSArray_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Handle_JSArray,
        __unwrapped_iter: *mut Handle_JSArray,
    ) -> *mut Handle_JSArray {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Handle_JSArray(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_HeapEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut HeapEntry,
        __unwrapped_iter: *const *mut HeapEntry,
    ) -> *const *mut HeapEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_HeapEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MicrotaskQueueTestConfig_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut MicrotaskQueueTestConfig,
        __unwrapped_iter: *mut MicrotaskQueueTestConfig,
    ) -> *mut MicrotaskQueueTestConfig {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MicrotaskQueueTestConfig(__orig_iter)))
    }
}

impl __unwrap_iter_impl_NumberFormatSpan_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut NumberFormatSpan,
        __unwrapped_iter: *mut NumberFormatSpan,
    ) -> *mut NumberFormatSpan {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_NumberFormatSpan(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FunctionId_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Runtime_FunctionId,
        __unwrapped_iter: *mut Runtime_FunctionId,
    ) -> *mut Runtime_FunctionId {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FunctionId(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tagged_Object_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Tagged_Object,
        __unwrapped_iter: *mut Tagged_Object,
    ) -> *mut Tagged_Object {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Tagged_Object(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ParameterType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ParameterType,
        __unwrapped_iter: *mut ParameterType,
    ) -> *mut ParameterType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ParameterType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AllocatedOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AllocatedOperand,
        __unwrapped_iter: *mut AllocatedOperand,
    ) -> *mut AllocatedOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AllocatedOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ConstantOperand_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ConstantOperand,
        __unwrapped_iter: *mut ConstantOperand,
    ) -> *mut ConstantOperand {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ConstantOperand(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ElementAccess_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ElementAccess,
        __unwrapped_iter: *mut ElementAccess,
    ) -> *mut ElementAccess {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ElementAccess(__orig_iter)))
    }
}

impl __unwrap_iter_impl_573b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut FrameStateDescriptor,
        __unwrapped_iter: *mut *mut *mut FrameStateDescriptor,
    ) -> *mut *mut *mut FrameStateDescriptor {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FrameStateDescriptor_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Instruction_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut *mut Instruction,
        __unwrapped_iter: *mut *mut *mut Instruction,
    ) -> *mut *mut *mut Instruction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Instruction_ptr_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WriteBarrierKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut WriteBarrierKind,
        __unwrapped_iter: *mut WriteBarrierKind,
    ) -> *mut WriteBarrierKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WriteBarrierKind(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_SharedOperator_ptr_1_3d49f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SharedOperator,
        __unwrapped_iter: *mut SharedOperator,
    ) -> *mut SharedOperator {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SharedOperator_SharedOperator_ptr_141_2079a(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SharedOperator_ptr_1_d3650 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __unwrapped_iter: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SharedOperator_SharedOperator_ptr_141_138a8(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_PureOperator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PureOperator, __unwrapped_iter: *mut PureOperator) -> *mut PureOperator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PureOperator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BinaryOperation_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BinaryOperation,
        __unwrapped_iter: *mut BinaryOperation,
    ) -> *mut BinaryOperation {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BinaryOperation(__orig_iter)))
    }
}

impl __unwrap_iter_impl_LoadWithToInt64Extension_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut LoadWithToInt64Extension,
        __unwrapped_iter: *mut LoadWithToInt64Extension,
    ) -> *mut LoadWithToInt64Extension {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_LoadWithToInt64Extension(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MachInst2_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut MachInst2, __unwrapped_iter: *mut MachInst2) -> *mut MachInst2 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MachInst2(__orig_iter)))
    }
}

impl __unwrap_iter_impl_MemoryAccess_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut MemoryAccess, __unwrapped_iter: *mut MemoryAccess) -> *mut MemoryAccess {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_MemoryAccess(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AddOrSub128_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut AddOrSub128, __unwrapped_iter: *mut AddOrSub128) -> *mut AddOrSub128 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AddOrSub128(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ArchShuffle_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ArchShuffle, __unwrapped_iter: *mut ArchShuffle) -> *mut ArchShuffle {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ArchShuffle(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BoundedLoop_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut BoundedLoop, __unwrapped_iter: *mut BoundedLoop) -> *mut BoundedLoop {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BoundedLoop(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BoundedPartialLoop_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BoundedPartialLoop,
        __unwrapped_iter: *mut BoundedPartialLoop,
    ) -> *mut BoundedPartialLoop {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BoundedPartialLoop(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Float32Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Float32Type, __unwrapped_iter: *mut Float32Type) -> *mut Float32Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Float32Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Float64Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Float64Type, __unwrapped_iter: *mut Float64Type) -> *mut Float64Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Float64Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OverflowBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut OverflowBinopOp,
        __unwrapped_iter: *mut OverflowBinopOp,
    ) -> *mut OverflowBinopOp {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OverflowBinopOp(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ShuffleWithZeroInput_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ShuffleWithZeroInput,
        __unwrapped_iter: *mut ShuffleWithZeroInput,
    ) -> *mut ShuffleWithZeroInput {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ShuffleWithZeroInput(__orig_iter)))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_4112c(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c69ae(__orig_iter),
        ))
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTable_i32_SnapshotData,
        __unwrapped_iter: *mut *mut SnapshotTable_i32_SnapshotData,
    ) -> *mut *mut SnapshotTable_i32_SnapshotData {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c1d0e(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_158b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_bool_KeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_dccb(__orig_iter)))
    }
}

impl __unwrap_iter_impl_0d97 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_i32_Data,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_i32_Data,
    ) -> *mut *mut SnapshotTableEntry_i32_Data {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SnapshotTableEntry_i32_Data_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c64e {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __unwrapped_iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_7864(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SwizzleConstants_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut SwizzleConstants,
        __unwrapped_iter: *mut SwizzleConstants,
    ) -> *mut SwizzleConstants {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SwizzleConstants(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Word32Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Word32Type, __unwrapped_iter: *mut Word32Type) -> *mut Word32Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Word32Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Word64Type_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Word64Type, __unwrapped_iter: *mut Word64Type) -> *mut Word64Type {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Word64Type(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TestCaseData_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut TestCaseData, __unwrapped_iter: *mut TestCaseData) -> *mut TestCaseData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TestCaseData(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Flag, __unwrapped_iter: *mut Flag) -> *mut Flag {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Flag(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Node, __unwrapped_iter: *mut *mut Node) -> *mut *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const *mut Node, __unwrapped_iter: *const *mut Node) -> *const *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_efebe(
        __orig_iter: *mut *mut Symbol,
        __unwrapped_iter: *mut *mut Symbol,
    ) -> *mut *mut Symbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Symbol_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_c4d6c(
        __orig_iter: *const *mut Symbol,
        __unwrapped_iter: *const *mut Symbol,
    ) -> *const *mut Symbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Symbol_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BreakPoint_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BreakHandler_BreakPoint,
        __unwrapped_iter: *mut BreakHandler_BreakPoint,
    ) -> *mut BreakHandler_BreakPoint {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BreakPoint(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BreakpointValues_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CollectValuesBreakHandler_BreakpointValues,
        __unwrapped_iter: *mut CollectValuesBreakHandler_BreakpointValues,
    ) -> *mut CollectValuesBreakHandler_BreakpointValues {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BreakpointValues(__orig_iter)))
    }
}

impl __unwrap_iter_impl_DebugSideTableEntry_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DebugSideTableEntry,
        __unwrapped_iter: *mut DebugSideTableEntry,
    ) -> *mut DebugSideTableEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_DebugSideTableEntry(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AddressType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut AddressType, __unwrapped_iter: *mut AddressType) -> *mut AddressType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AddressType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CompileType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut CompileType, __unwrapped_iter: *mut CompileType) -> *mut CompileType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CompileType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FuzzBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut FuzzBinopOp, __unwrapped_iter: *mut FuzzBinopOp) -> *mut FuzzBinopOp {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FuzzBinopOp(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FuzzExtMulPairwiseTree_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut FuzzExtMulPairwiseTree,
        __unwrapped_iter: *mut FuzzExtMulPairwiseTree,
    ) -> *mut FuzzExtMulPairwiseTree {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FuzzExtMulPairwiseTree(__orig_iter)))
    }
}

impl __unwrap_iter_impl_GenericKind_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut GenericKind, __unwrapped_iter: *mut GenericKind) -> *mut GenericKind {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_GenericKind(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Nullability_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Nullability, __unwrapped_iter: *mut Nullability) -> *mut Nullability {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Nullability(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TrapHandlerStyle_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut TrapHandlerStyle,
        __unwrapped_iter: *mut TrapHandlerStyle,
    ) -> *mut TrapHandlerStyle {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TrapHandlerStyle(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmCodeRange_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut WasmCodeRange,
        __unwrapped_iter: *mut WasmCodeRange,
    ) -> *mut WasmCodeRange {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmCodeRange(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmOpcode_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut WasmOpcode, __unwrapped_iter: *mut WasmOpcode) -> *mut WasmOpcode {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmOpcode(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut WasmValue, __unwrapped_iter: *mut WasmValue) -> *mut WasmValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FieldType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut FieldType, __unwrapped_iter: *mut FieldType) -> *mut FieldType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FieldType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Module_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Module, __unwrapped_iter: *mut Module) -> *mut Module {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Module(__orig_iter)))
    }
}

impl __unwrap_iter_impl_RecursionGroup_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut RecursionGroup,
        __unwrapped_iter: *mut RecursionGroup,
    ) -> *mut RecursionGroup {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_RecursionGroup(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SubType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut SubType, __unwrapped_iter: *mut SubType) -> *mut SubType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SubType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ValType, __unwrapped_iter: *mut ValType) -> *mut ValType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ValType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut rt::c_void,
        __unwrapped_iter: *mut *mut rt::c_void,
    ) -> *mut *mut rt::c_void {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_void_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut rt::c_void,
        __unwrapped_iter: *const *mut rt::c_void,
    ) -> *const *mut rt::c_void {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_void_ptr_void_ptr_ptr_141_26c95(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_GenerationLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        __to_address_GenerationLimit(__i)
    }
}

impl __unwrap_iter_impl_Value_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Value) -> *mut Value { __Cr___to_address_Value_Value_ptr_141_1c6d2(__i) }
}

impl __unwrap_iter_impl_LastEdgeAndCounter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
        __to_address_LastEdgeAndCounter(__i)
    }
}

impl __unwrap_iter_impl_OldLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        __to_address_OldLimit(__i)
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_58755 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_TestCase_TestCase_ptr_141_6613e(__i)
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_3d5a3 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_TestCase_TestCase_ptr_141_5c81b(__i)
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_902c8 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_TestCase_TestCase_ptr_141_3823b(__i)
    }
}

impl __Cr___unwrap_iter_impl_TestCase_ptr_1_85402 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_TestCase_TestCase_ptr_141_661b3(__i)
    }
}

impl __unwrap_iter_impl_YoungLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        __to_address_YoungLimit(__i)
    }
}

impl __unwrap_iter_impl_const_GenerationLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        __to_address_const_GenerationLimit(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_Value_ptr_1_4c4ea {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Value) -> *const Value { __to_address_const_Value(__i) }
}

impl __unwrap_iter_impl_const_LastEdgeAndCounter_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
        __to_address_const_LastEdgeAndCounter(__i)
    }
}

impl __unwrap_iter_impl_const_OldLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        __to_address_const_OldLimit(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_TestCase_ptr_1_14282 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_const_TestCase_TestCase_ptr_141_95f12(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_TestCase_ptr_1_230aa {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) -> *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_const_TestCase_TestCase_ptr_141_63ecc(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_TestCase_ptr_1_71f85 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) -> *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_const_TestCase_TestCase_ptr_141_1455b(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_TestCase_ptr_1_e5196 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) -> *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
        __Cr___to_address_const_TestCase_TestCase_ptr_141_04168(__i)
    }
}

impl __unwrap_iter_impl_const_YoungLimit_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        __to_address_const_YoungLimit(__i)
    }
}

impl __unwrap_iter_impl_const_CustomSpaceIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CustomSpaceIndex) -> *const CustomSpaceIndex {
        __to_address_const_CustomSpaceIndex(__i)
    }
}

impl __unwrap_iter_impl_const_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CopyableAny) -> *const CopyableAny { __to_address_const_CopyableAny(__i) }
}

impl __unwrap_iter_impl_2615 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DictionaryEntry_string) -> *const DictionaryEntry_string {
        __to_address_const_DictionaryEntry_string(__i)
    }
}

impl __unwrap_iter_impl_6678 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DictionaryEntry_vector_i32) -> *const DictionaryEntry_vector_i32 {
        __to_address_const_DictionaryEntry_vector_i32(__i)
    }
}

impl __unwrap_iter_impl_e4f3 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DictionaryEntry_vector_u8) -> *const DictionaryEntry_vector_u8 {
        __to_address_const_DictionaryEntry_vector_u8(__i)
    }
}

impl __unwrap_iter_impl_3f47 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DictionaryEntry_vector_u16) -> *const DictionaryEntry_vector_u16 {
        __to_address_const_DictionaryEntry_vector_u16(__i)
    }
}

impl __unwrap_iter_impl_1f8a {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ElementOfImplCorpusType) -> *const ElementOfImplCorpusType {
        __to_address_const_ElementOfImplCorpusType(__i)
    }
}

impl __unwrap_iter_impl_const_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const RegexpDFA_Edge) -> *const RegexpDFA_Edge { __to_address_const_Edge(__i) }
}

impl __unwrap_iter_impl_const_State_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const RegexpDFA_State) -> *const RegexpDFA_State { __to_address_const_State(__i) }
}

impl __unwrap_iter_impl_const_StateTransition_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const RegexpDFA_State_StateTransition) -> *const RegexpDFA_State_StateTransition {
        __to_address_const_StateTransition(__i)
    }
}

impl __unwrap_iter_impl_const_ASTNode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ASTNode) -> *const ASTNode { __to_address_const_ASTNode(__i) }
}

impl __unwrap_iter_impl_const_IRObject_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const IRObject) -> *const IRObject { __to_address_const_IRObject(__i) }
}

impl __unwrap_iter_impl_const_i16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const i16) -> *const i16 { __to_address_const_i16(__i) }
}

impl __unwrap_iter_impl_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const i8) -> *const i8 { __to_address_const_i8(__i) }
}

impl __unwrap_iter_impl_const_array_f64_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_f64_8) -> *const array_f64_8 { __to_address_const_array_f64_8(__i) }
}

impl __unwrap_iter_impl_const_array_f32_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_f32_16) -> *const array_f32_16 { __to_address_const_array_f32_16(__i) }
}

impl __unwrap_iter_impl_const_array_f32_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_f32_8) -> *const array_f32_8 { __to_address_const_array_f32_8(__i) }
}

impl __unwrap_iter_impl_const_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_i32_4) -> *const array_i32_4 { __to_address_const_array_i32_4(__i) }
}

impl __unwrap_iter_impl_const_array_i16_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_i16_16) -> *const array_i16_16 { __to_address_const_array_i16_16(__i) }
}

impl __unwrap_iter_impl_const_array_i8_32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_i8_32) -> *const array_i8_32 { __to_address_const_array_i8_32(__i) }
}

impl __unwrap_iter_impl_const_array_u8_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_u8_16) -> *const array_u8_16 { __to_address_const_array_u8_16(__i) }
}

impl __unwrap_iter_impl_const_array_u8_32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_u8_32) -> *const array_u8_32 { __to_address_const_array_u8_32(__i) }
}

impl __unwrap_iter_impl_const_array_usize_12_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_usize_12) -> *const array_usize_12 {
        __to_address_const_array_usize_12(__i)
    }
}

impl __unwrap_iter_impl_const_array_usize_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_usize_4) -> *const array_usize_4 { __to_address_const_array_usize_4(__i) }
}

impl __unwrap_iter_impl_const_array_usize_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_usize_8) -> *const array_usize_8 { __to_address_const_array_usize_8(__i) }
}

impl __unwrap_iter_impl_const_array_u16_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const array_u16_16) -> *const array_u16_16 { __to_address_const_array_u16_16(__i) }
}

impl __unwrap_iter_impl_const_list_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_CopyableAny) -> *const list_CopyableAny {
        __to_address_const_list_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_242e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_ElementOfImplCorpusType) -> *const list_ElementOfImplCorpusType {
        __to_address_544f(__i)
    }
}

impl __unwrap_iter_impl_const_list_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_i32) -> *const list_i32 { __to_address_const_list_i32(__i) }
}

impl __unwrap_iter_impl_const_list_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_tuple_i8) -> *const list_tuple_i8 { __to_address_const_list_tuple_i8(__i) }
}

impl __unwrap_iter_impl_1938 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_db77) -> *const list_db77 { __to_address_4bcc(__i) }
}

impl __unwrap_iter_impl_7c5e {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const list_tuple_ElementOfImplCorpusType_u8,
    ) -> *const list_tuple_ElementOfImplCorpusType_u8 {
        __to_address_6be7(__i)
    }
}

impl __unwrap_iter_impl_dedd {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_6dd3) -> *const list_6dd3 { __to_address_b403(__i) }
}

impl __unwrap_iter_impl_5e7d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_tuple_string_CopyableAny) -> *const list_tuple_string_CopyableAny {
        __to_address_4d12(__i)
    }
}

impl __unwrap_iter_impl_f0d4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_ff33) -> *const list_ff33 { __to_address_c161(__i) }
}

impl __unwrap_iter_impl_e5a9 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_98dd) -> *const list_98dd { __to_address_1b54(__i) }
}

impl __unwrap_iter_impl_7631 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_c7b7) -> *const list_c7b7 { __to_address_0bb3(__i) }
}

impl __unwrap_iter_impl_d711 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_c801) -> *const list_c801 { __to_address_aa6a(__i) }
}

impl __unwrap_iter_impl_6219 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const list_tuple_u8_ElementOfImplCorpusType,
    ) -> *const list_tuple_u8_ElementOfImplCorpusType {
        __to_address_f3e2(__i)
    }
}

impl __unwrap_iter_impl_504b {
    #[inline]
    pub unsafe fn __unwrap(__i: *const list_24c3) -> *const list_24c3 { __to_address_c0a6(__i) }
}

impl __unwrap_iter_impl_e8ae {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_const_i8_ptr_const_i8_ptr) -> *const pair_const_i8_ptr_const_i8_ptr {
        __to_address_e86d(__i)
    }
}

impl __unwrap_iter_impl_e38f {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_const_UseCounterFeature_i32) -> *const pair_const_UseCounterFeature_i32 {
        __to_address_1f36(__i)
    }
}

impl __unwrap_iter_impl_const_pair_f64_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_f64_usize) -> *const pair_f64_usize {
        __to_address_const_pair_f64_usize(__i)
    }
}

impl __unwrap_iter_impl_const_pair_string_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_string_usize) -> *const pair_string_usize {
        __to_address_const_pair_string_usize(__i)
    }
}

impl __unwrap_iter_impl_const_pair_string_ByteSize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_string_ByteSize) -> *const pair_string_ByteSize {
        __to_address_const_pair_string_ByteSize(__i)
    }
}

impl __unwrap_iter_impl_7c08 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_vector_i32_vector_i32) -> *const pair_vector_i32_vector_i32 {
        __to_address_const_pair_vector_i32_vector_i32(__i)
    }
}

impl __unwrap_iter_impl_cb4d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_3bd7) -> *const pair_3bd7 { __to_address_1a28(__i) }
}

impl __unwrap_iter_impl_const_tuple_bool_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_bool) -> *const tuple_bool { __to_address_const_tuple_bool(__i) }
}

impl __unwrap_iter_impl_const_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_i8) -> *const tuple_i8 { __to_address_const_tuple_i8(__i) }
}

impl __unwrap_iter_impl_7a0a {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_const_i8_ptr_i32) -> *const tuple_const_i8_ptr_i32 {
        __to_address_const_tuple_const_i8_ptr_i32(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_f64) -> *const tuple_f64 { __to_address_const_tuple_f64(__i) }
}

impl __unwrap_iter_impl_d169 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_CopyableAny_7dda) -> *const tuple_CopyableAny_7dda {
        __to_address_524e(__i)
    }
}

impl __unwrap_iter_impl_8f9c {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_CopyableAny_aefe) -> *const tuple_CopyableAny_aefe {
        __to_address_da36(__i)
    }
}

impl __unwrap_iter_impl_6244 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_CopyableAny_CopyableAny) -> *const tuple_CopyableAny_CopyableAny {
        __to_address_454a(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_CopyableAny) -> *const tuple_CopyableAny {
        __to_address_const_tuple_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_e65e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_b38f) -> *const tuple_b38f { __to_address_f040(__i) }
}

impl __unwrap_iter_impl_878e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_1705) -> *const tuple_1705 { __to_address_e6c7(__i) }
}

impl __unwrap_iter_impl_d185 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_c20e) -> *const tuple_c20e { __to_address_773c(__i) }
}

impl __unwrap_iter_impl_5703 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_5abf) -> *const tuple_5abf { __to_address_20dd(__i) }
}

impl __unwrap_iter_impl_1fd1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_8723) -> *const tuple_8723 { __to_address_be23(__i) }
}

impl __unwrap_iter_impl_ca4d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_59c5) -> *const tuple_59c5 { __to_address_c131(__i) }
}

impl __unwrap_iter_impl_b93c {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_cefd) -> *const tuple_cefd { __to_address_f79d(__i) }
}

impl __unwrap_iter_impl_7cdd {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_225c) -> *const tuple_225c { __to_address_2139(__i) }
}

impl __unwrap_iter_impl_038e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_292b) -> *const tuple_292b { __to_address_c38c(__i) }
}

impl __unwrap_iter_impl_d71d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_ElementOfImplCorpusType_u8) -> *const tuple_ElementOfImplCorpusType_u8 {
        __to_address_ccf9(__i)
    }
}

impl __unwrap_iter_impl_c9a4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_ElementOfImplCorpusType) -> *const tuple_ElementOfImplCorpusType {
        __to_address_d3a8(__i)
    }
}

impl __unwrap_iter_impl_cb42 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> *const tuple_ASTNode_CopyableAny_CopyableAny {
        __to_address_88a8(__i)
    }
}

impl __unwrap_iter_impl_899b {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_i32_i32_tuple_i32) -> *const tuple_i32_i32_tuple_i32 {
        __to_address_const_tuple_i32_i32_tuple_i32(__i)
    }
}

impl __unwrap_iter_impl_aae3 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_i32_i32_vector_u8_bool) -> *const tuple_i32_i32_vector_u8_bool {
        __to_address_d809(__i)
    }
}

impl __unwrap_iter_impl_653a {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_i32_i32_vector_u8) -> *const tuple_i32_i32_vector_u8 {
        __to_address_const_tuple_i32_i32_vector_u8(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_i32) -> *const tuple_i32 { __to_address_const_tuple_i32(__i) }
}

impl __unwrap_iter_impl_const_tuple_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_array_i32_4) -> *const tuple_array_i32_4 {
        __to_address_const_tuple_array_i32_4(__i)
    }
}

impl __unwrap_iter_impl_8b51 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_list_CopyableAny) -> *const tuple_list_CopyableAny {
        __to_address_const_tuple_list_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_e37e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_list_i32_list_i32) -> *const tuple_list_i32_list_i32 {
        __to_address_const_tuple_list_i32_list_i32(__i)
    }
}

impl __unwrap_iter_impl_2de2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_fff1) -> *const tuple_fff1 { __to_address_c09f(__i) }
}

impl __unwrap_iter_impl_dc5d {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const tuple_list_tuple_string_CopyableAny,
    ) -> *const tuple_list_tuple_string_CopyableAny {
        __to_address_4512(__i)
    }
}

impl __unwrap_iter_impl_9412 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_4b37) -> *const tuple_4b37 { __to_address_d6f5(__i) }
}

impl __unwrap_iter_impl_94dd {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_7018) -> *const tuple_7018 { __to_address_44e2(__i) }
}

impl __unwrap_iter_impl_cd03 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_a178) -> *const tuple_a178 { __to_address_c63e(__i) }
}

impl __unwrap_iter_impl_b5b2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_5bd2) -> *const tuple_5bd2 { __to_address_846e(__i) }
}

impl __unwrap_iter_impl_783e {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_44cc) -> *const tuple_44cc { __to_address_8af4(__i) }
}

impl __unwrap_iter_impl_94ab {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_string_CopyableAny) -> *const tuple_string_CopyableAny {
        __to_address_const_tuple_string_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_string_string) -> *const tuple_string_string {
        __to_address_const_tuple_string_string(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_string) -> *const tuple_string { __to_address_const_tuple_string(__i) }
}

impl __unwrap_iter_impl_5fb7 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_8356) -> *const tuple_8356 { __to_address_12db(__i) }
}

impl __unwrap_iter_impl_baa1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_tuple_CopyableAny) -> *const tuple_tuple_CopyableAny {
        __to_address_const_tuple_tuple_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_52be {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const tuple_tuple_ElementOfImplCorpusType,
    ) -> *const tuple_tuple_ElementOfImplCorpusType {
        __to_address_9732(__i)
    }
}

impl __unwrap_iter_impl_93f8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_59d1) -> *const tuple_59d1 { __to_address_1519(__i) }
}

impl __unwrap_iter_impl_6e74 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_07ea) -> *const tuple_07ea { __to_address_4f6e(__i) }
}

impl __unwrap_iter_impl_6b20 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_e895) -> *const tuple_e895 { __to_address_5ac9(__i) }
}

impl __unwrap_iter_impl_e191 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_7caf) -> *const tuple_7caf { __to_address_d7cf(__i) }
}

impl __unwrap_iter_impl_c8b4 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_8365) -> *const tuple_8365 { __to_address_ab60(__i) }
}

impl __unwrap_iter_impl_b2ab {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_d73d) -> *const tuple_d73d { __to_address_e9da(__i) }
}

impl __unwrap_iter_impl_72f8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_f893) -> *const tuple_f893 { __to_address_3181(__i) }
}

impl __unwrap_iter_impl_ff90 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_variant_Flag_Flag) -> *const tuple_variant_Flag_Flag {
        __to_address_const_tuple_variant_Flag_Flag(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_vector_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_vector_i32_i32) -> *const tuple_vector_i32_i32 {
        __to_address_const_tuple_vector_i32_i32(__i)
    }
}

impl __unwrap_iter_impl_0f21 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_u8_ElementOfImplCorpusType) -> *const tuple_u8_ElementOfImplCorpusType {
        __to_address_387a(__i)
    }
}

impl __unwrap_iter_impl_const_tuple_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const tuple_u32) -> *const tuple_u32 { __to_address_const_tuple_u32(__i) }
}

impl __unwrap_iter_impl_bd14 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const variant_i8_ElementOfImplCorpusType,
    ) -> *const variant_i8_ElementOfImplCorpusType {
        __to_address_2f63(__i)
    }
}

impl __unwrap_iter_impl_4116 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_CopyableAny_dc04) -> *const variant_CopyableAny_dc04 {
        __to_address_9898(__i)
    }
}

impl __unwrap_iter_impl_9ecd {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_CopyableAny_f486) -> *const variant_CopyableAny_f486 {
        __to_address_3d91(__i)
    }
}

impl __unwrap_iter_impl_fd33 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_ede0) -> *const variant_ede0 { __to_address_461d(__i) }
}

impl __unwrap_iter_impl_edd2 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const variant_ElementOfImplCorpusType_i32,
    ) -> *const variant_ElementOfImplCorpusType_i32 {
        __to_address_8cf2(__i)
    }
}

impl __unwrap_iter_impl_47e0 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_d3fa) -> *const variant_d3fa { __to_address_78bd(__i) }
}

impl __unwrap_iter_impl_4322 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_e1d0) -> *const variant_e1d0 { __to_address_213f(__i) }
}

impl __unwrap_iter_impl_3e58 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const variant_ElementOfImplCorpusType_u32,
    ) -> *const variant_ElementOfImplCorpusType_u32 {
        __to_address_e57f(__i)
    }
}

impl __unwrap_iter_impl_b3f0 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_09ab) -> *const variant_09ab { __to_address_bf7f(__i) }
}

impl __unwrap_iter_impl_fd34 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_00fe) -> *const variant_00fe { __to_address_be17(__i) }
}

impl __unwrap_iter_impl_7a24 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_37e9) -> *const variant_37e9 { __to_address_1405(__i) }
}

impl __unwrap_iter_impl_5080 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_1f78) -> *const variant_1f78 { __to_address_9aef(__i) }
}

impl __unwrap_iter_impl_const_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_Flag_Flag) -> *const variant_Flag_Flag {
        __to_address_const_variant_Flag_Flag(__i)
    }
}

impl __unwrap_iter_impl_const_vector_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const vector_Edge) -> *const vector_Edge { __to_address_const_vector_Edge(__i) }
}

impl __unwrap_iter_impl_const_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const vector_i32) -> *const vector_i32 { __to_address_const_vector_i32(__i) }
}

impl __unwrap_iter_impl_const_vector_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const vector_string) -> *const vector_string { __to_address_const_vector_string(__i) }
}

impl __unwrap_iter_impl_const_Matcher_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Matcher_Node_ptr) -> *const Matcher_Node_ptr {
        __to_address_const_Matcher_Node_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_DefaultExportKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DefaultExportKind) -> *const DefaultExportKind {
        __to_address_const_DefaultExportKind(__i)
    }
}

impl __unwrap_iter_impl_const_DriverActionKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DriverActionKind) -> *const DriverActionKind {
        __to_address_const_DriverActionKind(__i)
    }
}

impl __unwrap_iter_impl_const_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const EdgeKind) -> *const EdgeKind { __to_address_const_EdgeKind(__i) }
}

impl __unwrap_iter_impl_const_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const OpKind) -> *const OpKind { __to_address_const_OpKind(__i) }
}

impl __unwrap_iter_impl_const_SyntheticModuleKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SyntheticModuleKind) -> *const SyntheticModuleKind {
        __to_address_const_SyntheticModuleKind(__i)
    }
}

impl __unwrap_iter_impl_const_ThenSettleKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ThenSettleKind) -> *const ThenSettleKind {
        __to_address_const_ThenSettleKind(__i)
    }
}

impl __unwrap_iter_impl_const_WrapperKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WrapperKind) -> *const WrapperKind { __to_address_const_WrapperKind(__i) }
}

impl __unwrap_iter_impl_const_Local_String__ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Local_String_) -> *const Local_String_ { __to_address_const_Local_String_(__i) }
}

impl __unwrap_iter_impl_const_Chunk_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        __to_address_const_Chunk(__i)
    }
}

impl __unwrap_iter_impl_const_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const NonTrivial_i32) -> *const NonTrivial_i32 {
        __to_address_const_NonTrivial_i32(__i)
    }
}

impl __unwrap_iter_impl_const_SharedFlag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SharedFlag) -> *const SharedFlag { __to_address_const_SharedFlag(__i) }
}

impl __unwrap_iter_impl_const_ScopeType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ScopeIterator_ScopeType) -> *const ScopeIterator_ScopeType {
        __to_address_const_ScopeType(__i)
    }
}

impl __unwrap_iter_impl_const_ObjectRequest_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const InnerPointerResolutionTest_ObjectRequest,
    ) -> *const InnerPointerResolutionTest_ObjectRequest {
        __to_address_const_ObjectRequest(__i)
    }
}

impl __unwrap_iter_impl_const_SnapshotScopeId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SnapshotScopeId) -> *const SnapshotScopeId {
        __to_address_const_SnapshotScopeId(__i)
    }
}

impl __unwrap_iter_impl_const_FlagAndName_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const FlagAndName) -> *const FlagAndName { __to_address_const_FlagAndName(__i) }
}

impl __unwrap_iter_impl_const_Handle_JSArray_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Handle_JSArray) -> *const Handle_JSArray {
        __to_address_const_Handle_JSArray(__i)
    }
}

impl __unwrap_iter_impl_88ee {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MicrotaskQueueTestConfig) -> *const MicrotaskQueueTestConfig {
        __to_address_const_MicrotaskQueueTestConfig(__i)
    }
}

impl __unwrap_iter_impl_const_NumberFormatSpan_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const NumberFormatSpan) -> *const NumberFormatSpan {
        __to_address_const_NumberFormatSpan(__i)
    }
}

impl __unwrap_iter_impl_const_FunctionId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Runtime_FunctionId) -> *const Runtime_FunctionId {
        __to_address_const_FunctionId(__i)
    }
}

impl __unwrap_iter_impl_const_Tagged_Object_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Tagged_Object) -> *const Tagged_Object { __to_address_const_Tagged_Object(__i) }
}

impl __unwrap_iter_impl_const_ParameterType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ParameterType) -> *const ParameterType { __to_address_const_ParameterType(__i) }
}

impl __unwrap_iter_impl_const_AllocatedOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AllocatedOperand) -> *const AllocatedOperand {
        __to_address_const_AllocatedOperand(__i)
    }
}

impl __unwrap_iter_impl_const_ConstantOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ConstantOperand) -> *const ConstantOperand {
        __to_address_const_ConstantOperand(__i)
    }
}

impl __unwrap_iter_impl_const_ElementAccess_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ElementAccess) -> *const ElementAccess { __to_address_const_ElementAccess(__i) }
}

impl __unwrap_iter_impl_const_InstructionOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const InstructionOperand) -> *const InstructionOperand {
        __to_address_const_InstructionOperand(__i)
    }
}

impl __unwrap_iter_impl_const_WriteBarrierKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WriteBarrierKind) -> *const WriteBarrierKind {
        __to_address_const_WriteBarrierKind(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_9b768 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SharedOperator) -> *const SharedOperator {
        __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_6c04f(__i)
    }
}

impl __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_20bf9 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        __Cr___to_address_const_SharedOperator_SharedOperator_ptr_141_583ba(__i)
    }
}

impl __unwrap_iter_impl_const_PureOperator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const PureOperator) -> *const PureOperator { __to_address_const_PureOperator(__i) }
}

impl __unwrap_iter_impl_const_BinaryOperation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BinaryOperation) -> *const BinaryOperation {
        __to_address_const_BinaryOperation(__i)
    }
}

impl __unwrap_iter_impl_b329 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const LoadWithToInt64Extension) -> *const LoadWithToInt64Extension {
        __to_address_const_LoadWithToInt64Extension(__i)
    }
}

impl __unwrap_iter_impl_const_MachInst2_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MachInst2) -> *const MachInst2 { __to_address_const_MachInst2(__i) }
}

impl __unwrap_iter_impl_const_MemoryAccess_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const MemoryAccess) -> *const MemoryAccess { __to_address_const_MemoryAccess(__i) }
}

impl __unwrap_iter_impl_const_AddOrSub128_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AddOrSub128) -> *const AddOrSub128 { __to_address_const_AddOrSub128(__i) }
}

impl __unwrap_iter_impl_const_ArchShuffle_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ArchShuffle) -> *const ArchShuffle { __to_address_const_ArchShuffle(__i) }
}

impl __unwrap_iter_impl_const_BoundedLoop_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BoundedLoop) -> *const BoundedLoop { __to_address_const_BoundedLoop(__i) }
}

impl __unwrap_iter_impl_const_BoundedPartialLoop_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BoundedPartialLoop) -> *const BoundedPartialLoop {
        __to_address_const_BoundedPartialLoop(__i)
    }
}

impl __unwrap_iter_impl_const_Float32Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Float32Type) -> *const Float32Type { __to_address_const_Float32Type(__i) }
}

impl __unwrap_iter_impl_const_Float64Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Float64Type) -> *const Float64Type { __to_address_const_Float64Type(__i) }
}

impl __unwrap_iter_impl_const_OverflowBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const OverflowBinopOp) -> *const OverflowBinopOp {
        __to_address_const_OverflowBinopOp(__i)
    }
}

impl __unwrap_iter_impl_const_ShuffleWithZeroInput_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ShuffleWithZeroInput) -> *const ShuffleWithZeroInput {
        __to_address_const_ShuffleWithZeroInput(__i)
    }
}

impl __unwrap_iter_impl_const_SwizzleConstants_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SwizzleConstants) -> *const SwizzleConstants {
        __to_address_const_SwizzleConstants(__i)
    }
}

impl __unwrap_iter_impl_const_Word32Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Word32Type) -> *const Word32Type { __to_address_const_Word32Type(__i) }
}

impl __unwrap_iter_impl_const_Word64Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Word64Type) -> *const Word64Type { __to_address_const_Word64Type(__i) }
}

impl __unwrap_iter_impl_const_TestCaseData_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const TestCaseData) -> *const TestCaseData { __to_address_const_TestCaseData(__i) }
}

impl __unwrap_iter_impl_const_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Flag) -> *const Flag { __to_address_const_Flag(__i) }
}

impl __unwrap_iter_impl_const_BreakPoint_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BreakHandler_BreakPoint) -> *const BreakHandler_BreakPoint {
        __to_address_const_BreakPoint(__i)
    }
}

impl __unwrap_iter_impl_const_BreakpointValues_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const CollectValuesBreakHandler_BreakpointValues,
    ) -> *const CollectValuesBreakHandler_BreakpointValues {
        __to_address_const_BreakpointValues(__i)
    }
}

impl __unwrap_iter_impl_const_DebugSideTableEntry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DebugSideTableEntry) -> *const DebugSideTableEntry {
        __to_address_const_DebugSideTableEntry(__i)
    }
}

impl __unwrap_iter_impl_const_AddressType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AddressType) -> *const AddressType { __to_address_const_AddressType(__i) }
}

impl __unwrap_iter_impl_const_CompileType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CompileType) -> *const CompileType { __to_address_const_CompileType(__i) }
}

impl __Cr___unwrap_iter_impl_const_Value_ptr_1_a3d20 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DebugSideTable_Entry_Value) -> *const DebugSideTable_Entry_Value {
        __Cr___to_address_const_Value_Value_ptr_141_596dc(__i)
    }
}

impl __unwrap_iter_impl_d8da {
    #[inline]
    pub unsafe fn __unwrap(__i: *const FuzzExtMulPairwiseTree) -> *const FuzzExtMulPairwiseTree {
        __to_address_const_FuzzExtMulPairwiseTree(__i)
    }
}

impl __unwrap_iter_impl_const_GenericKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const GenericKind) -> *const GenericKind { __to_address_const_GenericKind(__i) }
}

impl __unwrap_iter_impl_const_Nullability_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Nullability) -> *const Nullability { __to_address_const_Nullability(__i) }
}

impl __unwrap_iter_impl_const_TrapHandlerStyle_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const TrapHandlerStyle) -> *const TrapHandlerStyle {
        __to_address_const_TrapHandlerStyle(__i)
    }
}

impl __unwrap_iter_impl_const_WasmCodeRange_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WasmCodeRange) -> *const WasmCodeRange { __to_address_const_WasmCodeRange(__i) }
}

impl __unwrap_iter_impl_const_WasmOpcode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WasmOpcode) -> *const WasmOpcode { __to_address_const_WasmOpcode(__i) }
}

impl __unwrap_iter_impl_const_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WasmValue) -> *const WasmValue { __to_address_const_WasmValue(__i) }
}

impl __unwrap_iter_impl_const_FieldType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const FieldType) -> *const FieldType { __to_address_const_FieldType(__i) }
}

impl __unwrap_iter_impl_const_RecursionGroup_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const RecursionGroup) -> *const RecursionGroup {
        __to_address_const_RecursionGroup(__i)
    }
}

impl __unwrap_iter_impl_const_SubType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const SubType) -> *const SubType { __to_address_const_SubType(__i) }
}

impl __unwrap_iter_impl_const_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ValType) -> *const ValType { __to_address_const_ValType(__i) }
}

impl __unwrap_iter_impl_CustomSpaceIndex_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CustomSpaceIndex) -> *mut CustomSpaceIndex { __to_address_CustomSpaceIndex(__i) }
}

impl __unwrap_iter_impl_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CopyableAny) -> *mut CopyableAny { __to_address_CopyableAny(__i) }
}

impl __unwrap_iter_impl_DictionaryEntry_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DictionaryEntry_string) -> *mut DictionaryEntry_string {
        __to_address_DictionaryEntry_string(__i)
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DictionaryEntry_vector_i32) -> *mut DictionaryEntry_vector_i32 {
        __to_address_DictionaryEntry_vector_i32(__i)
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DictionaryEntry_vector_u8) -> *mut DictionaryEntry_vector_u8 {
        __to_address_DictionaryEntry_vector_u8(__i)
    }
}

impl __unwrap_iter_impl_DictionaryEntry_vector_u16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DictionaryEntry_vector_u16) -> *mut DictionaryEntry_vector_u16 {
        __to_address_DictionaryEntry_vector_u16(__i)
    }
}

impl __unwrap_iter_impl_ElementOfImplCorpusType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        __to_address_ElementOfImplCorpusType(__i)
    }
}

impl __unwrap_iter_impl_FuzzTest_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut FuzzTest) -> *mut *mut FuzzTest { __to_address_FuzzTest_ptr(__i) }
}

impl __unwrap_iter_impl_Input_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut FuzzTestFuzzerImpl_Input) -> *mut *mut FuzzTestFuzzerImpl_Input {
        __to_address_Input_ptr(__i)
    }
}

impl __unwrap_iter_impl_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut RegexpDFA_Edge) -> *mut RegexpDFA_Edge { __to_address_Edge(__i) }
}

impl __unwrap_iter_impl_State_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut RegexpDFA_State) -> *mut RegexpDFA_State { __to_address_State(__i) }
}

impl __unwrap_iter_impl_StateTransition_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut RegexpDFA_State_StateTransition) -> *mut RegexpDFA_State_StateTransition {
        __to_address_StateTransition(__i)
    }
}

impl __unwrap_iter_impl_ASTNode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ASTNode) -> *mut ASTNode { __to_address_ASTNode(__i) }
}

impl __unwrap_iter_impl_IRObject_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut IRObject) -> *mut IRObject { __to_address_IRObject(__i) }
}

impl __unwrap_iter_impl_State_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut DFA_State) -> *mut *mut *mut DFA_State {
        __to_address_State_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_Thread_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut NFA_Thread) -> *mut *mut NFA_Thread { __to_address_Thread_ptr(__i) }
}

impl __Cr___unwrap_iter_impl_IndexValue_ptr_1_0a795 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SparseArray_i32_IndexValue) -> *mut SparseArray_i32_IndexValue {
        __Cr___to_address_IndexValue_IndexValue_ptr_141_2cd21(__i)
    }
}

impl __Cr___unwrap_iter_impl_IndexValue_ptr_1_cdaa7 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SparseArray_Thread_ptr_IndexValue) -> *mut SparseArray_Thread_ptr_IndexValue {
        __Cr___to_address_IndexValue_IndexValue_ptr_141_42699(__i)
    }
}

impl __unwrap_iter_impl_WalkState_bool_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WalkState_bool) -> *mut *mut WalkState_bool {
        __to_address_WalkState_bool_ptr(__i)
    }
}

impl __unwrap_iter_impl_WalkState_i32_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WalkState_i32) -> *mut *mut WalkState_i32 {
        __to_address_WalkState_i32_ptr(__i)
    }
}

impl __unwrap_iter_impl_WalkState_Frag_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WalkState_Frag) -> *mut *mut WalkState_Frag {
        __to_address_WalkState_Frag_ptr(__i)
    }
}

impl __unwrap_iter_impl_WalkState_Info_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WalkState_Info_ptr) -> *mut *mut WalkState_Info_ptr {
        __to_address_WalkState_Info_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_WalkState_Regexp_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut WalkState_Regexp_ptr) -> *mut *mut WalkState_Regexp_ptr {
        __to_address_WalkState_Regexp_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_8a15 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_b997) -> *const BasicMember_GCed_50b4 { __to_address_57aa(__i) }
}

impl __unwrap_iter_impl_e5dc {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_CopyableAny_ptr) -> *const CopyableAny { __to_address_ee56(__i) }
}

impl __unwrap_iter_impl_cdd6 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_DictionaryEntry_string_ptr) -> *const DictionaryEntry_string {
        __to_address_d124(__i)
    }
}

impl __unwrap_iter_impl_7104 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_761e) -> *const DictionaryEntry_vector_i32 { __to_address_2873(__i) }
}

impl __unwrap_iter_impl_18a7 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_37a1) -> *const DictionaryEntry_vector_u8 { __to_address_2396(__i) }
}

impl __unwrap_iter_impl_ea68 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_85cb) -> *const DictionaryEntry_vector_u16 { __to_address_7a5d(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_i16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_i16_ptr) -> *const i16 {
        __to_address___wrap_iter_const_i16_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_path_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_path_ptr) -> *const path {
        __to_address___wrap_iter_const_path_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_6dd9 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_pair_i32_i32_ptr) -> *const pair_i32_i32 { __to_address_26e2(__i) }
}

impl __unwrap_iter_impl_27f9 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_DefaultExportKind_ptr) -> *const DefaultExportKind {
        __to_address_64a7(__i)
    }
}

impl __unwrap_iter_impl_6dcc {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_DriverActionKind_ptr) -> *const DriverActionKind {
        __to_address_c4f5(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_EdgeKind_ptr) -> *const EdgeKind {
        __to_address___wrap_iter_const_EdgeKind_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_OpKind_ptr) -> *const OpKind {
        __to_address___wrap_iter_const_OpKind_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_f9be {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_SyntheticModuleKind_ptr) -> *const SyntheticModuleKind {
        __to_address_ae6f(__i)
    }
}

impl __unwrap_iter_impl_df55 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ThenSettleKind_ptr) -> *const ThenSettleKind {
        __to_address_0f03(__i)
    }
}

impl __unwrap_iter_impl_135c {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_WrapperKind_ptr) -> *const WrapperKind { __to_address_7c77(__i) }
}

impl __unwrap_iter_impl_d9c0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_SharedFlag_ptr) -> *const SharedFlag { __to_address_1df5(__i) }
}

impl __unwrap_iter_impl_82b7 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_TestClass1_ptr) -> *const TestClass1 { __to_address_eceb(__i) }
}

impl __unwrap_iter_impl_320d {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ScopeType_ptr) -> *const ScopeIterator_ScopeType {
        __to_address_f089(__i)
    }
}

impl __unwrap_iter_impl_94f2 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_SnapshotScopeId_ptr) -> *const SnapshotScopeId {
        __to_address_cbbf(__i)
    }
}

impl __unwrap_iter_impl_d4d7 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_FlagAndName_ptr) -> *const FlagAndName { __to_address_ed3f(__i) }
}

impl __unwrap_iter_impl_2cdd {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_MachineType_ptr) -> *const MachineType { __to_address_a1a1(__i) }
}

impl __unwrap_iter_impl_1e55 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_36f7) -> *const MicrotaskQueueTestConfig { __to_address_c55d(__i) }
}

impl __unwrap_iter_impl_2c67 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_NumberFormatSpan_ptr) -> *const NumberFormatSpan {
        __to_address_4b38(__i)
    }
}

impl __unwrap_iter_impl_2ea3 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_FunctionId_ptr) -> *const Runtime_FunctionId {
        __to_address_0285(__i)
    }
}

impl __unwrap_iter_impl_5bca {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Tagged_Object_ptr) -> *const Tagged_Object { __to_address_3496(__i) }
}

impl __unwrap_iter_impl_80a9 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_WriteBarrierKind_ptr) -> *const WriteBarrierKind {
        __to_address_f619(__i)
    }
}

impl __unwrap_iter_impl_114c {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_DebugSideTableEntry_ptr) -> *const DebugSideTableEntry {
        __to_address_0bd9(__i)
    }
}

impl __unwrap_iter_impl_a4a2 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_AddressType_ptr) -> *const AddressType { __to_address_1794(__i) }
}

impl __unwrap_iter_impl_8153 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_CompileType_ptr) -> *const CompileType { __to_address_7927(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_Entry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Entry_ptr) -> *const DebugSideTable_Entry {
        __to_address___wrap_iter_const_Entry_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_const_Value_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_const_Value_ptr_6149b) -> *const DebugSideTable_Entry_Value {
        __to_address___wrap_iter_const_Value_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_4665 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_GenericKind_ptr) -> *const GenericKind { __to_address_0e3b(__i) }
}

impl __unwrap_iter_impl_63ac {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Nullability_ptr) -> *const Nullability { __to_address_1fd2(__i) }
}

impl __unwrap_iter_impl_ac73 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_TrapHandlerStyle_ptr) -> *const TrapHandlerStyle {
        __to_address_cf5e(__i)
    }
}

impl __unwrap_iter_impl_2609 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ValueType_ptr) -> *const ValueType { __to_address_435e(__i) }
}

impl __unwrap_iter_impl_f59d {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_WasmOpcode_ptr) -> *const WasmOpcode { __to_address_5e70(__i) }
}

impl __unwrap_iter_impl_086b {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_FieldType_ptr) -> *const FieldType { __to_address_5c84(__i) }
}

impl __unwrap_iter_impl___wrap_iter_const_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_ValType_ptr) -> *const ValType {
        __to_address___wrap_iter_const_ValType_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_b6cf {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_HeapBase_ptr_ptr) -> *const *mut HeapBase { __to_address_fa57(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Edge_ptr) -> *mut RegexpDFA_Edge {
        __to_address___wrap_iter_Edge_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_b4e0 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_StateTransition_ptr) -> *mut RegexpDFA_State_StateTransition {
        __to_address_9272(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_raw_view_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __wrap_iter_raw_view_ptr,
    ) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    {
        __to_address___wrap_iter_raw_view_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_5262 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_string_Regexp_ptr_ptr) -> *mut pair_string_Regexp_ptr {
        __to_address_3d4d(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_pair_usize_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_usize_i32_ptr) -> *mut pair_usize_i32 {
        __to_address___wrap_iter_pair_usize_i32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_u16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_u16_ptr_d44c5) -> *mut u16 { __to_address___wrap_iter_u16_ptr_0(__i) }
}

impl __unwrap_iter_impl___wrap_iter_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_NonTrivial_i32_ptr) -> *mut NonTrivial_i32 {
        __to_address___wrap_iter_NonTrivial_i32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_01fb {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_SnapshotScopeId_ptr) -> *mut SnapshotScopeId { __to_address_1981(__i) }
}

impl __unwrap_iter_impl_1ba9 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Handle_FixedArray_ptr) -> *mut Handle_FixedArray { __to_address_a018(__i) }
}

impl __unwrap_iter_impl___wrap_iter_Tagged_Object_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Tagged_Object_ptr) -> *mut Tagged_Object {
        __to_address___wrap_iter_Tagged_Object_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_GenericKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_GenericKind_ptr) -> *mut GenericKind {
        __to_address___wrap_iter_GenericKind_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_WasmOpcode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmOpcode_ptr) -> *mut WasmOpcode {
        __to_address___wrap_iter_WasmOpcode_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmValue_ptr) -> *mut WasmValue {
        __to_address___wrap_iter_WasmValue_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_void_ptr_ptr) -> *mut *mut rt::c_void {
        __to_address___wrap_iter_void_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_array_f64_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_f64_8) -> *mut array_f64_8 { __to_address_array_f64_8(__i) }
}

impl __unwrap_iter_impl_array_f32_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_f32_16) -> *mut array_f32_16 { __to_address_array_f32_16(__i) }
}

impl __unwrap_iter_impl_array_f32_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_f32_8) -> *mut array_f32_8 { __to_address_array_f32_8(__i) }
}

impl __unwrap_iter_impl_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_i32_4) -> *mut array_i32_4 { __to_address_array_i32_4(__i) }
}

impl __unwrap_iter_impl_array_i16_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_i16_16) -> *mut array_i16_16 { __to_address_array_i16_16(__i) }
}

impl __unwrap_iter_impl_array_i8_32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_i8_32) -> *mut array_i8_32 { __to_address_array_i8_32(__i) }
}

impl __unwrap_iter_impl_array_u8_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_u8_16) -> *mut array_u8_16 { __to_address_array_u8_16(__i) }
}

impl __unwrap_iter_impl_array_u8_32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_u8_32) -> *mut array_u8_32 { __to_address_array_u8_32(__i) }
}

impl __unwrap_iter_impl_array_usize_12_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_usize_12) -> *mut array_usize_12 { __to_address_array_usize_12(__i) }
}

impl __unwrap_iter_impl_array_usize_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_usize_4) -> *mut array_usize_4 { __to_address_array_usize_4(__i) }
}

impl __unwrap_iter_impl_array_usize_8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_usize_8) -> *mut array_usize_8 { __to_address_array_usize_8(__i) }
}

impl __unwrap_iter_impl_array_u16_16_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut array_u16_16) -> *mut array_u16_16 { __to_address_array_u16_16(__i) }
}

impl __unwrap_iter_impl_list_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_CopyableAny) -> *mut list_CopyableAny { __to_address_list_CopyableAny(__i) }
}

impl __unwrap_iter_impl_d88f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_ElementOfImplCorpusType) -> *mut list_ElementOfImplCorpusType {
        __to_address_list_ElementOfImplCorpusType(__i)
    }
}

impl __unwrap_iter_impl_list_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_i32) -> *mut list_i32 { __to_address_list_i32(__i) }
}

impl __unwrap_iter_impl_list_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_tuple_i8) -> *mut list_tuple_i8 { __to_address_list_tuple_i8(__i) }
}

impl __unwrap_iter_impl_1f31 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_db77) -> *mut list_db77 { __to_address_f766(__i) }
}

impl __unwrap_iter_impl_4a58 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut list_tuple_ElementOfImplCorpusType_u8,
    ) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        __to_address_46df(__i)
    }
}

impl __unwrap_iter_impl_80ac {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_6dd3) -> *mut list_6dd3 { __to_address_b075(__i) }
}

impl __unwrap_iter_impl_92ee {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_tuple_string_CopyableAny) -> *mut list_tuple_string_CopyableAny {
        __to_address_list_tuple_string_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_d1e8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_ff33) -> *mut list_ff33 { __to_address_1e71(__i) }
}

impl __unwrap_iter_impl_cb0c {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_98dd) -> *mut list_98dd { __to_address_82d3(__i) }
}

impl __unwrap_iter_impl_97a1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_c7b7) -> *mut list_c7b7 { __to_address_cc72(__i) }
}

impl __unwrap_iter_impl_d50c {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_c801) -> *mut list_c801 { __to_address_1841(__i) }
}

impl __unwrap_iter_impl_0b09 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut list_tuple_u8_ElementOfImplCorpusType,
    ) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        __to_address_8c6b(__i)
    }
}

impl __unwrap_iter_impl_d748 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut list_24c3) -> *mut list_24c3 { __to_address_da29(__i) }
}

impl __unwrap_iter_impl_6f47 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_const_i8_ptr_const_i8_ptr) -> *mut pair_const_i8_ptr_const_i8_ptr {
        __to_address_pair_const_i8_ptr_const_i8_ptr(__i)
    }
}

impl __unwrap_iter_impl_c81e {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_const_UseCounterFeature_i32) -> *mut pair_const_UseCounterFeature_i32 {
        __to_address_pair_const_UseCounterFeature_i32(__i)
    }
}

impl __unwrap_iter_impl_pair_f64_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_f64_usize) -> *mut pair_f64_usize { __to_address_pair_f64_usize(__i) }
}

impl __unwrap_iter_impl_pair_string_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_usize) -> *mut pair_string_usize {
        __to_address_pair_string_usize(__i)
    }
}

impl __unwrap_iter_impl_pair_string_ByteSize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_ByteSize) -> *mut pair_string_ByteSize {
        __to_address_pair_string_ByteSize(__i)
    }
}

impl __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_vector_i32_vector_i32) -> *mut pair_vector_i32_vector_i32 {
        __to_address_pair_vector_i32_vector_i32(__i)
    }
}

impl __unwrap_iter_impl_32c0 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_3bd7) -> *mut pair_3bd7 { __to_address_643e(__i) }
}

impl __unwrap_iter_impl_pair_usize_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_usize_i32) -> *mut pair_usize_i32 { __to_address_pair_usize_i32(__i) }
}

impl __unwrap_iter_impl_tuple_bool_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_bool) -> *mut tuple_bool { __to_address_tuple_bool(__i) }
}

impl __unwrap_iter_impl_tuple_i8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_i8) -> *mut tuple_i8 { __to_address_tuple_i8(__i) }
}

impl __unwrap_iter_impl_tuple_const_i8_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_const_i8_ptr_i32) -> *mut tuple_const_i8_ptr_i32 {
        __to_address_tuple_const_i8_ptr_i32(__i)
    }
}

impl __unwrap_iter_impl_tuple_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_f64) -> *mut tuple_f64 { __to_address_tuple_f64(__i) }
}

impl __unwrap_iter_impl_edce {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_CopyableAny_7dda) -> *mut tuple_CopyableAny_7dda { __to_address_4b13(__i) }
}

impl __unwrap_iter_impl_65a2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_CopyableAny_aefe) -> *mut tuple_CopyableAny_aefe { __to_address_87f1(__i) }
}

impl __unwrap_iter_impl_c449 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_CopyableAny_CopyableAny) -> *mut tuple_CopyableAny_CopyableAny {
        __to_address_tuple_CopyableAny_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_tuple_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_CopyableAny) -> *mut tuple_CopyableAny {
        __to_address_tuple_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_3554 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_b38f) -> *mut tuple_b38f { __to_address_928f(__i) }
}

impl __unwrap_iter_impl_7418 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_1705) -> *mut tuple_1705 { __to_address_3b1b(__i) }
}

impl __unwrap_iter_impl_3b30 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_c20e) -> *mut tuple_c20e { __to_address_4a46(__i) }
}

impl __unwrap_iter_impl_6a4f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_5abf) -> *mut tuple_5abf { __to_address_d7e9(__i) }
}

impl __unwrap_iter_impl_d62e {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_8723) -> *mut tuple_8723 { __to_address_a1f4(__i) }
}

impl __unwrap_iter_impl_5a9a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_59c5) -> *mut tuple_59c5 { __to_address_7c26(__i) }
}

impl __unwrap_iter_impl_c79f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_cefd) -> *mut tuple_cefd { __to_address_df81(__i) }
}

impl __unwrap_iter_impl_3d86 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_225c) -> *mut tuple_225c { __to_address_f38d(__i) }
}

impl __unwrap_iter_impl_cc1c {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_292b) -> *mut tuple_292b { __to_address_b568(__i) }
}

impl __unwrap_iter_impl_cb32 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_ElementOfImplCorpusType_u8) -> *mut tuple_ElementOfImplCorpusType_u8 {
        __to_address_tuple_ElementOfImplCorpusType_u8(__i)
    }
}

impl __unwrap_iter_impl_8f25 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_ElementOfImplCorpusType) -> *mut tuple_ElementOfImplCorpusType {
        __to_address_tuple_ElementOfImplCorpusType(__i)
    }
}

impl __unwrap_iter_impl_93ce {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        __to_address_1d37(__i)
    }
}

impl __unwrap_iter_impl_tuple_i32_i32_tuple_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_i32_i32_tuple_i32) -> *mut tuple_i32_i32_tuple_i32 {
        __to_address_tuple_i32_i32_tuple_i32(__i)
    }
}

impl __unwrap_iter_impl_c985 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_i32_i32_vector_u8_bool) -> *mut tuple_i32_i32_vector_u8_bool {
        __to_address_tuple_i32_i32_vector_u8_bool(__i)
    }
}

impl __unwrap_iter_impl_tuple_i32_i32_vector_u8_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_i32_i32_vector_u8) -> *mut tuple_i32_i32_vector_u8 {
        __to_address_tuple_i32_i32_vector_u8(__i)
    }
}

impl __unwrap_iter_impl_tuple_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_i32) -> *mut tuple_i32 { __to_address_tuple_i32(__i) }
}

impl __unwrap_iter_impl_tuple_array_i32_4_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_array_i32_4) -> *mut tuple_array_i32_4 {
        __to_address_tuple_array_i32_4(__i)
    }
}

impl __unwrap_iter_impl_tuple_list_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_list_CopyableAny) -> *mut tuple_list_CopyableAny {
        __to_address_tuple_list_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_tuple_list_i32_list_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_list_i32_list_i32) -> *mut tuple_list_i32_list_i32 {
        __to_address_tuple_list_i32_list_i32(__i)
    }
}

impl __unwrap_iter_impl_b538 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_fff1) -> *mut tuple_fff1 { __to_address_73c7(__i) }
}

impl __unwrap_iter_impl_f9e1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_list_tuple_string_CopyableAny) -> *mut tuple_list_tuple_string_CopyableAny {
        __to_address_1d9b(__i)
    }
}

impl __unwrap_iter_impl_abfb {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_4b37) -> *mut tuple_4b37 { __to_address_f526(__i) }
}

impl __unwrap_iter_impl_bf8d {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_7018) -> *mut tuple_7018 { __to_address_9387(__i) }
}

impl __unwrap_iter_impl_d26a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_a178) -> *mut tuple_a178 { __to_address_dbbd(__i) }
}

impl __unwrap_iter_impl_fe57 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_5bd2) -> *mut tuple_5bd2 { __to_address_50c8(__i) }
}

impl __unwrap_iter_impl_1435 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_44cc) -> *mut tuple_44cc { __to_address_de57(__i) }
}

impl __unwrap_iter_impl_tuple_string_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_string_CopyableAny) -> *mut tuple_string_CopyableAny {
        __to_address_tuple_string_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_tuple_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_string_string) -> *mut tuple_string_string {
        __to_address_tuple_string_string(__i)
    }
}

impl __unwrap_iter_impl_tuple_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_string) -> *mut tuple_string { __to_address_tuple_string(__i) }
}

impl __unwrap_iter_impl_6567 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_8356) -> *mut tuple_8356 { __to_address_15ea(__i) }
}

impl __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_tuple_CopyableAny) -> *mut tuple_tuple_CopyableAny {
        __to_address_tuple_tuple_CopyableAny(__i)
    }
}

impl __unwrap_iter_impl_2c2c {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_tuple_ElementOfImplCorpusType) -> *mut tuple_tuple_ElementOfImplCorpusType {
        __to_address_a88f(__i)
    }
}

impl __unwrap_iter_impl_dc5f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_59d1) -> *mut tuple_59d1 { __to_address_25e9(__i) }
}

impl __unwrap_iter_impl_e16a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_07ea) -> *mut tuple_07ea { __to_address_9c7b(__i) }
}

impl __unwrap_iter_impl_6d4e {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_e895) -> *mut tuple_e895 { __to_address_45ff(__i) }
}

impl __unwrap_iter_impl_6592 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_7caf) -> *mut tuple_7caf { __to_address_7adf(__i) }
}

impl __unwrap_iter_impl_6638 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_8365) -> *mut tuple_8365 { __to_address_1c4f(__i) }
}

impl __unwrap_iter_impl_69a8 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_d73d) -> *mut tuple_d73d { __to_address_96c8(__i) }
}

impl __unwrap_iter_impl_bb6d {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_f893) -> *mut tuple_f893 { __to_address_ec60(__i) }
}

impl __unwrap_iter_impl_tuple_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_variant_Flag_Flag) -> *mut tuple_variant_Flag_Flag {
        __to_address_tuple_variant_Flag_Flag(__i)
    }
}

impl __unwrap_iter_impl_tuple_vector_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_vector_i32_i32) -> *mut tuple_vector_i32_i32 {
        __to_address_tuple_vector_i32_i32(__i)
    }
}

impl __unwrap_iter_impl_6b40 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_u8_ElementOfImplCorpusType) -> *mut tuple_u8_ElementOfImplCorpusType {
        __to_address_tuple_u8_ElementOfImplCorpusType(__i)
    }
}

impl __unwrap_iter_impl_tuple_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_u32) -> *mut tuple_u32 { __to_address_tuple_u32(__i) }
}

impl __unwrap_iter_impl_a036 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_i8_ElementOfImplCorpusType) -> *mut variant_i8_ElementOfImplCorpusType {
        __to_address_eff7(__i)
    }
}

impl __unwrap_iter_impl_2c4d {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_CopyableAny_dc04) -> *mut variant_CopyableAny_dc04 {
        __to_address_4e9b(__i)
    }
}

impl __unwrap_iter_impl_9da9 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_CopyableAny_f486) -> *mut variant_CopyableAny_f486 {
        __to_address_4ca7(__i)
    }
}

impl __unwrap_iter_impl_1b89 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_ede0) -> *mut variant_ede0 { __to_address_9f50(__i) }
}

impl __unwrap_iter_impl_db64 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_ElementOfImplCorpusType_i32) -> *mut variant_ElementOfImplCorpusType_i32 {
        __to_address_9af9(__i)
    }
}

impl __unwrap_iter_impl_d2d2 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_d3fa) -> *mut variant_d3fa { __to_address_1a79(__i) }
}

impl __unwrap_iter_impl_39ff {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_e1d0) -> *mut variant_e1d0 { __to_address_a8fa(__i) }
}

impl __unwrap_iter_impl_3a1f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_ElementOfImplCorpusType_u32) -> *mut variant_ElementOfImplCorpusType_u32 {
        __to_address_7c9e(__i)
    }
}

impl __unwrap_iter_impl_6909 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_09ab) -> *mut variant_09ab { __to_address_f346(__i) }
}

impl __unwrap_iter_impl_18c9 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_00fe) -> *mut variant_00fe { __to_address_9434(__i) }
}

impl __unwrap_iter_impl_8075 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_37e9) -> *mut variant_37e9 { __to_address_2ca4(__i) }
}

impl __unwrap_iter_impl_99f9 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_1f78) -> *mut variant_1f78 { __to_address_b1c4(__i) }
}

impl __unwrap_iter_impl_variant_Flag_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_Flag_Flag) -> *mut variant_Flag_Flag {
        __to_address_variant_Flag_Flag(__i)
    }
}

impl __unwrap_iter_impl_vector_Edge_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut vector_Edge) -> *mut vector_Edge { __to_address_vector_Edge(__i) }
}

impl __unwrap_iter_impl_vector_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut vector_i32) -> *mut vector_i32 { __to_address_vector_i32(__i) }
}

impl __unwrap_iter_impl_vector_string_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut vector_string) -> *mut vector_string { __to_address_vector_string(__i) }
}

impl __unwrap_iter_impl_Matcher_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Matcher_Node_ptr) -> *mut Matcher_Node_ptr { __to_address_Matcher_Node_ptr(__i) }
}

impl __unwrap_iter_impl_DefaultExportKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DefaultExportKind) -> *mut DefaultExportKind {
        __to_address_DefaultExportKind(__i)
    }
}

impl __unwrap_iter_impl_DriverActionKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DriverActionKind) -> *mut DriverActionKind { __to_address_DriverActionKind(__i) }
}

impl __unwrap_iter_impl_DriverActionSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DriverActionSpec) -> *mut DriverActionSpec { __to_address_DriverActionSpec(__i) }
}

impl __unwrap_iter_impl_EdgeKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut EdgeKind) -> *mut EdgeKind { __to_address_EdgeKind(__i) }
}

impl __unwrap_iter_impl_EdgeSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut EdgeSpec) -> *mut EdgeSpec { __to_address_EdgeSpec(__i) }
}

impl __unwrap_iter_impl_OpKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut OpKind) -> *mut OpKind { __to_address_OpKind(__i) }
}

impl __unwrap_iter_impl_SourceModuleSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SourceModuleSpec) -> *mut SourceModuleSpec { __to_address_SourceModuleSpec(__i) }
}

impl __unwrap_iter_impl_StmtSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut StmtSpec) -> *mut StmtSpec { __to_address_StmtSpec(__i) }
}

impl __unwrap_iter_impl_SyntheticModuleKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SyntheticModuleKind) -> *mut SyntheticModuleKind {
        __to_address_SyntheticModuleKind(__i)
    }
}

impl __unwrap_iter_impl_ThenSettleKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ThenSettleKind) -> *mut ThenSettleKind { __to_address_ThenSettleKind(__i) }
}

impl __unwrap_iter_impl_WrapperKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WrapperKind) -> *mut WrapperKind { __to_address_WrapperKind(__i) }
}

impl __unwrap_iter_impl_Local_String__ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Local_String_) -> *mut Local_String_ { __to_address_Local_String_(__i) }
}

impl __unwrap_iter_impl_Chunk_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        __Cr___to_address_Chunk_Chunk_ptr_141_92ffa(__i)
    }
}

impl __unwrap_iter_impl_NonTrivial_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut NonTrivial_i32) -> *mut NonTrivial_i32 { __to_address_NonTrivial_i32(__i) }
}

impl __unwrap_iter_impl_SharedFlag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SharedFlag) -> *mut SharedFlag { __to_address_SharedFlag(__i) }
}

impl __unwrap_iter_impl_ScopeType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ScopeIterator_ScopeType) -> *mut ScopeIterator_ScopeType {
        __to_address_ScopeType(__i)
    }
}

impl __unwrap_iter_impl_ObjectRequest_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut InnerPointerResolutionTest_ObjectRequest,
    ) -> *mut InnerPointerResolutionTest_ObjectRequest {
        __to_address_ObjectRequest(__i)
    }
}

impl __unwrap_iter_impl_SnapshotScopeId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SnapshotScopeId) -> *mut SnapshotScopeId { __to_address_SnapshotScopeId(__i) }
}

impl __unwrap_iter_impl_FlagAndName_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FlagAndName) -> *mut FlagAndName { __to_address_FlagAndName(__i) }
}

impl __unwrap_iter_impl_Handle_FixedArray_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Handle_FixedArray) -> *mut Handle_FixedArray {
        __to_address_Handle_FixedArray(__i)
    }
}

impl __unwrap_iter_impl_Handle_JSArray_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Handle_JSArray) -> *mut Handle_JSArray { __to_address_Handle_JSArray(__i) }
}

impl __unwrap_iter_impl_const_HeapEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut HeapEntry) -> *const *mut HeapEntry {
        __to_address_const_HeapEntry_ptr(__i)
    }
}

impl __unwrap_iter_impl_MicrotaskQueueTestConfig_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MicrotaskQueueTestConfig) -> *mut MicrotaskQueueTestConfig {
        __to_address_MicrotaskQueueTestConfig(__i)
    }
}

impl __unwrap_iter_impl_NumberFormatSpan_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut NumberFormatSpan) -> *mut NumberFormatSpan { __to_address_NumberFormatSpan(__i) }
}

impl __unwrap_iter_impl_FunctionId_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Runtime_FunctionId) -> *mut Runtime_FunctionId { __to_address_FunctionId(__i) }
}

impl __unwrap_iter_impl_Tagged_Object_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Tagged_Object) -> *mut Tagged_Object { __to_address_Tagged_Object(__i) }
}

impl __unwrap_iter_impl_ParameterType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ParameterType) -> *mut ParameterType { __to_address_ParameterType(__i) }
}

impl __unwrap_iter_impl_AllocatedOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AllocatedOperand) -> *mut AllocatedOperand { __to_address_AllocatedOperand(__i) }
}

impl __unwrap_iter_impl_ConstantOperand_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ConstantOperand) -> *mut ConstantOperand { __to_address_ConstantOperand(__i) }
}

impl __unwrap_iter_impl_ElementAccess_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ElementAccess) -> *mut ElementAccess { __to_address_ElementAccess(__i) }
}

impl __unwrap_iter_impl_573b {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut FrameStateDescriptor) -> *mut *mut *mut FrameStateDescriptor {
        __to_address_FrameStateDescriptor_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_Instruction_ptr_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut *mut Instruction) -> *mut *mut *mut Instruction {
        __to_address_Instruction_ptr_ptr(__i)
    }
}

impl __unwrap_iter_impl_WriteBarrierKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WriteBarrierKind) -> *mut WriteBarrierKind { __to_address_WriteBarrierKind(__i) }
}

impl __Cr___unwrap_iter_impl_SharedOperator_ptr_1_3d49f {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SharedOperator) -> *mut SharedOperator {
        __Cr___to_address_SharedOperator_SharedOperator_ptr_141_2079a(__i)
    }
}

impl __Cr___unwrap_iter_impl_SharedOperator_ptr_1_d3650 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        __Cr___to_address_SharedOperator_SharedOperator_ptr_141_138a8(__i)
    }
}

impl __unwrap_iter_impl_PureOperator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PureOperator) -> *mut PureOperator { __to_address_PureOperator(__i) }
}

impl __unwrap_iter_impl_BinaryOperation_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BinaryOperation) -> *mut BinaryOperation { __to_address_BinaryOperation(__i) }
}

impl __unwrap_iter_impl_LoadWithToInt64Extension_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut LoadWithToInt64Extension) -> *mut LoadWithToInt64Extension {
        __to_address_LoadWithToInt64Extension(__i)
    }
}

impl __unwrap_iter_impl_MachInst2_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MachInst2) -> *mut MachInst2 { __to_address_MachInst2(__i) }
}

impl __unwrap_iter_impl_MemoryAccess_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut MemoryAccess) -> *mut MemoryAccess { __to_address_MemoryAccess(__i) }
}

impl __unwrap_iter_impl_AddOrSub128_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AddOrSub128) -> *mut AddOrSub128 { __to_address_AddOrSub128(__i) }
}

impl __unwrap_iter_impl_ArchShuffle_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ArchShuffle) -> *mut ArchShuffle { __to_address_ArchShuffle(__i) }
}

impl __unwrap_iter_impl_BoundedLoop_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BoundedLoop) -> *mut BoundedLoop { __to_address_BoundedLoop(__i) }
}

impl __unwrap_iter_impl_BoundedPartialLoop_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BoundedPartialLoop) -> *mut BoundedPartialLoop {
        __to_address_BoundedPartialLoop(__i)
    }
}

impl __unwrap_iter_impl_Float32Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Float32Type) -> *mut Float32Type { __to_address_Float32Type(__i) }
}

impl __unwrap_iter_impl_Float64Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Float64Type) -> *mut Float64Type { __to_address_Float64Type(__i) }
}

impl __unwrap_iter_impl_OverflowBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut OverflowBinopOp) -> *mut OverflowBinopOp { __to_address_OverflowBinopOp(__i) }
}

impl __unwrap_iter_impl_ShuffleWithZeroInput_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ShuffleWithZeroInput) -> *mut ShuffleWithZeroInput {
        __to_address_ShuffleWithZeroInput(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_4112c(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c69ae(__i)
    }
}

impl __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut SnapshotTable_i32_SnapshotData) -> *mut *mut SnapshotTable_i32_SnapshotData {
        __Cr___to_address_SnapshotData_ptr_SnapshotData_ptr_ptr_141_c1d0e(__i)
    }
}

impl __unwrap_iter_impl_158b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        __to_address_dccb(__i)
    }
}

impl __unwrap_iter_impl_0d97 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut SnapshotTableEntry_i32_Data) -> *mut *mut SnapshotTableEntry_i32_Data {
        __to_address_SnapshotTableEntry_i32_Data_ptr(__i)
    }
}

impl __unwrap_iter_impl_c64e {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        __to_address_7864(__i)
    }
}

impl __unwrap_iter_impl_SwizzleConstants_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SwizzleConstants) -> *mut SwizzleConstants { __to_address_SwizzleConstants(__i) }
}

impl __unwrap_iter_impl_Word32Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Word32Type) -> *mut Word32Type { __to_address_Word32Type(__i) }
}

impl __unwrap_iter_impl_Word64Type_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Word64Type) -> *mut Word64Type { __to_address_Word64Type(__i) }
}

impl __unwrap_iter_impl_TestCaseData_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut TestCaseData) -> *mut TestCaseData { __to_address_TestCaseData(__i) }
}

impl __unwrap_iter_impl_Flag_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Flag) -> *mut Flag { __to_address_Flag(__i) }
}

impl __unwrap_iter_impl_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Node) -> *mut *mut Node { __to_address_Node_ptr(__i) }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Node) -> *const *mut Node { __to_address_const_Node_ptr(__i) }
}

impl __unwrap_iter_impl_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_Symbol_ptr_ptr_be1a5(__i: *mut *mut Symbol) -> *mut *mut Symbol {
        __to_address_Symbol_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_Symbol_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_Symbol_ptr_ptr_df816(__i: *const *mut Symbol) -> *const *mut Symbol {
        __to_address_const_Symbol_ptr(__i)
    }
}

impl __unwrap_iter_impl_BreakPoint_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BreakHandler_BreakPoint) -> *mut BreakHandler_BreakPoint {
        __to_address_BreakPoint(__i)
    }
}

impl __unwrap_iter_impl_BreakpointValues_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *mut CollectValuesBreakHandler_BreakpointValues,
    ) -> *mut CollectValuesBreakHandler_BreakpointValues {
        __to_address_BreakpointValues(__i)
    }
}

impl __unwrap_iter_impl_DebugSideTableEntry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DebugSideTableEntry) -> *mut DebugSideTableEntry {
        __to_address_DebugSideTableEntry(__i)
    }
}

impl __unwrap_iter_impl_AddressType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AddressType) -> *mut AddressType { __to_address_AddressType(__i) }
}

impl __unwrap_iter_impl_CompileType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CompileType) -> *mut CompileType { __to_address_CompileType(__i) }
}

impl __unwrap_iter_impl_FuzzBinopOp_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FuzzBinopOp) -> *mut FuzzBinopOp { __to_address_FuzzBinopOp(__i) }
}

impl __unwrap_iter_impl_FuzzExtMulPairwiseTree_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FuzzExtMulPairwiseTree) -> *mut FuzzExtMulPairwiseTree {
        __to_address_FuzzExtMulPairwiseTree(__i)
    }
}

impl __unwrap_iter_impl_GenericKind_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut GenericKind) -> *mut GenericKind { __to_address_GenericKind(__i) }
}

impl __unwrap_iter_impl_Nullability_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Nullability) -> *mut Nullability { __to_address_Nullability(__i) }
}

impl __unwrap_iter_impl_TrapHandlerStyle_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut TrapHandlerStyle) -> *mut TrapHandlerStyle { __to_address_TrapHandlerStyle(__i) }
}

impl __unwrap_iter_impl_WasmCodeRange_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmCodeRange) -> *mut WasmCodeRange { __to_address_WasmCodeRange(__i) }
}

impl __unwrap_iter_impl_WasmOpcode_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmOpcode) -> *mut WasmOpcode { __to_address_WasmOpcode(__i) }
}

impl __unwrap_iter_impl_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmValue) -> *mut WasmValue { __to_address_WasmValue(__i) }
}

impl __unwrap_iter_impl_FieldType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut FieldType) -> *mut FieldType { __to_address_FieldType(__i) }
}

impl __unwrap_iter_impl_Module_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Module) -> *mut Module { __to_address_Module(__i) }
}

impl __unwrap_iter_impl_RecursionGroup_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut RecursionGroup) -> *mut RecursionGroup { __to_address_RecursionGroup(__i) }
}

impl __unwrap_iter_impl_SubType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut SubType) -> *mut SubType { __to_address_SubType(__i) }
}

impl __unwrap_iter_impl_ValType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ValType) -> *mut ValType { __to_address_ValType(__i) }
}

impl __unwrap_iter_impl_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut rt::c_void) -> *mut *mut rt::c_void { __to_address_void_ptr(__i) }
}

impl __unwrap_iter_impl_const_void_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut rt::c_void) -> *const *mut rt::c_void {
        __Cr___to_address_const_void_ptr_void_ptr_ptr_141_26c95(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_95a2(
    __i: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __unwrap_iter_impl_GenerationLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Value_ptr_1916(__i: *mut Value) -> *mut Value {
    __unwrap_iter_impl_Value_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e63e(
    __i: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __unwrap_iter_impl_LastEdgeAndCounter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_OldLimit_ptr_40e1(
    __i: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __unwrap_iter_impl_OldLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestCase_ptr_98f5(
    __i: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_58755::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestCase_ptr_6da7(
    __i: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_3d5a3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestCase_ptr_0268(
    __i: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_902c8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestCase_ptr_ced1(
    __i: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_85402::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_YoungLimit_ptr_ff69(
    __i: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __unwrap_iter_impl_YoungLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_0075(__i: raw_hash_set_2a54_iterator) -> raw_hash_set_2a54_iterator {
    __Cr___unwrap_iter_impl_iterator_0_e88c1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_ad75(__i: raw_hash_set_9456_iterator) -> raw_hash_set_9456_iterator {
    __Cr___unwrap_iter_impl_iterator_0_83307::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_5934(__i: raw_hash_set_939e_iterator) -> raw_hash_set_939e_iterator {
    __Cr___unwrap_iter_impl_iterator_0_7fe6b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_e28d(__i: raw_hash_set_ea0c_iterator) -> raw_hash_set_ea0c_iterator {
    __Cr___unwrap_iter_impl_iterator_0_cbfd3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_dbbc(
    __i: raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> raw_hash_set_FlatHashSetPolicy_u8_iterator {
    __Cr___unwrap_iter_impl_iterator_0_378a0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_7a9d(
    __i: raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> raw_hash_set_FlatHashSetPolicy_u32_iterator {
    __Cr___unwrap_iter_impl_iterator_0_b220d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_iterator_67c1(
    __i: raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> raw_hash_set_FlatHashSetPolicy_u16_iterator {
    __Cr___unwrap_iter_impl_iterator_0_ec0c0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6918(
    __i: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __unwrap_iter_impl_const_GenerationLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Value_ptr_ebb4(__i: *const Value) -> *const Value {
    __Cr___unwrap_iter_impl_const_Value_ptr_1_4c4ea::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4100(
    __i: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __unwrap_iter_impl_const_LastEdgeAndCounter_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c158(
    __i: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __unwrap_iter_impl_const_OldLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7fa3(
    __i: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_const_TestCase_ptr_1_14282::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eafc(
    __i: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_const_TestCase_ptr_1_230aa::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5556(
    __i: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_const_TestCase_ptr_1_71f85::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_71d8(
    __i: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_const_TestCase_ptr_1_e5196::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_19cc(
    __i: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __unwrap_iter_impl_const_YoungLimit_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9af4(__i: *const CustomSpaceIndex) -> *const CustomSpaceIndex {
    __unwrap_iter_impl_const_CustomSpaceIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e8bf(__i: *const CopyableAny) -> *const CopyableAny {
    __unwrap_iter_impl_const_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2978(__i: *const DictionaryEntry_string) -> *const DictionaryEntry_string {
    __unwrap_iter_impl_2615::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_038b(__i: *const DictionaryEntry_vector_i32) -> *const DictionaryEntry_vector_i32 {
    __unwrap_iter_impl_6678::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0d09(__i: *const DictionaryEntry_vector_u8) -> *const DictionaryEntry_vector_u8 {
    __unwrap_iter_impl_e4f3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d88e(__i: *const DictionaryEntry_vector_u16) -> *const DictionaryEntry_vector_u16 {
    __unwrap_iter_impl_3f47::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fbfa(__i: *const ElementOfImplCorpusType) -> *const ElementOfImplCorpusType {
    __unwrap_iter_impl_1f8a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Edge_ptr_883b(__i: *const RegexpDFA_Edge) -> *const RegexpDFA_Edge {
    __unwrap_iter_impl_const_Edge_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_State_ptr_794f(__i: *const RegexpDFA_State) -> *const RegexpDFA_State {
    __unwrap_iter_impl_const_State_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c2fa(
    __i: *const RegexpDFA_State_StateTransition,
) -> *const RegexpDFA_State_StateTransition {
    __unwrap_iter_impl_const_StateTransition_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e2ee(__i: *const ASTNode) -> *const ASTNode {
    __unwrap_iter_impl_const_ASTNode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_68fe(__i: *const IRObject) -> *const IRObject {
    __unwrap_iter_impl_const_IRObject_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i16_ptr_83eb(__i: *const i16) -> *const i16 {
    __unwrap_iter_impl_const_i16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i8_ptr_0d33(__i: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f1bc(__i: *const array_f64_8) -> *const array_f64_8 {
    __unwrap_iter_impl_const_array_f64_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5037(__i: *const array_f32_16) -> *const array_f32_16 {
    __unwrap_iter_impl_const_array_f32_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6f1f(__i: *const array_f32_8) -> *const array_f32_8 {
    __unwrap_iter_impl_const_array_f32_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c07d(__i: *const array_i32_4) -> *const array_i32_4 {
    __unwrap_iter_impl_const_array_i32_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9ae1(__i: *const array_i16_16) -> *const array_i16_16 {
    __unwrap_iter_impl_const_array_i16_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a8f1(__i: *const array_i8_32) -> *const array_i8_32 {
    __unwrap_iter_impl_const_array_i8_32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0e41(__i: *const array_u8_16) -> *const array_u8_16 {
    __unwrap_iter_impl_const_array_u8_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ed30(__i: *const array_u8_32) -> *const array_u8_32 {
    __unwrap_iter_impl_const_array_u8_32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1bcc(__i: *const array_usize_12) -> *const array_usize_12 {
    __unwrap_iter_impl_const_array_usize_12_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fb53(__i: *const array_usize_4) -> *const array_usize_4 {
    __unwrap_iter_impl_const_array_usize_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3810(__i: *const array_usize_8) -> *const array_usize_8 {
    __unwrap_iter_impl_const_array_usize_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4ec6(__i: *const array_u16_16) -> *const array_u16_16 {
    __unwrap_iter_impl_const_array_u16_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4dec(__i: *const list_CopyableAny) -> *const list_CopyableAny {
    __unwrap_iter_impl_const_list_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d8e4(__i: *const list_ElementOfImplCorpusType) -> *const list_ElementOfImplCorpusType {
    __unwrap_iter_impl_242e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_44f9(__i: *const list_i32) -> *const list_i32 {
    __unwrap_iter_impl_const_list_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ae0f(__i: *const list_tuple_i8) -> *const list_tuple_i8 {
    __unwrap_iter_impl_const_list_tuple_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6b73(__i: *const list_db77) -> *const list_db77 { __unwrap_iter_impl_1938::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_ff74(
    __i: *const list_tuple_ElementOfImplCorpusType_u8,
) -> *const list_tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_7c5e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2300(__i: *const list_6dd3) -> *const list_6dd3 { __unwrap_iter_impl_dedd::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_932e(__i: *const list_tuple_string_CopyableAny) -> *const list_tuple_string_CopyableAny {
    __unwrap_iter_impl_5e7d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b533(__i: *const list_ff33) -> *const list_ff33 { __unwrap_iter_impl_f0d4::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_c0f3(__i: *const list_98dd) -> *const list_98dd { __unwrap_iter_impl_e5a9::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_a209(__i: *const list_c7b7) -> *const list_c7b7 { __unwrap_iter_impl_7631::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4f10(__i: *const list_c801) -> *const list_c801 { __unwrap_iter_impl_d711::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_95ed(
    __i: *const list_tuple_u8_ElementOfImplCorpusType,
) -> *const list_tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_6219::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fac0(__i: *const list_24c3) -> *const list_24c3 { __unwrap_iter_impl_504b::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_6a87(__i: *const pair_const_i8_ptr_const_i8_ptr) -> *const pair_const_i8_ptr_const_i8_ptr {
    __unwrap_iter_impl_e8ae::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8396(
    __i: *const pair_const_UseCounterFeature_i32,
) -> *const pair_const_UseCounterFeature_i32 {
    __unwrap_iter_impl_e38f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a5c(__i: *const pair_f64_usize) -> *const pair_f64_usize {
    __unwrap_iter_impl_const_pair_f64_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7d0d(__i: *const pair_string_usize) -> *const pair_string_usize {
    __unwrap_iter_impl_const_pair_string_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d61f(__i: *const pair_string_ByteSize) -> *const pair_string_ByteSize {
    __unwrap_iter_impl_const_pair_string_ByteSize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cad4(__i: *const pair_vector_i32_vector_i32) -> *const pair_vector_i32_vector_i32 {
    __unwrap_iter_impl_7c08::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_894f(__i: *const pair_3bd7) -> *const pair_3bd7 { __unwrap_iter_impl_cb4d::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_0867(__i: *const tuple_bool) -> *const tuple_bool {
    __unwrap_iter_impl_const_tuple_bool_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f528(__i: *const tuple_i8) -> *const tuple_i8 {
    __unwrap_iter_impl_const_tuple_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2a52(__i: *const tuple_const_i8_ptr_i32) -> *const tuple_const_i8_ptr_i32 {
    __unwrap_iter_impl_7a0a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1840(__i: *const tuple_f64) -> *const tuple_f64 {
    __unwrap_iter_impl_const_tuple_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eba0(__i: *const tuple_CopyableAny_7dda) -> *const tuple_CopyableAny_7dda {
    __unwrap_iter_impl_d169::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7cde(__i: *const tuple_CopyableAny_aefe) -> *const tuple_CopyableAny_aefe {
    __unwrap_iter_impl_8f9c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_db69(__i: *const tuple_CopyableAny_CopyableAny) -> *const tuple_CopyableAny_CopyableAny {
    __unwrap_iter_impl_6244::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_99be(__i: *const tuple_CopyableAny) -> *const tuple_CopyableAny {
    __unwrap_iter_impl_const_tuple_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d5e7(__i: *const tuple_b38f) -> *const tuple_b38f { __unwrap_iter_impl_e65e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_1f20(__i: *const tuple_1705) -> *const tuple_1705 { __unwrap_iter_impl_878e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_18ac(__i: *const tuple_c20e) -> *const tuple_c20e { __unwrap_iter_impl_d185::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_a9b5(__i: *const tuple_5abf) -> *const tuple_5abf { __unwrap_iter_impl_5703::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_7407(__i: *const tuple_8723) -> *const tuple_8723 { __unwrap_iter_impl_1fd1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_a276(__i: *const tuple_59c5) -> *const tuple_59c5 { __unwrap_iter_impl_ca4d::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_49cc(__i: *const tuple_cefd) -> *const tuple_cefd { __unwrap_iter_impl_b93c::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_c105(__i: *const tuple_225c) -> *const tuple_225c { __unwrap_iter_impl_7cdd::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f759(__i: *const tuple_292b) -> *const tuple_292b { __unwrap_iter_impl_038e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4d30(
    __i: *const tuple_ElementOfImplCorpusType_u8,
) -> *const tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_d71d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5810(__i: *const tuple_ElementOfImplCorpusType) -> *const tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_c9a4::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6887(
    __i: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *const tuple_ASTNode_CopyableAny_CopyableAny {
    __unwrap_iter_impl_cb42::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_495f(__i: *const tuple_i32_i32_tuple_i32) -> *const tuple_i32_i32_tuple_i32 {
    __unwrap_iter_impl_899b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_009c(__i: *const tuple_i32_i32_vector_u8_bool) -> *const tuple_i32_i32_vector_u8_bool {
    __unwrap_iter_impl_aae3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3c9f(__i: *const tuple_i32_i32_vector_u8) -> *const tuple_i32_i32_vector_u8 {
    __unwrap_iter_impl_653a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_99b5(__i: *const tuple_i32) -> *const tuple_i32 {
    __unwrap_iter_impl_const_tuple_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0cb0(__i: *const tuple_array_i32_4) -> *const tuple_array_i32_4 {
    __unwrap_iter_impl_const_tuple_array_i32_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_abbf(__i: *const tuple_list_CopyableAny) -> *const tuple_list_CopyableAny {
    __unwrap_iter_impl_8b51::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_04eb(__i: *const tuple_list_i32_list_i32) -> *const tuple_list_i32_list_i32 {
    __unwrap_iter_impl_e37e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4a49(__i: *const tuple_fff1) -> *const tuple_fff1 { __unwrap_iter_impl_2de2::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_98c0(
    __i: *const tuple_list_tuple_string_CopyableAny,
) -> *const tuple_list_tuple_string_CopyableAny {
    __unwrap_iter_impl_dc5d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e69b(__i: *const tuple_4b37) -> *const tuple_4b37 { __unwrap_iter_impl_9412::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_b99c(__i: *const tuple_7018) -> *const tuple_7018 { __unwrap_iter_impl_94dd::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4842(__i: *const tuple_a178) -> *const tuple_a178 { __unwrap_iter_impl_cd03::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f548(__i: *const tuple_5bd2) -> *const tuple_5bd2 { __unwrap_iter_impl_b5b2::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_415f(__i: *const tuple_44cc) -> *const tuple_44cc { __unwrap_iter_impl_783e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f4d0(__i: *const tuple_string_CopyableAny) -> *const tuple_string_CopyableAny {
    __unwrap_iter_impl_94ab::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f872(__i: *const tuple_string_string) -> *const tuple_string_string {
    __unwrap_iter_impl_const_tuple_string_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3e99(__i: *const tuple_string) -> *const tuple_string {
    __unwrap_iter_impl_const_tuple_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4c36(__i: *const tuple_8356) -> *const tuple_8356 { __unwrap_iter_impl_5fb7::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_536d(__i: *const tuple_tuple_CopyableAny) -> *const tuple_tuple_CopyableAny {
    __unwrap_iter_impl_baa1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ca26(
    __i: *const tuple_tuple_ElementOfImplCorpusType,
) -> *const tuple_tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_52be::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c150(__i: *const tuple_59d1) -> *const tuple_59d1 { __unwrap_iter_impl_93f8::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4961(__i: *const tuple_07ea) -> *const tuple_07ea { __unwrap_iter_impl_6e74::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_6586(__i: *const tuple_e895) -> *const tuple_e895 { __unwrap_iter_impl_6b20::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_0a53(__i: *const tuple_7caf) -> *const tuple_7caf { __unwrap_iter_impl_e191::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4ac5(__i: *const tuple_8365) -> *const tuple_8365 { __unwrap_iter_impl_c8b4::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_cae5(__i: *const tuple_d73d) -> *const tuple_d73d { __unwrap_iter_impl_b2ab::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_60a3(__i: *const tuple_f893) -> *const tuple_f893 { __unwrap_iter_impl_72f8::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_229c(__i: *const tuple_variant_Flag_Flag) -> *const tuple_variant_Flag_Flag {
    __unwrap_iter_impl_ff90::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f109(__i: *const tuple_vector_i32_i32) -> *const tuple_vector_i32_i32 {
    __unwrap_iter_impl_const_tuple_vector_i32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0ccd(
    __i: *const tuple_u8_ElementOfImplCorpusType,
) -> *const tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_0f21::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_049d(__i: *const tuple_u32) -> *const tuple_u32 {
    __unwrap_iter_impl_const_tuple_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bb41(
    __i: *const variant_i8_ElementOfImplCorpusType,
) -> *const variant_i8_ElementOfImplCorpusType {
    __unwrap_iter_impl_bd14::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_64f3(__i: *const variant_CopyableAny_dc04) -> *const variant_CopyableAny_dc04 {
    __unwrap_iter_impl_4116::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1023(__i: *const variant_CopyableAny_f486) -> *const variant_CopyableAny_f486 {
    __unwrap_iter_impl_9ecd::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_87c8(__i: *const variant_ede0) -> *const variant_ede0 {
    __unwrap_iter_impl_fd33::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3215(
    __i: *const variant_ElementOfImplCorpusType_i32,
) -> *const variant_ElementOfImplCorpusType_i32 {
    __unwrap_iter_impl_edd2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2df3(__i: *const variant_d3fa) -> *const variant_d3fa {
    __unwrap_iter_impl_47e0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0b16(__i: *const variant_e1d0) -> *const variant_e1d0 {
    __unwrap_iter_impl_4322::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_de1d(
    __i: *const variant_ElementOfImplCorpusType_u32,
) -> *const variant_ElementOfImplCorpusType_u32 {
    __unwrap_iter_impl_3e58::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_45ba(__i: *const variant_09ab) -> *const variant_09ab {
    __unwrap_iter_impl_b3f0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f234(__i: *const variant_00fe) -> *const variant_00fe {
    __unwrap_iter_impl_fd34::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6f48(__i: *const variant_37e9) -> *const variant_37e9 {
    __unwrap_iter_impl_7a24::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0bac(__i: *const variant_1f78) -> *const variant_1f78 {
    __unwrap_iter_impl_5080::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d665(__i: *const variant_Flag_Flag) -> *const variant_Flag_Flag {
    __unwrap_iter_impl_const_variant_Flag_Flag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_79a7(__i: *const vector_Edge) -> *const vector_Edge {
    __unwrap_iter_impl_const_vector_Edge_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3578(__i: *const vector_i32) -> *const vector_i32 {
    __unwrap_iter_impl_const_vector_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_51da(__i: *const vector_string) -> *const vector_string {
    __unwrap_iter_impl_const_vector_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d3c2(__i: *const Matcher_Node_ptr) -> *const Matcher_Node_ptr {
    __unwrap_iter_impl_const_Matcher_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2914(__i: *const DefaultExportKind) -> *const DefaultExportKind {
    __unwrap_iter_impl_const_DefaultExportKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5c99(__i: *const DriverActionKind) -> *const DriverActionKind {
    __unwrap_iter_impl_const_DriverActionKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fff0(__i: *const EdgeKind) -> *const EdgeKind {
    __unwrap_iter_impl_const_EdgeKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_OpKind_ptr_4950(__i: *const OpKind) -> *const OpKind {
    __unwrap_iter_impl_const_OpKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_91ee(__i: *const SyntheticModuleKind) -> *const SyntheticModuleKind {
    __unwrap_iter_impl_const_SyntheticModuleKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0b4d(__i: *const ThenSettleKind) -> *const ThenSettleKind {
    __unwrap_iter_impl_const_ThenSettleKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fcb7(__i: *const WrapperKind) -> *const WrapperKind {
    __unwrap_iter_impl_const_WrapperKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_88ae(__i: *const Local_String_) -> *const Local_String_ {
    __unwrap_iter_impl_const_Local_String__ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Chunk_ptr_01bb(
    __i: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __unwrap_iter_impl_const_Chunk_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_028e(__i: *const NonTrivial_i32) -> *const NonTrivial_i32 {
    __unwrap_iter_impl_const_NonTrivial_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5d42(__i: *const SharedFlag) -> *const SharedFlag {
    __unwrap_iter_impl_const_SharedFlag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a636(__i: *const ScopeIterator_ScopeType) -> *const ScopeIterator_ScopeType {
    __unwrap_iter_impl_const_ScopeType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c6f9(
    __i: *const InnerPointerResolutionTest_ObjectRequest,
) -> *const InnerPointerResolutionTest_ObjectRequest {
    __unwrap_iter_impl_const_ObjectRequest_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5157(__i: *const SnapshotScopeId) -> *const SnapshotScopeId {
    __unwrap_iter_impl_const_SnapshotScopeId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7e29(__i: *const FlagAndName) -> *const FlagAndName {
    __unwrap_iter_impl_const_FlagAndName_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ade4(__i: *const Handle_JSArray) -> *const Handle_JSArray {
    __unwrap_iter_impl_const_Handle_JSArray_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_44f4(__i: *const MicrotaskQueueTestConfig) -> *const MicrotaskQueueTestConfig {
    __unwrap_iter_impl_88ee::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d2df(__i: *const NumberFormatSpan) -> *const NumberFormatSpan {
    __unwrap_iter_impl_const_NumberFormatSpan_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4e3d(__i: *const Runtime_FunctionId) -> *const Runtime_FunctionId {
    __unwrap_iter_impl_const_FunctionId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1569(__i: *const Tagged_Object) -> *const Tagged_Object {
    __unwrap_iter_impl_const_Tagged_Object_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5d7f(__i: *const ParameterType) -> *const ParameterType {
    __unwrap_iter_impl_const_ParameterType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_413f(__i: *const AllocatedOperand) -> *const AllocatedOperand {
    __unwrap_iter_impl_const_AllocatedOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eabd(__i: *const ConstantOperand) -> *const ConstantOperand {
    __unwrap_iter_impl_const_ConstantOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_620e(__i: *const ElementAccess) -> *const ElementAccess {
    __unwrap_iter_impl_const_ElementAccess_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5da1(__i: *const InstructionOperand) -> *const InstructionOperand {
    __unwrap_iter_impl_const_InstructionOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_78e9(__i: *const WriteBarrierKind) -> *const WriteBarrierKind {
    __unwrap_iter_impl_const_WriteBarrierKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c15e(__i: *const SharedOperator) -> *const SharedOperator {
    __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_9b768::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3223(
    __i: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_20bf9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_690d(__i: *const PureOperator) -> *const PureOperator {
    __unwrap_iter_impl_const_PureOperator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_540b(__i: *const BinaryOperation) -> *const BinaryOperation {
    __unwrap_iter_impl_const_BinaryOperation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_de65(__i: *const LoadWithToInt64Extension) -> *const LoadWithToInt64Extension {
    __unwrap_iter_impl_b329::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fe46(__i: *const MachInst2) -> *const MachInst2 {
    __unwrap_iter_impl_const_MachInst2_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5825(__i: *const MemoryAccess) -> *const MemoryAccess {
    __unwrap_iter_impl_const_MemoryAccess_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6df2(__i: *const AddOrSub128) -> *const AddOrSub128 {
    __unwrap_iter_impl_const_AddOrSub128_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fc7e(__i: *const ArchShuffle) -> *const ArchShuffle {
    __unwrap_iter_impl_const_ArchShuffle_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e0f7(__i: *const BoundedLoop) -> *const BoundedLoop {
    __unwrap_iter_impl_const_BoundedLoop_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c85b(__i: *const BoundedPartialLoop) -> *const BoundedPartialLoop {
    __unwrap_iter_impl_const_BoundedPartialLoop_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0efe(__i: *const Float32Type) -> *const Float32Type {
    __unwrap_iter_impl_const_Float32Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e514(__i: *const Float64Type) -> *const Float64Type {
    __unwrap_iter_impl_const_Float64Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_db9d(__i: *const OverflowBinopOp) -> *const OverflowBinopOp {
    __unwrap_iter_impl_const_OverflowBinopOp_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_aef1(__i: *const ShuffleWithZeroInput) -> *const ShuffleWithZeroInput {
    __unwrap_iter_impl_const_ShuffleWithZeroInput_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0bf5(__i: *const SwizzleConstants) -> *const SwizzleConstants {
    __unwrap_iter_impl_const_SwizzleConstants_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b5c7(__i: *const Word32Type) -> *const Word32Type {
    __unwrap_iter_impl_const_Word32Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_151a(__i: *const Word64Type) -> *const Word64Type {
    __unwrap_iter_impl_const_Word64Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a4cc(__i: *const TestCaseData) -> *const TestCaseData {
    __unwrap_iter_impl_const_TestCaseData_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Flag_ptr_c40a(__i: *const Flag) -> *const Flag {
    __unwrap_iter_impl_const_Flag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_40a4(__i: *const BreakHandler_BreakPoint) -> *const BreakHandler_BreakPoint {
    __unwrap_iter_impl_const_BreakPoint_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ecb5(
    __i: *const CollectValuesBreakHandler_BreakpointValues,
) -> *const CollectValuesBreakHandler_BreakpointValues {
    __unwrap_iter_impl_const_BreakpointValues_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_45a1(__i: *const DebugSideTableEntry) -> *const DebugSideTableEntry {
    __unwrap_iter_impl_const_DebugSideTableEntry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d0ce(__i: *const AddressType) -> *const AddressType {
    __unwrap_iter_impl_const_AddressType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bd11(__i: *const CompileType) -> *const CompileType {
    __unwrap_iter_impl_const_CompileType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Value_ptr_31d4(
    __i: *const DebugSideTable_Entry_Value,
) -> *const DebugSideTable_Entry_Value {
    __Cr___unwrap_iter_impl_const_Value_ptr_1_a3d20::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c261(__i: *const FuzzExtMulPairwiseTree) -> *const FuzzExtMulPairwiseTree {
    __unwrap_iter_impl_d8da::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_38e6(__i: *const GenericKind) -> *const GenericKind {
    __unwrap_iter_impl_const_GenericKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8a2a(__i: *const Nullability) -> *const Nullability {
    __unwrap_iter_impl_const_Nullability_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_254b(__i: *const TrapHandlerStyle) -> *const TrapHandlerStyle {
    __unwrap_iter_impl_const_TrapHandlerStyle_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1445(__i: *const WasmCodeRange) -> *const WasmCodeRange {
    __unwrap_iter_impl_const_WasmCodeRange_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cce8(__i: *const WasmOpcode) -> *const WasmOpcode {
    __unwrap_iter_impl_const_WasmOpcode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6180(__i: *const WasmValue) -> *const WasmValue {
    __unwrap_iter_impl_const_WasmValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ab9(__i: *const FieldType) -> *const FieldType {
    __unwrap_iter_impl_const_FieldType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2fe2(__i: *const RecursionGroup) -> *const RecursionGroup {
    __unwrap_iter_impl_const_RecursionGroup_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_80e9(__i: *const SubType) -> *const SubType {
    __unwrap_iter_impl_const_SubType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d6d2(__i: *const ValType) -> *const ValType {
    __unwrap_iter_impl_const_ValType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_007b(__i: *mut CustomSpaceIndex) -> *mut CustomSpaceIndex {
    __unwrap_iter_impl_CustomSpaceIndex_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_CopyableAny_ptr_24dd(__i: *mut CopyableAny) -> *mut CopyableAny {
    __unwrap_iter_impl_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0edc(__i: *mut DictionaryEntry_string) -> *mut DictionaryEntry_string {
    __unwrap_iter_impl_DictionaryEntry_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5b6a(__i: *mut DictionaryEntry_vector_i32) -> *mut DictionaryEntry_vector_i32 {
    __unwrap_iter_impl_DictionaryEntry_vector_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d943(__i: *mut DictionaryEntry_vector_u8) -> *mut DictionaryEntry_vector_u8 {
    __unwrap_iter_impl_DictionaryEntry_vector_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_98bc(__i: *mut DictionaryEntry_vector_u16) -> *mut DictionaryEntry_vector_u16 {
    __unwrap_iter_impl_DictionaryEntry_vector_u16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1833(__i: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
    __unwrap_iter_impl_ElementOfImplCorpusType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_FuzzTest_ptr_ptr_2ac6(__i: *mut *mut FuzzTest) -> *mut *mut FuzzTest {
    __unwrap_iter_impl_FuzzTest_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Input_ptr_ptr_eee9(
    __i: *mut *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __unwrap_iter_impl_Input_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Edge_ptr_98a1(__i: *mut RegexpDFA_Edge) -> *mut RegexpDFA_Edge {
    __unwrap_iter_impl_Edge_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_State_ptr_f28d(__i: *mut RegexpDFA_State) -> *mut RegexpDFA_State {
    __unwrap_iter_impl_State_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7a7b(__i: *mut RegexpDFA_State_StateTransition) -> *mut RegexpDFA_State_StateTransition {
    __unwrap_iter_impl_StateTransition_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ASTNode_ptr_cce2(__i: *mut ASTNode) -> *mut ASTNode {
    __unwrap_iter_impl_ASTNode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_IRObject_ptr_8ccc(__i: *mut IRObject) -> *mut IRObject {
    __unwrap_iter_impl_IRObject_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_37cb(__i: *mut *mut *mut DFA_State) -> *mut *mut *mut DFA_State {
    __unwrap_iter_impl_State_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Thread_ptr_ptr_d8da(__i: *mut *mut NFA_Thread) -> *mut *mut NFA_Thread {
    __unwrap_iter_impl_Thread_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_IndexValue_ptr_e040(
    __i: *mut SparseArray_i32_IndexValue,
) -> *mut SparseArray_i32_IndexValue {
    __Cr___unwrap_iter_impl_IndexValue_ptr_1_0a795::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_IndexValue_ptr_a7a1(
    __i: *mut SparseArray_Thread_ptr_IndexValue,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    __Cr___unwrap_iter_impl_IndexValue_ptr_1_cdaa7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_632a(__i: *mut *mut WalkState_bool) -> *mut *mut WalkState_bool {
    __unwrap_iter_impl_WalkState_bool_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6de4(__i: *mut *mut WalkState_i32) -> *mut *mut WalkState_i32 {
    __unwrap_iter_impl_WalkState_i32_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_34ee(__i: *mut *mut WalkState_Frag) -> *mut *mut WalkState_Frag {
    __unwrap_iter_impl_WalkState_Frag_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ceed(__i: *mut *mut WalkState_Info_ptr) -> *mut *mut WalkState_Info_ptr {
    __unwrap_iter_impl_WalkState_Info_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ffc(__i: *mut *mut WalkState_Regexp_ptr) -> *mut *mut WalkState_Regexp_ptr {
    __unwrap_iter_impl_WalkState_Regexp_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0918(__i: __bit_iterator_vector_bool_0) -> __bit_iterator_vector_bool_0 {
    __unwrap_iter_impl___bit_iterator_vector_bool_0_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cbef(__i: __bit_iterator_vector_bool_1) -> __bit_iterator_vector_bool_1 {
    __unwrap_iter_impl___bit_iterator_vector_bool_1_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4c69(__i: __map_const_iterator_7d36) -> __map_const_iterator_7d36 {
    __unwrap_iter_impl_dd8d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_287a(__i: __map_const_iterator_7125) -> __map_const_iterator_7125 {
    __unwrap_iter_impl_98ca::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e859(__i: __tree_const_iterator_usize_1501) -> __tree_const_iterator_usize_1501 {
    __unwrap_iter_impl_eb02::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f621(__i: __tree_const_iterator_Node_ptr_cf3d) -> __tree_const_iterator_Node_ptr_cf3d {
    __unwrap_iter_impl_8d0a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1fa8(__i: __tree_const_iterator_void_ptr_6bc2) -> __tree_const_iterator_void_ptr_6bc2 {
    __unwrap_iter_impl_f6e1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_44f5(__i: __wrap_iter_b997) -> *const BasicMember_GCed_50b4 {
    __unwrap_iter_impl_8a15::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8406(__i: __wrap_iter_const_CopyableAny_ptr) -> *const CopyableAny {
    __unwrap_iter_impl_e5dc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_27d7(__i: __wrap_iter_const_DictionaryEntry_string_ptr) -> *const DictionaryEntry_string {
    __unwrap_iter_impl_cdd6::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c991(__i: __wrap_iter_761e) -> *const DictionaryEntry_vector_i32 {
    __unwrap_iter_impl_7104::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5e88(__i: __wrap_iter_37a1) -> *const DictionaryEntry_vector_u8 {
    __unwrap_iter_impl_18a7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3021(__i: __wrap_iter_85cb) -> *const DictionaryEntry_vector_u16 {
    __unwrap_iter_impl_ea68::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7d44(__i: __wrap_iter_const_i16_ptr) -> *const i16 {
    __unwrap_iter_impl___wrap_iter_const_i16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_59dd(__i: __wrap_iter_const_path_ptr) -> *const path {
    __unwrap_iter_impl___wrap_iter_const_path_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7a0c(__i: __wrap_iter_const_pair_i32_i32_ptr) -> *const pair_i32_i32 {
    __unwrap_iter_impl_6dd9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e6fc(__i: __wrap_iter_const_DefaultExportKind_ptr) -> *const DefaultExportKind {
    __unwrap_iter_impl_27f9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d7e4(__i: __wrap_iter_const_DriverActionKind_ptr) -> *const DriverActionKind {
    __unwrap_iter_impl_6dcc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7451(__i: __wrap_iter_const_EdgeKind_ptr) -> *const EdgeKind {
    __unwrap_iter_impl___wrap_iter_const_EdgeKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_dfb2(__i: __wrap_iter_const_OpKind_ptr) -> *const OpKind {
    __unwrap_iter_impl___wrap_iter_const_OpKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5ab0(__i: __wrap_iter_const_SyntheticModuleKind_ptr) -> *const SyntheticModuleKind {
    __unwrap_iter_impl_f9be::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_63ec(__i: __wrap_iter_const_ThenSettleKind_ptr) -> *const ThenSettleKind {
    __unwrap_iter_impl_df55::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a1db(__i: __wrap_iter_const_WrapperKind_ptr) -> *const WrapperKind {
    __unwrap_iter_impl_135c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c858(__i: __wrap_iter_const_SharedFlag_ptr) -> *const SharedFlag {
    __unwrap_iter_impl_d9c0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8a56(__i: __wrap_iter_const_TestClass1_ptr) -> *const TestClass1 {
    __unwrap_iter_impl_82b7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b2a8(__i: __wrap_iter_const_ScopeType_ptr) -> *const ScopeIterator_ScopeType {
    __unwrap_iter_impl_320d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c8bd(__i: __wrap_iter_const_SnapshotScopeId_ptr) -> *const SnapshotScopeId {
    __unwrap_iter_impl_94f2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0463(__i: __wrap_iter_const_FlagAndName_ptr) -> *const FlagAndName {
    __unwrap_iter_impl_d4d7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_75fd(__i: __wrap_iter_const_MachineType_ptr) -> *const MachineType {
    __unwrap_iter_impl_2cdd::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_71ca(__i: __wrap_iter_36f7) -> *const MicrotaskQueueTestConfig {
    __unwrap_iter_impl_1e55::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9daf(__i: __wrap_iter_const_NumberFormatSpan_ptr) -> *const NumberFormatSpan {
    __unwrap_iter_impl_2c67::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_01c2(__i: __wrap_iter_const_FunctionId_ptr) -> *const Runtime_FunctionId {
    __unwrap_iter_impl_2ea3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_32a9(__i: __wrap_iter_const_Tagged_Object_ptr) -> *const Tagged_Object {
    __unwrap_iter_impl_5bca::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_08ec(__i: __wrap_iter_const_WriteBarrierKind_ptr) -> *const WriteBarrierKind {
    __unwrap_iter_impl_80a9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_285a(__i: __wrap_iter_const_DebugSideTableEntry_ptr) -> *const DebugSideTableEntry {
    __unwrap_iter_impl_114c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fe5b(__i: __wrap_iter_const_AddressType_ptr) -> *const AddressType {
    __unwrap_iter_impl_a4a2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3653(__i: __wrap_iter_const_CompileType_ptr) -> *const CompileType {
    __unwrap_iter_impl_8153::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_17df(__i: __wrap_iter_const_Entry_ptr) -> *const DebugSideTable_Entry {
    __unwrap_iter_impl___wrap_iter_const_Entry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1565(__i: __Cr___wrap_iter_const_Value_ptr_6149b) -> *const DebugSideTable_Entry_Value {
    __unwrap_iter_impl___wrap_iter_const_Value_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3078(__i: __wrap_iter_const_GenericKind_ptr) -> *const GenericKind {
    __unwrap_iter_impl_4665::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a3a(__i: __wrap_iter_const_Nullability_ptr) -> *const Nullability {
    __unwrap_iter_impl_63ac::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_125d(__i: __wrap_iter_const_TrapHandlerStyle_ptr) -> *const TrapHandlerStyle {
    __unwrap_iter_impl_ac73::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c518(__i: __wrap_iter_const_ValueType_ptr) -> *const ValueType {
    __unwrap_iter_impl_2609::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4040(__i: __wrap_iter_const_WasmOpcode_ptr) -> *const WasmOpcode {
    __unwrap_iter_impl_f59d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6da0(__i: __wrap_iter_const_FieldType_ptr) -> *const FieldType {
    __unwrap_iter_impl_086b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_42f5(__i: __wrap_iter_const_ValType_ptr) -> *const ValType {
    __unwrap_iter_impl___wrap_iter_const_ValType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9c93(__i: __wrap_iter_const_HeapBase_ptr_ptr) -> *const *mut HeapBase {
    __unwrap_iter_impl_b6cf::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b4c9(__i: __wrap_iter_Edge_ptr) -> *mut RegexpDFA_Edge {
    __unwrap_iter_impl___wrap_iter_Edge_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a5f2(__i: __wrap_iter_StateTransition_ptr) -> *mut RegexpDFA_State_StateTransition {
    __unwrap_iter_impl_b4e0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b5c2(
    __i: __wrap_iter_raw_view_ptr,
) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view {
    __unwrap_iter_impl___wrap_iter_raw_view_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bba2(__i: __wrap_iter_pair_string_Regexp_ptr_ptr) -> *mut pair_string_Regexp_ptr {
    __unwrap_iter_impl_5262::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9630(__i: __wrap_iter_pair_usize_i32_ptr) -> *mut pair_usize_i32 {
    __unwrap_iter_impl___wrap_iter_pair_usize_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_25c8(__i: __Cr___wrap_iter_u16_ptr_d44c5) -> *mut u16 {
    __unwrap_iter_impl___wrap_iter_u16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f9f7(__i: __wrap_iter_NonTrivial_i32_ptr) -> *mut NonTrivial_i32 {
    __unwrap_iter_impl___wrap_iter_NonTrivial_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_691d(__i: __wrap_iter_SnapshotScopeId_ptr) -> *mut SnapshotScopeId {
    __unwrap_iter_impl_01fb::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5866(__i: __wrap_iter_Handle_FixedArray_ptr) -> *mut Handle_FixedArray {
    __unwrap_iter_impl_1ba9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3dfa(__i: __wrap_iter_Tagged_Object_ptr) -> *mut Tagged_Object {
    __unwrap_iter_impl___wrap_iter_Tagged_Object_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f122(__i: __wrap_iter_GenericKind_ptr) -> *mut GenericKind {
    __unwrap_iter_impl___wrap_iter_GenericKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_70a2(__i: __wrap_iter_WasmOpcode_ptr) -> *mut WasmOpcode {
    __unwrap_iter_impl___wrap_iter_WasmOpcode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a636___wrap_iter_WasmValue_ptr(__i: __wrap_iter_WasmValue_ptr) -> *mut WasmValue {
    __unwrap_iter_impl___wrap_iter_WasmValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0b8b(__i: __wrap_iter_void_ptr_ptr) -> *mut *mut rt::c_void {
    __unwrap_iter_impl___wrap_iter_void_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_f64_8_ptr_8d67(__i: *mut array_f64_8) -> *mut array_f64_8 {
    __unwrap_iter_impl_array_f64_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_f32_16_ptr_5009(__i: *mut array_f32_16) -> *mut array_f32_16 {
    __unwrap_iter_impl_array_f32_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_f32_8_ptr_11ce(__i: *mut array_f32_8) -> *mut array_f32_8 {
    __unwrap_iter_impl_array_f32_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_i32_4_ptr_2c51(__i: *mut array_i32_4) -> *mut array_i32_4 {
    __unwrap_iter_impl_array_i32_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_i16_16_ptr_3a1b(__i: *mut array_i16_16) -> *mut array_i16_16 {
    __unwrap_iter_impl_array_i16_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_i8_32_ptr_694e(__i: *mut array_i8_32) -> *mut array_i8_32 {
    __unwrap_iter_impl_array_i8_32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_u8_16_ptr_27f5(__i: *mut array_u8_16) -> *mut array_u8_16 {
    __unwrap_iter_impl_array_u8_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_u8_32_ptr_89e3(__i: *mut array_u8_32) -> *mut array_u8_32 {
    __unwrap_iter_impl_array_u8_32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_de05(__i: *mut array_usize_12) -> *mut array_usize_12 {
    __unwrap_iter_impl_array_usize_12_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8c88(__i: *mut array_usize_4) -> *mut array_usize_4 {
    __unwrap_iter_impl_array_usize_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_549f(__i: *mut array_usize_8) -> *mut array_usize_8 {
    __unwrap_iter_impl_array_usize_8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_array_u16_16_ptr_9104(__i: *mut array_u16_16) -> *mut array_u16_16 {
    __unwrap_iter_impl_array_u16_16_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f648(__i: back_insert_iterator_vector_i32) -> back_insert_iterator_vector_i32 {
    __unwrap_iter_impl_46de::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8eeb(__i: back_insert_iterator_vector_u8) -> back_insert_iterator_vector_u8 {
    __unwrap_iter_impl_back_insert_iterator_vector_u8_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9602(__i: back_insert_iterator_vector_u16) -> back_insert_iterator_vector_u16 {
    __unwrap_iter_impl_ac69::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2df8(__i: *mut list_CopyableAny) -> *mut list_CopyableAny {
    __unwrap_iter_impl_list_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7174(__i: *mut list_ElementOfImplCorpusType) -> *mut list_ElementOfImplCorpusType {
    __unwrap_iter_impl_d88f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_list_i32_ptr_ddc6(__i: *mut list_i32) -> *mut list_i32 {
    __unwrap_iter_impl_list_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cb0e(__i: *mut list_tuple_i8) -> *mut list_tuple_i8 {
    __unwrap_iter_impl_list_tuple_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a4cb(__i: *mut list_db77) -> *mut list_db77 { __unwrap_iter_impl_1f31::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_c336(
    __i: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_4a58::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2cad(__i: *mut list_6dd3) -> *mut list_6dd3 { __unwrap_iter_impl_80ac::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f4ee(__i: *mut list_tuple_string_CopyableAny) -> *mut list_tuple_string_CopyableAny {
    __unwrap_iter_impl_92ee::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2e4a(__i: *mut list_ff33) -> *mut list_ff33 { __unwrap_iter_impl_d1e8::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_801a(__i: *mut list_98dd) -> *mut list_98dd { __unwrap_iter_impl_cb0c::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_d49c(__i: *mut list_c7b7) -> *mut list_c7b7 { __unwrap_iter_impl_97a1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_544f(__i: *mut list_c801) -> *mut list_c801 { __unwrap_iter_impl_d50c::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_cf92(
    __i: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_0b09::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ad65(__i: *mut list_24c3) -> *mut list_24c3 { __unwrap_iter_impl_d748::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_c81c(__i: *mut pair_const_i8_ptr_const_i8_ptr) -> *mut pair_const_i8_ptr_const_i8_ptr {
    __unwrap_iter_impl_6f47::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_aa1d(__i: *mut pair_const_UseCounterFeature_i32) -> *mut pair_const_UseCounterFeature_i32 {
    __unwrap_iter_impl_c81e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5289(__i: *mut pair_f64_usize) -> *mut pair_f64_usize {
    __unwrap_iter_impl_pair_f64_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_c670(__i: *mut pair_string_usize) -> *mut pair_string_usize {
    __unwrap_iter_impl_pair_string_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a81(__i: *mut pair_string_ByteSize) -> *mut pair_string_ByteSize {
    __unwrap_iter_impl_pair_string_ByteSize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4fe8(__i: *mut pair_vector_i32_vector_i32) -> *mut pair_vector_i32_vector_i32 {
    __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d5bb(__i: *mut pair_3bd7) -> *mut pair_3bd7 { __unwrap_iter_impl_32c0::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_be53(__i: *mut pair_usize_i32) -> *mut pair_usize_i32 {
    __unwrap_iter_impl_pair_usize_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d66c(
    __i: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
) -> reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    __unwrap_iter_impl_1482::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9662(__i: reverse_iterator_pair_usize_i32_ptr) -> reverse_iterator_pair_usize_i32_ptr {
    __unwrap_iter_impl_029f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_bool_ptr_1871(__i: *mut tuple_bool) -> *mut tuple_bool {
    __unwrap_iter_impl_tuple_bool_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_i8_ptr_8ac4(__i: *mut tuple_i8) -> *mut tuple_i8 {
    __unwrap_iter_impl_tuple_i8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0843(__i: *mut tuple_const_i8_ptr_i32) -> *mut tuple_const_i8_ptr_i32 {
    __unwrap_iter_impl_tuple_const_i8_ptr_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_f64_ptr_942f(__i: *mut tuple_f64) -> *mut tuple_f64 {
    __unwrap_iter_impl_tuple_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0815(__i: *mut tuple_CopyableAny_7dda) -> *mut tuple_CopyableAny_7dda {
    __unwrap_iter_impl_edce::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_15ff(__i: *mut tuple_CopyableAny_aefe) -> *mut tuple_CopyableAny_aefe {
    __unwrap_iter_impl_65a2::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6c20(__i: *mut tuple_CopyableAny_CopyableAny) -> *mut tuple_CopyableAny_CopyableAny {
    __unwrap_iter_impl_c449::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_aabd(__i: *mut tuple_CopyableAny) -> *mut tuple_CopyableAny {
    __unwrap_iter_impl_tuple_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a028(__i: *mut tuple_b38f) -> *mut tuple_b38f { __unwrap_iter_impl_3554::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_a763(__i: *mut tuple_1705) -> *mut tuple_1705 { __unwrap_iter_impl_7418::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_8dea(__i: *mut tuple_c20e) -> *mut tuple_c20e { __unwrap_iter_impl_3b30::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_9245(__i: *mut tuple_5abf) -> *mut tuple_5abf { __unwrap_iter_impl_6a4f::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_72f0(__i: *mut tuple_8723) -> *mut tuple_8723 { __unwrap_iter_impl_d62e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_0a44(__i: *mut tuple_59c5) -> *mut tuple_59c5 { __unwrap_iter_impl_5a9a::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_6b79(__i: *mut tuple_cefd) -> *mut tuple_cefd { __unwrap_iter_impl_c79f::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f43a(__i: *mut tuple_225c) -> *mut tuple_225c { __unwrap_iter_impl_3d86::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_7fb3(__i: *mut tuple_292b) -> *mut tuple_292b { __unwrap_iter_impl_cc1c::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_b176(__i: *mut tuple_ElementOfImplCorpusType_u8) -> *mut tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_cb32::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_84ef(__i: *mut tuple_ElementOfImplCorpusType) -> *mut tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_8f25::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_108d(
    __i: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    __unwrap_iter_impl_93ce::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_07fd(__i: *mut tuple_i32_i32_tuple_i32) -> *mut tuple_i32_i32_tuple_i32 {
    __unwrap_iter_impl_tuple_i32_i32_tuple_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ec1f(__i: *mut tuple_i32_i32_vector_u8_bool) -> *mut tuple_i32_i32_vector_u8_bool {
    __unwrap_iter_impl_c985::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f297(__i: *mut tuple_i32_i32_vector_u8) -> *mut tuple_i32_i32_vector_u8 {
    __unwrap_iter_impl_tuple_i32_i32_vector_u8_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_i32_ptr_4e5e(__i: *mut tuple_i32) -> *mut tuple_i32 {
    __unwrap_iter_impl_tuple_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1454(__i: *mut tuple_array_i32_4) -> *mut tuple_array_i32_4 {
    __unwrap_iter_impl_tuple_array_i32_4_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2c8b(__i: *mut tuple_list_CopyableAny) -> *mut tuple_list_CopyableAny {
    __unwrap_iter_impl_tuple_list_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3baf(__i: *mut tuple_list_i32_list_i32) -> *mut tuple_list_i32_list_i32 {
    __unwrap_iter_impl_tuple_list_i32_list_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0126(__i: *mut tuple_fff1) -> *mut tuple_fff1 { __unwrap_iter_impl_b538::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_0718(
    __i: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    __unwrap_iter_impl_f9e1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a07f(__i: *mut tuple_4b37) -> *mut tuple_4b37 { __unwrap_iter_impl_abfb::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_a963(__i: *mut tuple_7018) -> *mut tuple_7018 { __unwrap_iter_impl_bf8d::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_e15e(__i: *mut tuple_a178) -> *mut tuple_a178 { __unwrap_iter_impl_d26a::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_863b(__i: *mut tuple_5bd2) -> *mut tuple_5bd2 { __unwrap_iter_impl_fe57::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_84ad(__i: *mut tuple_44cc) -> *mut tuple_44cc { __unwrap_iter_impl_1435::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_e958(__i: *mut tuple_string_CopyableAny) -> *mut tuple_string_CopyableAny {
    __unwrap_iter_impl_tuple_string_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3e90(__i: *mut tuple_string_string) -> *mut tuple_string_string {
    __unwrap_iter_impl_tuple_string_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_string_ptr_913f(__i: *mut tuple_string) -> *mut tuple_string {
    __unwrap_iter_impl_tuple_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a871(__i: *mut tuple_8356) -> *mut tuple_8356 { __unwrap_iter_impl_6567::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_1c46(__i: *mut tuple_tuple_CopyableAny) -> *mut tuple_tuple_CopyableAny {
    __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_56c7(
    __i: *mut tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_2c2c::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1774(__i: *mut tuple_59d1) -> *mut tuple_59d1 { __unwrap_iter_impl_dc5f::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_823b(__i: *mut tuple_07ea) -> *mut tuple_07ea { __unwrap_iter_impl_e16a::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_ea0d(__i: *mut tuple_e895) -> *mut tuple_e895 { __unwrap_iter_impl_6d4e::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_87de(__i: *mut tuple_7caf) -> *mut tuple_7caf { __unwrap_iter_impl_6592::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4394(__i: *mut tuple_8365) -> *mut tuple_8365 { __unwrap_iter_impl_6638::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_6bfa(__i: *mut tuple_d73d) -> *mut tuple_d73d { __unwrap_iter_impl_69a8::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_2a70(__i: *mut tuple_f893) -> *mut tuple_f893 { __unwrap_iter_impl_bb6d::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_ccf8(__i: *mut tuple_variant_Flag_Flag) -> *mut tuple_variant_Flag_Flag {
    __unwrap_iter_impl_tuple_variant_Flag_Flag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bafe(__i: *mut tuple_vector_i32_i32) -> *mut tuple_vector_i32_i32 {
    __unwrap_iter_impl_tuple_vector_i32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_24d5(__i: *mut tuple_u8_ElementOfImplCorpusType) -> *mut tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_6b40::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_tuple_u32_ptr_1733(__i: *mut tuple_u32) -> *mut tuple_u32 {
    __unwrap_iter_impl_tuple_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e4f7(
    __i: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __unwrap_iter_impl_a036::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_52f7(__i: *mut variant_CopyableAny_dc04) -> *mut variant_CopyableAny_dc04 {
    __unwrap_iter_impl_2c4d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5164(__i: *mut variant_CopyableAny_f486) -> *mut variant_CopyableAny_f486 {
    __unwrap_iter_impl_9da9::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d647(__i: *mut variant_ede0) -> *mut variant_ede0 { __unwrap_iter_impl_1b89::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_38dd(
    __i: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    __unwrap_iter_impl_db64::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3258(__i: *mut variant_d3fa) -> *mut variant_d3fa { __unwrap_iter_impl_d2d2::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_f3f9(__i: *mut variant_e1d0) -> *mut variant_e1d0 { __unwrap_iter_impl_39ff::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_dd7e(
    __i: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    __unwrap_iter_impl_3a1f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ee3b(__i: *mut variant_09ab) -> *mut variant_09ab { __unwrap_iter_impl_6909::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_5c9e(__i: *mut variant_00fe) -> *mut variant_00fe { __unwrap_iter_impl_18c9::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_14ff(__i: *mut variant_37e9) -> *mut variant_37e9 { __unwrap_iter_impl_8075::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_6ee0(__i: *mut variant_1f78) -> *mut variant_1f78 { __unwrap_iter_impl_99f9::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_4dc1(__i: *mut variant_Flag_Flag) -> *mut variant_Flag_Flag {
    __unwrap_iter_impl_variant_Flag_Flag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_vector_Edge_ptr_6932(__i: *mut vector_Edge) -> *mut vector_Edge {
    __unwrap_iter_impl_vector_Edge_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_vector_i32_ptr_f0ee(__i: *mut vector_i32) -> *mut vector_i32 {
    __unwrap_iter_impl_vector_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9dff(__i: *mut vector_string) -> *mut vector_string {
    __unwrap_iter_impl_vector_string_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_78c0(__i: *mut Matcher_Node_ptr) -> *mut Matcher_Node_ptr {
    __unwrap_iter_impl_Matcher_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f9b0(__i: *mut DefaultExportKind) -> *mut DefaultExportKind {
    __unwrap_iter_impl_DefaultExportKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_90e9(__i: *mut DriverActionKind) -> *mut DriverActionKind {
    __unwrap_iter_impl_DriverActionKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_36a3(__i: *mut DriverActionSpec) -> *mut DriverActionSpec {
    __unwrap_iter_impl_DriverActionSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_EdgeKind_ptr_426c(__i: *mut EdgeKind) -> *mut EdgeKind {
    __unwrap_iter_impl_EdgeKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_EdgeSpec_ptr_e5da(__i: *mut EdgeSpec) -> *mut EdgeSpec {
    __unwrap_iter_impl_EdgeSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_OpKind_ptr_afb2(__i: *mut OpKind) -> *mut OpKind {
    __unwrap_iter_impl_OpKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_caca(__i: *mut SourceModuleSpec) -> *mut SourceModuleSpec {
    __unwrap_iter_impl_SourceModuleSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_StmtSpec_ptr_3c72(__i: *mut StmtSpec) -> *mut StmtSpec {
    __unwrap_iter_impl_StmtSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_588a(__i: *mut SyntheticModuleKind) -> *mut SyntheticModuleKind {
    __unwrap_iter_impl_SyntheticModuleKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6ac6(__i: *mut ThenSettleKind) -> *mut ThenSettleKind {
    __unwrap_iter_impl_ThenSettleKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WrapperKind_ptr_b051(__i: *mut WrapperKind) -> *mut WrapperKind {
    __unwrap_iter_impl_WrapperKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_28a8(__i: *mut Local_String_) -> *mut Local_String_ {
    __unwrap_iter_impl_Local_String__ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Chunk_ptr_bddd(
    __i: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __unwrap_iter_impl_Chunk_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f071(__i: *mut NonTrivial_i32) -> *mut NonTrivial_i32 {
    __unwrap_iter_impl_NonTrivial_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_SharedFlag_ptr_c27e(__i: *mut SharedFlag) -> *mut SharedFlag {
    __unwrap_iter_impl_SharedFlag_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ScopeType_ptr_ba88(__i: *mut ScopeIterator_ScopeType) -> *mut ScopeIterator_ScopeType {
    __unwrap_iter_impl_ScopeType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3bf5(
    __i: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    __unwrap_iter_impl_ObjectRequest_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_0344(__i: *mut SnapshotScopeId) -> *mut SnapshotScopeId {
    __unwrap_iter_impl_SnapshotScopeId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_FlagAndName_ptr_d42a(__i: *mut FlagAndName) -> *mut FlagAndName {
    __unwrap_iter_impl_FlagAndName_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_36f0(__i: *mut Handle_FixedArray) -> *mut Handle_FixedArray {
    __unwrap_iter_impl_Handle_FixedArray_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_492b(__i: *mut Handle_JSArray) -> *mut Handle_JSArray {
    __unwrap_iter_impl_Handle_JSArray_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3c48(__i: *const *mut HeapEntry) -> *const *mut HeapEntry {
    __unwrap_iter_impl_const_HeapEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5e68(__i: *mut MicrotaskQueueTestConfig) -> *mut MicrotaskQueueTestConfig {
    __unwrap_iter_impl_MicrotaskQueueTestConfig_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bb98(__i: *mut NumberFormatSpan) -> *mut NumberFormatSpan {
    __unwrap_iter_impl_NumberFormatSpan_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_FunctionId_ptr_362c(__i: *mut Runtime_FunctionId) -> *mut Runtime_FunctionId {
    __unwrap_iter_impl_FunctionId_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Iterator__293d(__i: SparseBitVector_Iterator_) -> SparseBitVector_Iterator_ {
    __unwrap_iter_impl_Iterator__0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4d5e(__i: *mut Tagged_Object) -> *mut Tagged_Object {
    __unwrap_iter_impl_Tagged_Object_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7b84(__i: *mut ParameterType) -> *mut ParameterType {
    __unwrap_iter_impl_ParameterType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_be63(__i: *mut AllocatedOperand) -> *mut AllocatedOperand {
    __unwrap_iter_impl_AllocatedOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_32b4(__i: *mut ConstantOperand) -> *mut ConstantOperand {
    __unwrap_iter_impl_ConstantOperand_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4d10(__i: *mut ElementAccess) -> *mut ElementAccess {
    __unwrap_iter_impl_ElementAccess_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7310(__i: *mut *mut *mut FrameStateDescriptor) -> *mut *mut *mut FrameStateDescriptor {
    __unwrap_iter_impl_573b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7d58(__i: *mut *mut *mut Instruction) -> *mut *mut *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6ae7(__i: *mut WriteBarrierKind) -> *mut WriteBarrierKind {
    __unwrap_iter_impl_WriteBarrierKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_cae6(__i: *mut SharedOperator) -> *mut SharedOperator {
    __Cr___unwrap_iter_impl_SharedOperator_ptr_1_3d49f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_49f4(
    __i: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __Cr___unwrap_iter_impl_SharedOperator_ptr_1_d3650::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PureOperator_ptr_0603(__i: *mut PureOperator) -> *mut PureOperator {
    __unwrap_iter_impl_PureOperator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f30e(__i: *mut BinaryOperation) -> *mut BinaryOperation {
    __unwrap_iter_impl_BinaryOperation_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4172(__i: *mut LoadWithToInt64Extension) -> *mut LoadWithToInt64Extension {
    __unwrap_iter_impl_LoadWithToInt64Extension_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_MachInst2_ptr_24b6(__i: *mut MachInst2) -> *mut MachInst2 {
    __unwrap_iter_impl_MachInst2_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_MemoryAccess_ptr_0531(__i: *mut MemoryAccess) -> *mut MemoryAccess {
    __unwrap_iter_impl_MemoryAccess_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_AddOrSub128_ptr_f2dd(__i: *mut AddOrSub128) -> *mut AddOrSub128 {
    __unwrap_iter_impl_AddOrSub128_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ArchShuffle_ptr_9fcd(__i: *mut ArchShuffle) -> *mut ArchShuffle {
    __unwrap_iter_impl_ArchShuffle_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_BoundedLoop_ptr_1c70(__i: *mut BoundedLoop) -> *mut BoundedLoop {
    __unwrap_iter_impl_BoundedLoop_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4f5b(__i: *mut BoundedPartialLoop) -> *mut BoundedPartialLoop {
    __unwrap_iter_impl_BoundedPartialLoop_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Float32Type_ptr_5678(__i: *mut Float32Type) -> *mut Float32Type {
    __unwrap_iter_impl_Float32Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Float64Type_ptr_0330(__i: *mut Float64Type) -> *mut Float64Type {
    __unwrap_iter_impl_Float64Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e9b2(__i: *mut OverflowBinopOp) -> *mut OverflowBinopOp {
    __unwrap_iter_impl_OverflowBinopOp_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3e3f(__i: *mut ShuffleWithZeroInput) -> *mut ShuffleWithZeroInput {
    __unwrap_iter_impl_ShuffleWithZeroInput_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7339(
    __i: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5398(
    __i: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_771c(
    __i: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a662(
    __i: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __unwrap_iter_impl_158b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4aa3(__i: *mut *mut SnapshotTableEntry_i32_Data) -> *mut *mut SnapshotTableEntry_i32_Data {
    __unwrap_iter_impl_0d97::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_47e6(
    __i: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __unwrap_iter_impl_c64e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_36b0(__i: *mut SwizzleConstants) -> *mut SwizzleConstants {
    __unwrap_iter_impl_SwizzleConstants_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Word32Type_ptr_b654(__i: *mut Word32Type) -> *mut Word32Type {
    __unwrap_iter_impl_Word32Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Word64Type_ptr_df55(__i: *mut Word64Type) -> *mut Word64Type {
    __unwrap_iter_impl_Word64Type_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestCaseData_ptr_3b40(__i: *mut TestCaseData) -> *mut TestCaseData {
    __unwrap_iter_impl_TestCaseData_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Flag_ptr_3d36(__i: *mut Flag) -> *mut Flag { __unwrap_iter_impl_Flag_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_b02b(__i: *mut *mut Node) -> *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bf8f(__i: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Symbol_ptr_ptr_8a96(__i: *mut *mut Symbol) -> *mut *mut Symbol {
    __unwrap_iter_impl_Symbol_ptr_ptr_1::__Cr___unwrap_Symbol_ptr_ptr_be1a5(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2d45(__i: *const *mut Symbol) -> *const *mut Symbol {
    __unwrap_iter_impl_const_Symbol_ptr_ptr_1::__Cr___unwrap_Symbol_ptr_ptr_df816(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_BreakPoint_ptr_ae0a(__i: *mut BreakHandler_BreakPoint) -> *mut BreakHandler_BreakPoint {
    __unwrap_iter_impl_BreakPoint_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5225(
    __i: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    __unwrap_iter_impl_BreakpointValues_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_306b(__i: *mut DebugSideTableEntry) -> *mut DebugSideTableEntry {
    __unwrap_iter_impl_DebugSideTableEntry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_AddressType_ptr_a6d4(__i: *mut AddressType) -> *mut AddressType {
    __unwrap_iter_impl_AddressType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_CompileType_ptr_1694(__i: *mut CompileType) -> *mut CompileType {
    __unwrap_iter_impl_CompileType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_FuzzBinopOp_ptr_a788(__i: *mut FuzzBinopOp) -> *mut FuzzBinopOp {
    __unwrap_iter_impl_FuzzBinopOp_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_296b(__i: *mut FuzzExtMulPairwiseTree) -> *mut FuzzExtMulPairwiseTree {
    __unwrap_iter_impl_FuzzExtMulPairwiseTree_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_GenericKind_ptr_79cc(__i: *mut GenericKind) -> *mut GenericKind {
    __unwrap_iter_impl_GenericKind_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Nullability_ptr_a5ff(__i: *mut Nullability) -> *mut Nullability {
    __unwrap_iter_impl_Nullability_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7f6f(__i: *mut TrapHandlerStyle) -> *mut TrapHandlerStyle {
    __unwrap_iter_impl_TrapHandlerStyle_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eb1e(__i: *mut WasmCodeRange) -> *mut WasmCodeRange {
    __unwrap_iter_impl_WasmCodeRange_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WasmOpcode_ptr_c6f9(__i: *mut WasmOpcode) -> *mut WasmOpcode {
    __unwrap_iter_impl_WasmOpcode_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WasmValue_ptr_04f5(__i: *mut WasmValue) -> *mut WasmValue {
    __unwrap_iter_impl_WasmValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_FieldType_ptr_731e(__i: *mut FieldType) -> *mut FieldType {
    __unwrap_iter_impl_FieldType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Module_ptr_ebd7(__i: *mut Module) -> *mut Module {
    __unwrap_iter_impl_Module_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d0eb(__i: *mut RecursionGroup) -> *mut RecursionGroup {
    __unwrap_iter_impl_RecursionGroup_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_SubType_ptr_b029(__i: *mut SubType) -> *mut SubType {
    __unwrap_iter_impl_SubType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ValType_ptr_b4a4(__i: *mut ValType) -> *mut ValType {
    __unwrap_iter_impl_ValType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_void_ptr_ptr_ae20(__i: *mut *mut rt::c_void) -> *mut *mut rt::c_void {
    __unwrap_iter_impl_void_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7cfa(__i: *const *mut rt::c_void) -> *const *mut rt::c_void {
    __unwrap_iter_impl_const_void_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_392b(
    __orig_iter: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __iter: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __unwrap_iter_impl_GenerationLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Value_ptr_2eb3(__orig_iter: *mut Value, __iter: *mut Value) -> *mut Value {
    __unwrap_iter_impl_Value_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_39d7(
    __orig_iter: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __iter: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __unwrap_iter_impl_LastEdgeAndCounter_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_OldLimit_ptr_dee3(
    __orig_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __unwrap_iter_impl_OldLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestCase_ptr_6a94(
    __orig_iter: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __iter: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_58755::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestCase_ptr_0607(
    __orig_iter: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __iter: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_3d5a3::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestCase_ptr_80ff(
    __orig_iter: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __iter: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_902c8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestCase_ptr_6ab0(
    __orig_iter: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __iter: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    __Cr___unwrap_iter_impl_TestCase_ptr_1_85402::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_YoungLimit_ptr_fc89(
    __orig_iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __iter: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __unwrap_iter_impl_YoungLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9f33(
    __orig_iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __iter: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __unwrap_iter_impl_const_GenerationLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dd75(
    __orig_iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __iter: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __unwrap_iter_impl_const_LastEdgeAndCounter_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cebe(
    __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __unwrap_iter_impl_const_OldLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_75b0(
    __orig_iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __iter: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __unwrap_iter_impl_const_YoungLimit_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_bool_ptr_84e1(__orig_iter: *const bool, __iter: *const bool) -> *const bool {
    __unwrap_iter_impl_const_bool_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9f32(
    __orig_iter: *const CustomSpaceIndex,
    __iter: *const CustomSpaceIndex,
) -> *const CustomSpaceIndex {
    __unwrap_iter_impl_const_CustomSpaceIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_94d3(
    __orig_iter: *const ElementOfImplCorpusType,
    __iter: *const ElementOfImplCorpusType,
) -> *const ElementOfImplCorpusType {
    __unwrap_iter_impl_1f8a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Edge_ptr_60b2(
    __orig_iter: *const RegexpDFA_Edge,
    __iter: *const RegexpDFA_Edge,
) -> *const RegexpDFA_Edge {
    __unwrap_iter_impl_const_Edge_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bc6d(__orig_iter: *const ASTNode, __iter: *const ASTNode) -> *const ASTNode {
    __unwrap_iter_impl_const_ASTNode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i16_ptr_1c38(__orig_iter: *const i16, __iter: *const i16) -> *const i16 {
    __unwrap_iter_impl_const_i16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i8_ptr_cbaf(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_84a7(__orig_iter: *const array_f64_8, __iter: *const array_f64_8) -> *const array_f64_8 {
    __unwrap_iter_impl_const_array_f64_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9d36(__orig_iter: *const array_f32_16, __iter: *const array_f32_16) -> *const array_f32_16 {
    __unwrap_iter_impl_const_array_f32_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8a0e(__orig_iter: *const array_f32_8, __iter: *const array_f32_8) -> *const array_f32_8 {
    __unwrap_iter_impl_const_array_f32_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8b84(__orig_iter: *const array_i32_4, __iter: *const array_i32_4) -> *const array_i32_4 {
    __unwrap_iter_impl_const_array_i32_4_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e84b(__orig_iter: *const array_i16_16, __iter: *const array_i16_16) -> *const array_i16_16 {
    __unwrap_iter_impl_const_array_i16_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7642(__orig_iter: *const array_i8_32, __iter: *const array_i8_32) -> *const array_i8_32 {
    __unwrap_iter_impl_const_array_i8_32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4814(__orig_iter: *const array_u8_16, __iter: *const array_u8_16) -> *const array_u8_16 {
    __unwrap_iter_impl_const_array_u8_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_eb22(__orig_iter: *const array_u8_32, __iter: *const array_u8_32) -> *const array_u8_32 {
    __unwrap_iter_impl_const_array_u8_32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_05e7(
    __orig_iter: *const array_usize_12,
    __iter: *const array_usize_12,
) -> *const array_usize_12 {
    __unwrap_iter_impl_const_array_usize_12_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_91f4(
    __orig_iter: *const array_usize_4,
    __iter: *const array_usize_4,
) -> *const array_usize_4 {
    __unwrap_iter_impl_const_array_usize_4_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c03d(
    __orig_iter: *const array_usize_8,
    __iter: *const array_usize_8,
) -> *const array_usize_8 {
    __unwrap_iter_impl_const_array_usize_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e36f(__orig_iter: *const array_u16_16, __iter: *const array_u16_16) -> *const array_u16_16 {
    __unwrap_iter_impl_const_array_u16_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4b06(
    __orig_iter: *const variant_i8_ElementOfImplCorpusType,
    __iter: *const variant_i8_ElementOfImplCorpusType,
) -> *const variant_i8_ElementOfImplCorpusType {
    __unwrap_iter_impl_bd14::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6bfe(
    __orig_iter: *const variant_ElementOfImplCorpusType_i32,
    __iter: *const variant_ElementOfImplCorpusType_i32,
) -> *const variant_ElementOfImplCorpusType_i32 {
    __unwrap_iter_impl_edd2::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b059(
    __orig_iter: *const variant_ElementOfImplCorpusType_u32,
    __iter: *const variant_ElementOfImplCorpusType_u32,
) -> *const variant_ElementOfImplCorpusType_u32 {
    __unwrap_iter_impl_3e58::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ff10(
    __orig_iter: *const variant_Flag_Flag,
    __iter: *const variant_Flag_Flag,
) -> *const variant_Flag_Flag {
    __unwrap_iter_impl_const_variant_Flag_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ff36(
    __orig_iter: *const DefaultExportKind,
    __iter: *const DefaultExportKind,
) -> *const DefaultExportKind {
    __unwrap_iter_impl_const_DefaultExportKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_74d3(
    __orig_iter: *const DriverActionKind,
    __iter: *const DriverActionKind,
) -> *const DriverActionKind {
    __unwrap_iter_impl_const_DriverActionKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a914(__orig_iter: *const EdgeKind, __iter: *const EdgeKind) -> *const EdgeKind {
    __unwrap_iter_impl_const_EdgeKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_OpKind_ptr_2e9c(__orig_iter: *const OpKind, __iter: *const OpKind) -> *const OpKind {
    __unwrap_iter_impl_const_OpKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_91ca(
    __orig_iter: *const SyntheticModuleKind,
    __iter: *const SyntheticModuleKind,
) -> *const SyntheticModuleKind {
    __unwrap_iter_impl_const_SyntheticModuleKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4e5c(
    __orig_iter: *const ThenSettleKind,
    __iter: *const ThenSettleKind,
) -> *const ThenSettleKind {
    __unwrap_iter_impl_const_ThenSettleKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_13ef(__orig_iter: *const WrapperKind, __iter: *const WrapperKind) -> *const WrapperKind {
    __unwrap_iter_impl_const_WrapperKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_73c5(
    __orig_iter: *const Local_String_,
    __iter: *const Local_String_,
) -> *const Local_String_ {
    __unwrap_iter_impl_const_Local_String__ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Chunk_ptr_9ffc(
    __orig_iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __iter: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *const ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __unwrap_iter_impl_const_Chunk_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6648(
    __orig_iter: *const NonTrivial_i32,
    __iter: *const NonTrivial_i32,
) -> *const NonTrivial_i32 {
    __unwrap_iter_impl_const_NonTrivial_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bbb3(__orig_iter: *const SharedFlag, __iter: *const SharedFlag) -> *const SharedFlag {
    __unwrap_iter_impl_const_SharedFlag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_594a(
    __orig_iter: *const ScopeIterator_ScopeType,
    __iter: *const ScopeIterator_ScopeType,
) -> *const ScopeIterator_ScopeType {
    __unwrap_iter_impl_const_ScopeType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_32d6(
    __orig_iter: *const InnerPointerResolutionTest_ObjectRequest,
    __iter: *const InnerPointerResolutionTest_ObjectRequest,
) -> *const InnerPointerResolutionTest_ObjectRequest {
    __unwrap_iter_impl_const_ObjectRequest_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_787c(
    __orig_iter: *const SnapshotScopeId,
    __iter: *const SnapshotScopeId,
) -> *const SnapshotScopeId {
    __unwrap_iter_impl_const_SnapshotScopeId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8a99(__orig_iter: *const FlagAndName, __iter: *const FlagAndName) -> *const FlagAndName {
    __unwrap_iter_impl_const_FlagAndName_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c1ae(
    __orig_iter: *const Handle_JSArray,
    __iter: *const Handle_JSArray,
) -> *const Handle_JSArray {
    __unwrap_iter_impl_const_Handle_JSArray_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3166(
    __orig_iter: *const MicrotaskQueueTestConfig,
    __iter: *const MicrotaskQueueTestConfig,
) -> *const MicrotaskQueueTestConfig {
    __unwrap_iter_impl_88ee::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ebba(
    __orig_iter: *const NumberFormatSpan,
    __iter: *const NumberFormatSpan,
) -> *const NumberFormatSpan {
    __unwrap_iter_impl_const_NumberFormatSpan_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5f74(
    __orig_iter: *const Runtime_FunctionId,
    __iter: *const Runtime_FunctionId,
) -> *const Runtime_FunctionId {
    __unwrap_iter_impl_const_FunctionId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a238(
    __orig_iter: *const Tagged_Object,
    __iter: *const Tagged_Object,
) -> *const Tagged_Object {
    __unwrap_iter_impl_const_Tagged_Object_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_268e(
    __orig_iter: *const ParameterType,
    __iter: *const ParameterType,
) -> *const ParameterType {
    __unwrap_iter_impl_const_ParameterType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_82b0(
    __orig_iter: *const AllocatedOperand,
    __iter: *const AllocatedOperand,
) -> *const AllocatedOperand {
    __unwrap_iter_impl_const_AllocatedOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b664(
    __orig_iter: *const ConstantOperand,
    __iter: *const ConstantOperand,
) -> *const ConstantOperand {
    __unwrap_iter_impl_const_ConstantOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_04a9(
    __orig_iter: *const ElementAccess,
    __iter: *const ElementAccess,
) -> *const ElementAccess {
    __unwrap_iter_impl_const_ElementAccess_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_05f3(
    __orig_iter: *const InstructionOperand,
    __iter: *const InstructionOperand,
) -> *const InstructionOperand {
    __unwrap_iter_impl_const_InstructionOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f9d4(
    __orig_iter: *const WriteBarrierKind,
    __iter: *const WriteBarrierKind,
) -> *const WriteBarrierKind {
    __unwrap_iter_impl_const_WriteBarrierKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7eb1(
    __orig_iter: *const SharedOperator,
    __iter: *const SharedOperator,
) -> *const SharedOperator {
    __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_9b768::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bfe1(
    __orig_iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __iter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __Cr___unwrap_iter_impl_const_SharedOperator_ptr_1_20bf9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b9d6(__orig_iter: *const PureOperator, __iter: *const PureOperator) -> *const PureOperator {
    __unwrap_iter_impl_const_PureOperator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ee2d(
    __orig_iter: *const BinaryOperation,
    __iter: *const BinaryOperation,
) -> *const BinaryOperation {
    __unwrap_iter_impl_const_BinaryOperation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_863c(
    __orig_iter: *const LoadWithToInt64Extension,
    __iter: *const LoadWithToInt64Extension,
) -> *const LoadWithToInt64Extension {
    __unwrap_iter_impl_b329::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ea0e(__orig_iter: *const MachInst2, __iter: *const MachInst2) -> *const MachInst2 {
    __unwrap_iter_impl_const_MachInst2_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9246(__orig_iter: *const MemoryAccess, __iter: *const MemoryAccess) -> *const MemoryAccess {
    __unwrap_iter_impl_const_MemoryAccess_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2cb6(__orig_iter: *const AddOrSub128, __iter: *const AddOrSub128) -> *const AddOrSub128 {
    __unwrap_iter_impl_const_AddOrSub128_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_57ba(__orig_iter: *const ArchShuffle, __iter: *const ArchShuffle) -> *const ArchShuffle {
    __unwrap_iter_impl_const_ArchShuffle_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c62b(__orig_iter: *const BoundedLoop, __iter: *const BoundedLoop) -> *const BoundedLoop {
    __unwrap_iter_impl_const_BoundedLoop_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cdac(
    __orig_iter: *const BoundedPartialLoop,
    __iter: *const BoundedPartialLoop,
) -> *const BoundedPartialLoop {
    __unwrap_iter_impl_const_BoundedPartialLoop_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_393f(__orig_iter: *const Float32Type, __iter: *const Float32Type) -> *const Float32Type {
    __unwrap_iter_impl_const_Float32Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_76f1(__orig_iter: *const Float64Type, __iter: *const Float64Type) -> *const Float64Type {
    __unwrap_iter_impl_const_Float64Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8fec(
    __orig_iter: *const OverflowBinopOp,
    __iter: *const OverflowBinopOp,
) -> *const OverflowBinopOp {
    __unwrap_iter_impl_const_OverflowBinopOp_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ffcb(
    __orig_iter: *const ShuffleWithZeroInput,
    __iter: *const ShuffleWithZeroInput,
) -> *const ShuffleWithZeroInput {
    __unwrap_iter_impl_const_ShuffleWithZeroInput_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d43c(
    __orig_iter: *const SwizzleConstants,
    __iter: *const SwizzleConstants,
) -> *const SwizzleConstants {
    __unwrap_iter_impl_const_SwizzleConstants_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c393(__orig_iter: *const Word32Type, __iter: *const Word32Type) -> *const Word32Type {
    __unwrap_iter_impl_const_Word32Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5662(__orig_iter: *const Word64Type, __iter: *const Word64Type) -> *const Word64Type {
    __unwrap_iter_impl_const_Word64Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Flag_ptr_1b20(__orig_iter: *const Flag, __iter: *const Flag) -> *const Flag {
    __unwrap_iter_impl_const_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1dab(__orig_iter: *const AddressType, __iter: *const AddressType) -> *const AddressType {
    __unwrap_iter_impl_const_AddressType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_87b6(__orig_iter: *const CompileType, __iter: *const CompileType) -> *const CompileType {
    __unwrap_iter_impl_const_CompileType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Value_ptr_4124(
    __orig_iter: *const DebugSideTable_Entry_Value,
    __iter: *const DebugSideTable_Entry_Value,
) -> *const DebugSideTable_Entry_Value {
    __Cr___unwrap_iter_impl_const_Value_ptr_1_a3d20::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_418c(
    __orig_iter: *const FuzzExtMulPairwiseTree,
    __iter: *const FuzzExtMulPairwiseTree,
) -> *const FuzzExtMulPairwiseTree {
    __unwrap_iter_impl_d8da::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e1d0(__orig_iter: *const GenericKind, __iter: *const GenericKind) -> *const GenericKind {
    __unwrap_iter_impl_const_GenericKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ddb3(__orig_iter: *const Nullability, __iter: *const Nullability) -> *const Nullability {
    __unwrap_iter_impl_const_Nullability_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9570(
    __orig_iter: *const TrapHandlerStyle,
    __iter: *const TrapHandlerStyle,
) -> *const TrapHandlerStyle {
    __unwrap_iter_impl_const_TrapHandlerStyle_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e49a(
    __orig_iter: *const WasmCodeRange,
    __iter: *const WasmCodeRange,
) -> *const WasmCodeRange {
    __unwrap_iter_impl_const_WasmCodeRange_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_122c(__orig_iter: *const WasmOpcode, __iter: *const WasmOpcode) -> *const WasmOpcode {
    __unwrap_iter_impl_const_WasmOpcode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3762(__orig_iter: *const WasmValue, __iter: *const WasmValue) -> *const WasmValue {
    __unwrap_iter_impl_const_WasmValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4780(__orig_iter: *const FieldType, __iter: *const FieldType) -> *const FieldType {
    __unwrap_iter_impl_const_FieldType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_65a7(__orig_iter: *const ValType, __iter: *const ValType) -> *const ValType {
    __unwrap_iter_impl_const_ValType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4cb5(
    __orig_iter: *mut CustomSpaceIndex,
    __iter: *mut CustomSpaceIndex,
) -> *mut CustomSpaceIndex {
    __unwrap_iter_impl_CustomSpaceIndex_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_CopyableAny_ptr_3754(
    __orig_iter: *mut CopyableAny,
    __iter: *mut CopyableAny,
) -> *mut CopyableAny {
    __unwrap_iter_impl_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_453a(
    __orig_iter: *mut DictionaryEntry_string,
    __iter: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    __unwrap_iter_impl_DictionaryEntry_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_658a(
    __orig_iter: *mut DictionaryEntry_vector_i32,
    __iter: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    __unwrap_iter_impl_DictionaryEntry_vector_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a727(
    __orig_iter: *mut DictionaryEntry_vector_u8,
    __iter: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    __unwrap_iter_impl_DictionaryEntry_vector_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_40ef(
    __orig_iter: *mut DictionaryEntry_vector_u16,
    __iter: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    __unwrap_iter_impl_DictionaryEntry_vector_u16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c33d(
    __orig_iter: *mut ElementOfImplCorpusType,
    __iter: *mut ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    __unwrap_iter_impl_ElementOfImplCorpusType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FuzzTest_ptr_ptr_e491(
    __orig_iter: *mut *mut FuzzTest,
    __iter: *mut *mut FuzzTest,
) -> *mut *mut FuzzTest {
    __unwrap_iter_impl_FuzzTest_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Input_ptr_ptr_1291(
    __orig_iter: *mut *mut FuzzTestFuzzerImpl_Input,
    __iter: *mut *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __unwrap_iter_impl_Input_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Edge_ptr_0e66(
    __orig_iter: *mut RegexpDFA_Edge,
    __iter: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __unwrap_iter_impl_Edge_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_State_ptr_61f9(
    __orig_iter: *mut RegexpDFA_State,
    __iter: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    __unwrap_iter_impl_State_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7e07(
    __orig_iter: *mut RegexpDFA_State_StateTransition,
    __iter: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    __unwrap_iter_impl_StateTransition_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ASTNode_ptr_f805(__orig_iter: *mut ASTNode, __iter: *mut ASTNode) -> *mut ASTNode {
    __unwrap_iter_impl_ASTNode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_IRObject_ptr_21c3(__orig_iter: *mut IRObject, __iter: *mut IRObject) -> *mut IRObject {
    __unwrap_iter_impl_IRObject_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_88b3(
    __orig_iter: *mut *mut *mut DFA_State,
    __iter: *mut *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    __unwrap_iter_impl_State_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Thread_ptr_ptr_ecbe(
    __orig_iter: *mut *mut NFA_Thread,
    __iter: *mut *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    __unwrap_iter_impl_Thread_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_IndexValue_ptr_c4d4(
    __orig_iter: *mut SparseArray_i32_IndexValue,
    __iter: *mut SparseArray_i32_IndexValue,
) -> *mut SparseArray_i32_IndexValue {
    __Cr___unwrap_iter_impl_IndexValue_ptr_1_0a795::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_IndexValue_ptr_9dcc(
    __orig_iter: *mut SparseArray_Thread_ptr_IndexValue,
    __iter: *mut SparseArray_Thread_ptr_IndexValue,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    __Cr___unwrap_iter_impl_IndexValue_ptr_1_cdaa7::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_61e3(
    __orig_iter: *mut *mut WalkState_bool,
    __iter: *mut *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    __unwrap_iter_impl_WalkState_bool_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_34ec(
    __orig_iter: *mut *mut WalkState_i32,
    __iter: *mut *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    __unwrap_iter_impl_WalkState_i32_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_caca(
    __orig_iter: *mut *mut WalkState_Frag,
    __iter: *mut *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    __unwrap_iter_impl_WalkState_Frag_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7c8d(
    __orig_iter: *mut *mut WalkState_Info_ptr,
    __iter: *mut *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    __unwrap_iter_impl_WalkState_Info_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f927(
    __orig_iter: *mut *mut WalkState_Regexp_ptr,
    __iter: *mut *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    __unwrap_iter_impl_WalkState_Regexp_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i16_ptr_i16_ptr_016d(__orig_iter: *mut i16, __iter: *mut i16) -> *mut i16 {
    __unwrap_iter_impl_i16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_i8_ptr_i8_ptr_c1d5(__orig_iter: *mut i8, __iter: *mut i8) -> *mut i8 {
    __unwrap_iter_impl_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c126(
    __orig_iter: __bit_iterator_vector_bool_0,
    __iter: __bit_iterator_vector_bool_0,
) -> __bit_iterator_vector_bool_0 {
    __unwrap_iter_impl___bit_iterator_vector_bool_0_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e503(
    __orig_iter: __bit_iterator_vector_bool_1,
    __iter: __bit_iterator_vector_bool_1,
) -> __bit_iterator_vector_bool_1 {
    __unwrap_iter_impl___bit_iterator_vector_bool_1_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_daa9(__orig_iter: __wrap_iter_i8_ptr, __iter: *mut i8) -> __wrap_iter_i8_ptr {
    __unwrap_iter_impl___wrap_iter_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e1bd(
    __orig_iter: __wrap_iter_b997,
    __iter: *const BasicMember_GCed_50b4,
) -> __wrap_iter_b997 {
    __unwrap_iter_impl_8a15::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e306(
    __orig_iter: __wrap_iter_const_CopyableAny_ptr,
    __iter: *const CopyableAny,
) -> __wrap_iter_const_CopyableAny_ptr {
    __unwrap_iter_impl_e5dc::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1d2b(
    __orig_iter: __wrap_iter_const_DictionaryEntry_string_ptr,
    __iter: *const DictionaryEntry_string,
) -> __wrap_iter_const_DictionaryEntry_string_ptr {
    __unwrap_iter_impl_cdd6::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_718e(
    __orig_iter: __wrap_iter_761e,
    __iter: *const DictionaryEntry_vector_i32,
) -> __wrap_iter_761e {
    __unwrap_iter_impl_7104::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5868(
    __orig_iter: __wrap_iter_37a1,
    __iter: *const DictionaryEntry_vector_u8,
) -> __wrap_iter_37a1 {
    __unwrap_iter_impl_18a7::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0026(
    __orig_iter: __wrap_iter_85cb,
    __iter: *const DictionaryEntry_vector_u16,
) -> __wrap_iter_85cb {
    __unwrap_iter_impl_ea68::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1128(
    __orig_iter: __wrap_iter_const_i32_ptr,
    __iter: *const i32,
) -> __wrap_iter_const_i32_ptr {
    __unwrap_iter_impl___wrap_iter_const_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6365(
    __orig_iter: __wrap_iter_const_i16_ptr,
    __iter: *const i16,
) -> __wrap_iter_const_i16_ptr {
    __unwrap_iter_impl___wrap_iter_const_i16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4402(
    __orig_iter: __wrap_iter_const_u32_ptr,
    __iter: *const u32,
) -> __wrap_iter_const_u32_ptr {
    __unwrap_iter_impl___wrap_iter_const_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cb89(
    __orig_iter: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __iter: *const u16,
) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    __unwrap_iter_impl___wrap_iter_const_u16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4e05(
    __orig_iter: __wrap_iter_const_DefaultExportKind_ptr,
    __iter: *const DefaultExportKind,
) -> __wrap_iter_const_DefaultExportKind_ptr {
    __unwrap_iter_impl_27f9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a803(
    __orig_iter: __wrap_iter_const_DriverActionKind_ptr,
    __iter: *const DriverActionKind,
) -> __wrap_iter_const_DriverActionKind_ptr {
    __unwrap_iter_impl_6dcc::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c052(
    __orig_iter: __wrap_iter_const_EdgeKind_ptr,
    __iter: *const EdgeKind,
) -> __wrap_iter_const_EdgeKind_ptr {
    __unwrap_iter_impl___wrap_iter_const_EdgeKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1c30(
    __orig_iter: __wrap_iter_const_OpKind_ptr,
    __iter: *const OpKind,
) -> __wrap_iter_const_OpKind_ptr {
    __unwrap_iter_impl___wrap_iter_const_OpKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d509(
    __orig_iter: __wrap_iter_const_SyntheticModuleKind_ptr,
    __iter: *const SyntheticModuleKind,
) -> __wrap_iter_const_SyntheticModuleKind_ptr {
    __unwrap_iter_impl_f9be::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3448(
    __orig_iter: __wrap_iter_const_ThenSettleKind_ptr,
    __iter: *const ThenSettleKind,
) -> __wrap_iter_const_ThenSettleKind_ptr {
    __unwrap_iter_impl_df55::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_55fc(
    __orig_iter: __wrap_iter_const_WrapperKind_ptr,
    __iter: *const WrapperKind,
) -> __wrap_iter_const_WrapperKind_ptr {
    __unwrap_iter_impl_135c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_17db(
    __orig_iter: __wrap_iter_const_GenericKind_ptr,
    __iter: *const GenericKind,
) -> __wrap_iter_const_GenericKind_ptr {
    __unwrap_iter_impl_4665::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b672(
    __orig_iter: __wrap_iter_const_Nullability_ptr,
    __iter: *const Nullability,
) -> __wrap_iter_const_Nullability_ptr {
    __unwrap_iter_impl_63ac::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9abb(
    __orig_iter: __wrap_iter_const_WasmOpcode_ptr,
    __iter: *const WasmOpcode,
) -> __wrap_iter_const_WasmOpcode_ptr {
    __unwrap_iter_impl_f59d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_baf0(
    __orig_iter: __wrap_iter_const_FieldType_ptr,
    __iter: *const FieldType,
) -> __wrap_iter_const_FieldType_ptr {
    __unwrap_iter_impl_086b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7033(
    __orig_iter: __wrap_iter_const_ValType_ptr,
    __iter: *const ValType,
) -> __wrap_iter_const_ValType_ptr {
    __unwrap_iter_impl___wrap_iter_const_ValType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1f74(
    __orig_iter: __wrap_iter_const_HeapBase_ptr_ptr,
    __iter: *const *mut HeapBase,
) -> __wrap_iter_const_HeapBase_ptr_ptr {
    __unwrap_iter_impl_b6cf::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8e77(
    __orig_iter: __wrap_iter_Edge_ptr,
    __iter: *mut RegexpDFA_Edge,
) -> __wrap_iter_Edge_ptr {
    __unwrap_iter_impl___wrap_iter_Edge_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9771(
    __orig_iter: __wrap_iter_pair_usize_i32_ptr,
    __iter: *mut pair_usize_i32,
) -> __wrap_iter_pair_usize_i32_ptr {
    __unwrap_iter_impl___wrap_iter_pair_usize_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bc8b(
    __orig_iter: __Cr___wrap_iter_u16_ptr_d44c5,
    __iter: *mut u16,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    __unwrap_iter_impl___wrap_iter_u16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c27d(
    __orig_iter: __wrap_iter_NonTrivial_i32_ptr,
    __iter: *mut NonTrivial_i32,
) -> __wrap_iter_NonTrivial_i32_ptr {
    __unwrap_iter_impl___wrap_iter_NonTrivial_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_127d(
    __orig_iter: __wrap_iter_Handle_FixedArray_ptr,
    __iter: *mut Handle_FixedArray,
) -> __wrap_iter_Handle_FixedArray_ptr {
    __unwrap_iter_impl_1ba9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8454(
    __orig_iter: __wrap_iter_void_ptr_ptr,
    __iter: *mut *mut rt::c_void,
) -> __wrap_iter_void_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_void_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_f64_8_ptr_2c3e(
    __orig_iter: *mut array_f64_8,
    __iter: *mut array_f64_8,
) -> *mut array_f64_8 {
    __unwrap_iter_impl_array_f64_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_f32_16_ptr_a19e(
    __orig_iter: *mut array_f32_16,
    __iter: *mut array_f32_16,
) -> *mut array_f32_16 {
    __unwrap_iter_impl_array_f32_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_f32_8_ptr_4117(
    __orig_iter: *mut array_f32_8,
    __iter: *mut array_f32_8,
) -> *mut array_f32_8 {
    __unwrap_iter_impl_array_f32_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_i32_4_ptr_0c6b(
    __orig_iter: *mut array_i32_4,
    __iter: *mut array_i32_4,
) -> *mut array_i32_4 {
    __unwrap_iter_impl_array_i32_4_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_i16_16_ptr_c31f(
    __orig_iter: *mut array_i16_16,
    __iter: *mut array_i16_16,
) -> *mut array_i16_16 {
    __unwrap_iter_impl_array_i16_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_i8_32_ptr_1d7a(
    __orig_iter: *mut array_i8_32,
    __iter: *mut array_i8_32,
) -> *mut array_i8_32 {
    __unwrap_iter_impl_array_i8_32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_u8_16_ptr_0b82(
    __orig_iter: *mut array_u8_16,
    __iter: *mut array_u8_16,
) -> *mut array_u8_16 {
    __unwrap_iter_impl_array_u8_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_u8_32_ptr_37b7(
    __orig_iter: *mut array_u8_32,
    __iter: *mut array_u8_32,
) -> *mut array_u8_32 {
    __unwrap_iter_impl_array_u8_32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4083(__orig_iter: *mut array_usize_12, __iter: *mut array_usize_12) -> *mut array_usize_12 {
    __unwrap_iter_impl_array_usize_12_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_06ae(__orig_iter: *mut array_usize_4, __iter: *mut array_usize_4) -> *mut array_usize_4 {
    __unwrap_iter_impl_array_usize_4_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5a7b(__orig_iter: *mut array_usize_8, __iter: *mut array_usize_8) -> *mut array_usize_8 {
    __unwrap_iter_impl_array_usize_8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_array_u16_16_ptr_70a1(
    __orig_iter: *mut array_u16_16,
    __iter: *mut array_u16_16,
) -> *mut array_u16_16 {
    __unwrap_iter_impl_array_u16_16_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c413(
    __orig_iter: back_insert_iterator_vector_i32,
    __iter: back_insert_iterator_vector_i32,
) -> back_insert_iterator_vector_i32 {
    __unwrap_iter_impl_46de::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f51e(
    __orig_iter: back_insert_iterator_vector_u8,
    __iter: back_insert_iterator_vector_u8,
) -> back_insert_iterator_vector_u8 {
    __unwrap_iter_impl_back_insert_iterator_vector_u8_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a276(
    __orig_iter: back_insert_iterator_vector_u16,
    __iter: back_insert_iterator_vector_u16,
) -> back_insert_iterator_vector_u16 {
    __unwrap_iter_impl_ac69::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e983(
    __orig_iter: *mut list_CopyableAny,
    __iter: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    __unwrap_iter_impl_list_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_888f(
    __orig_iter: *mut list_ElementOfImplCorpusType,
    __iter: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    __unwrap_iter_impl_d88f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_list_i32_ptr_c30b(__orig_iter: *mut list_i32, __iter: *mut list_i32) -> *mut list_i32 {
    __unwrap_iter_impl_list_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5180(__orig_iter: *mut list_tuple_i8, __iter: *mut list_tuple_i8) -> *mut list_tuple_i8 {
    __unwrap_iter_impl_list_tuple_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_587f(__orig_iter: *mut list_db77, __iter: *mut list_db77) -> *mut list_db77 {
    __unwrap_iter_impl_1f31::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7dd9(
    __orig_iter: *mut list_tuple_ElementOfImplCorpusType_u8,
    __iter: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_4a58::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_66c6(__orig_iter: *mut list_6dd3, __iter: *mut list_6dd3) -> *mut list_6dd3 {
    __unwrap_iter_impl_80ac::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e0bd(
    __orig_iter: *mut list_tuple_string_CopyableAny,
    __iter: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    __unwrap_iter_impl_92ee::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c05d(__orig_iter: *mut list_ff33, __iter: *mut list_ff33) -> *mut list_ff33 {
    __unwrap_iter_impl_d1e8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_85af(__orig_iter: *mut list_98dd, __iter: *mut list_98dd) -> *mut list_98dd {
    __unwrap_iter_impl_cb0c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e5bd(__orig_iter: *mut list_c7b7, __iter: *mut list_c7b7) -> *mut list_c7b7 {
    __unwrap_iter_impl_97a1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d684(__orig_iter: *mut list_c801, __iter: *mut list_c801) -> *mut list_c801 {
    __unwrap_iter_impl_d50c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_de68(
    __orig_iter: *mut list_tuple_u8_ElementOfImplCorpusType,
    __iter: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_0b09::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ca4c(__orig_iter: *mut list_24c3, __iter: *mut list_24c3) -> *mut list_24c3 {
    __unwrap_iter_impl_d748::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_455a(
    __orig_iter: *mut pair_const_i8_ptr_const_i8_ptr,
    __iter: *mut pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    __unwrap_iter_impl_6f47::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_31fc(
    __orig_iter: *mut pair_const_UseCounterFeature_i32,
    __iter: *mut pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    __unwrap_iter_impl_c81e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6e50(__orig_iter: *mut pair_f64_usize, __iter: *mut pair_f64_usize) -> *mut pair_f64_usize {
    __unwrap_iter_impl_pair_f64_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c389(
    __orig_iter: *mut pair_string_usize,
    __iter: *mut pair_string_usize,
) -> *mut pair_string_usize {
    __unwrap_iter_impl_pair_string_usize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b884(
    __orig_iter: *mut pair_string_ByteSize,
    __iter: *mut pair_string_ByteSize,
) -> *mut pair_string_ByteSize {
    __unwrap_iter_impl_pair_string_ByteSize_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ed81(
    __orig_iter: *mut pair_vector_i32_vector_i32,
    __iter: *mut pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    __unwrap_iter_impl_pair_vector_i32_vector_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d5a6(__orig_iter: *mut pair_3bd7, __iter: *mut pair_3bd7) -> *mut pair_3bd7 {
    __unwrap_iter_impl_32c0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ba86(__orig_iter: *mut pair_usize_i32, __iter: *mut pair_usize_i32) -> *mut pair_usize_i32 {
    __unwrap_iter_impl_pair_usize_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4821(
    __orig_iter: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
    __iter: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
) -> reverse_iterator___wrap_iter_pair_usize_i32_ptr {
    __unwrap_iter_impl_1482::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_df19(
    __orig_iter: reverse_iterator_pair_usize_i32_ptr,
    __iter: reverse_iterator_pair_usize_i32_ptr,
) -> reverse_iterator_pair_usize_i32_ptr {
    __unwrap_iter_impl_029f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_bool_ptr_14ea(
    __orig_iter: *mut tuple_bool,
    __iter: *mut tuple_bool,
) -> *mut tuple_bool {
    __unwrap_iter_impl_tuple_bool_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_i8_ptr_b24d(__orig_iter: *mut tuple_i8, __iter: *mut tuple_i8) -> *mut tuple_i8 {
    __unwrap_iter_impl_tuple_i8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b631(
    __orig_iter: *mut tuple_const_i8_ptr_i32,
    __iter: *mut tuple_const_i8_ptr_i32,
) -> *mut tuple_const_i8_ptr_i32 {
    __unwrap_iter_impl_tuple_const_i8_ptr_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_f64_ptr_63f3(__orig_iter: *mut tuple_f64, __iter: *mut tuple_f64) -> *mut tuple_f64 {
    __unwrap_iter_impl_tuple_f64_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f093(
    __orig_iter: *mut tuple_CopyableAny_7dda,
    __iter: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    __unwrap_iter_impl_edce::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6735(
    __orig_iter: *mut tuple_CopyableAny_aefe,
    __iter: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    __unwrap_iter_impl_65a2::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_623f(
    __orig_iter: *mut tuple_CopyableAny_CopyableAny,
    __iter: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    __unwrap_iter_impl_c449::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d5b0(
    __orig_iter: *mut tuple_CopyableAny,
    __iter: *mut tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    __unwrap_iter_impl_tuple_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ce71(__orig_iter: *mut tuple_b38f, __iter: *mut tuple_b38f) -> *mut tuple_b38f {
    __unwrap_iter_impl_3554::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3fdf(__orig_iter: *mut tuple_1705, __iter: *mut tuple_1705) -> *mut tuple_1705 {
    __unwrap_iter_impl_7418::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_900d(__orig_iter: *mut tuple_c20e, __iter: *mut tuple_c20e) -> *mut tuple_c20e {
    __unwrap_iter_impl_3b30::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3978(__orig_iter: *mut tuple_5abf, __iter: *mut tuple_5abf) -> *mut tuple_5abf {
    __unwrap_iter_impl_6a4f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bce6(__orig_iter: *mut tuple_8723, __iter: *mut tuple_8723) -> *mut tuple_8723 {
    __unwrap_iter_impl_d62e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dfcf(__orig_iter: *mut tuple_59c5, __iter: *mut tuple_59c5) -> *mut tuple_59c5 {
    __unwrap_iter_impl_5a9a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b9dd(__orig_iter: *mut tuple_cefd, __iter: *mut tuple_cefd) -> *mut tuple_cefd {
    __unwrap_iter_impl_c79f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5ad9(__orig_iter: *mut tuple_225c, __iter: *mut tuple_225c) -> *mut tuple_225c {
    __unwrap_iter_impl_3d86::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8144(__orig_iter: *mut tuple_292b, __iter: *mut tuple_292b) -> *mut tuple_292b {
    __unwrap_iter_impl_cc1c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c043(
    __orig_iter: *mut tuple_ElementOfImplCorpusType_u8,
    __iter: *mut tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    __unwrap_iter_impl_cb32::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_25db(
    __orig_iter: *mut tuple_ElementOfImplCorpusType,
    __iter: *mut tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_8f25::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5102(
    __orig_iter: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __iter: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    __unwrap_iter_impl_93ce::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_feb1(
    __orig_iter: *mut tuple_i32_i32_tuple_i32,
    __iter: *mut tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    __unwrap_iter_impl_tuple_i32_i32_tuple_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c4ef(
    __orig_iter: *mut tuple_i32_i32_vector_u8_bool,
    __iter: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    __unwrap_iter_impl_c985::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d260(
    __orig_iter: *mut tuple_i32_i32_vector_u8,
    __iter: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    __unwrap_iter_impl_tuple_i32_i32_vector_u8_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_i32_ptr_ef92(__orig_iter: *mut tuple_i32, __iter: *mut tuple_i32) -> *mut tuple_i32 {
    __unwrap_iter_impl_tuple_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_02d4(
    __orig_iter: *mut tuple_array_i32_4,
    __iter: *mut tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    __unwrap_iter_impl_tuple_array_i32_4_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7f97(
    __orig_iter: *mut tuple_list_CopyableAny,
    __iter: *mut tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    __unwrap_iter_impl_tuple_list_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5503(
    __orig_iter: *mut tuple_list_i32_list_i32,
    __iter: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    __unwrap_iter_impl_tuple_list_i32_list_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4181(__orig_iter: *mut tuple_fff1, __iter: *mut tuple_fff1) -> *mut tuple_fff1 {
    __unwrap_iter_impl_b538::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_153d(
    __orig_iter: *mut tuple_list_tuple_string_CopyableAny,
    __iter: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    __unwrap_iter_impl_f9e1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3698(__orig_iter: *mut tuple_4b37, __iter: *mut tuple_4b37) -> *mut tuple_4b37 {
    __unwrap_iter_impl_abfb::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e1da(__orig_iter: *mut tuple_7018, __iter: *mut tuple_7018) -> *mut tuple_7018 {
    __unwrap_iter_impl_bf8d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4541(__orig_iter: *mut tuple_a178, __iter: *mut tuple_a178) -> *mut tuple_a178 {
    __unwrap_iter_impl_d26a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_14f3(__orig_iter: *mut tuple_5bd2, __iter: *mut tuple_5bd2) -> *mut tuple_5bd2 {
    __unwrap_iter_impl_fe57::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9ef7(__orig_iter: *mut tuple_44cc, __iter: *mut tuple_44cc) -> *mut tuple_44cc {
    __unwrap_iter_impl_1435::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dc7b(
    __orig_iter: *mut tuple_string_CopyableAny,
    __iter: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    __unwrap_iter_impl_tuple_string_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8872(
    __orig_iter: *mut tuple_string_string,
    __iter: *mut tuple_string_string,
) -> *mut tuple_string_string {
    __unwrap_iter_impl_tuple_string_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_string_ptr_837f(
    __orig_iter: *mut tuple_string,
    __iter: *mut tuple_string,
) -> *mut tuple_string {
    __unwrap_iter_impl_tuple_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7016(__orig_iter: *mut tuple_8356, __iter: *mut tuple_8356) -> *mut tuple_8356 {
    __unwrap_iter_impl_6567::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f410(
    __orig_iter: *mut tuple_tuple_CopyableAny,
    __iter: *mut tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    __unwrap_iter_impl_tuple_tuple_CopyableAny_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_61f9(
    __orig_iter: *mut tuple_tuple_ElementOfImplCorpusType,
    __iter: *mut tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    __unwrap_iter_impl_2c2c::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_07d2(__orig_iter: *mut tuple_59d1, __iter: *mut tuple_59d1) -> *mut tuple_59d1 {
    __unwrap_iter_impl_dc5f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4266(__orig_iter: *mut tuple_07ea, __iter: *mut tuple_07ea) -> *mut tuple_07ea {
    __unwrap_iter_impl_e16a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8b2d(__orig_iter: *mut tuple_e895, __iter: *mut tuple_e895) -> *mut tuple_e895 {
    __unwrap_iter_impl_6d4e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_71d9(__orig_iter: *mut tuple_7caf, __iter: *mut tuple_7caf) -> *mut tuple_7caf {
    __unwrap_iter_impl_6592::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0fb2(__orig_iter: *mut tuple_8365, __iter: *mut tuple_8365) -> *mut tuple_8365 {
    __unwrap_iter_impl_6638::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6e65(__orig_iter: *mut tuple_d73d, __iter: *mut tuple_d73d) -> *mut tuple_d73d {
    __unwrap_iter_impl_69a8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_016d(__orig_iter: *mut tuple_f893, __iter: *mut tuple_f893) -> *mut tuple_f893 {
    __unwrap_iter_impl_bb6d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bf95(
    __orig_iter: *mut tuple_variant_Flag_Flag,
    __iter: *mut tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    __unwrap_iter_impl_tuple_variant_Flag_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_56da(
    __orig_iter: *mut tuple_vector_i32_i32,
    __iter: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    __unwrap_iter_impl_tuple_vector_i32_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dc8a(
    __orig_iter: *mut tuple_u8_ElementOfImplCorpusType,
    __iter: *mut tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    __unwrap_iter_impl_6b40::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_tuple_u32_ptr_4f31(__orig_iter: *mut tuple_u32, __iter: *mut tuple_u32) -> *mut tuple_u32 {
    __unwrap_iter_impl_tuple_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d4bd(
    __orig_iter: *mut variant_i8_ElementOfImplCorpusType,
    __iter: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __unwrap_iter_impl_a036::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_118f(
    __orig_iter: *mut variant_CopyableAny_dc04,
    __iter: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    __unwrap_iter_impl_2c4d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d2a5(
    __orig_iter: *mut variant_CopyableAny_f486,
    __iter: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    __unwrap_iter_impl_9da9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ba91(__orig_iter: *mut variant_ede0, __iter: *mut variant_ede0) -> *mut variant_ede0 {
    __unwrap_iter_impl_1b89::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_abd9(
    __orig_iter: *mut variant_ElementOfImplCorpusType_i32,
    __iter: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    __unwrap_iter_impl_db64::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a942(__orig_iter: *mut variant_d3fa, __iter: *mut variant_d3fa) -> *mut variant_d3fa {
    __unwrap_iter_impl_d2d2::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9748(__orig_iter: *mut variant_e1d0, __iter: *mut variant_e1d0) -> *mut variant_e1d0 {
    __unwrap_iter_impl_39ff::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_daa8(
    __orig_iter: *mut variant_ElementOfImplCorpusType_u32,
    __iter: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    __unwrap_iter_impl_3a1f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bbb0(__orig_iter: *mut variant_09ab, __iter: *mut variant_09ab) -> *mut variant_09ab {
    __unwrap_iter_impl_6909::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7f18(__orig_iter: *mut variant_00fe, __iter: *mut variant_00fe) -> *mut variant_00fe {
    __unwrap_iter_impl_18c9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_091d(__orig_iter: *mut variant_37e9, __iter: *mut variant_37e9) -> *mut variant_37e9 {
    __unwrap_iter_impl_8075::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b52c(__orig_iter: *mut variant_1f78, __iter: *mut variant_1f78) -> *mut variant_1f78 {
    __unwrap_iter_impl_99f9::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_346d(
    __orig_iter: *mut variant_Flag_Flag,
    __iter: *mut variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    __unwrap_iter_impl_variant_Flag_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_vector_Edge_ptr_b079(
    __orig_iter: *mut vector_Edge,
    __iter: *mut vector_Edge,
) -> *mut vector_Edge {
    __unwrap_iter_impl_vector_Edge_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_vector_i32_ptr_c0a2(
    __orig_iter: *mut vector_i32,
    __iter: *mut vector_i32,
) -> *mut vector_i32 {
    __unwrap_iter_impl_vector_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f9a8(__orig_iter: *mut vector_string, __iter: *mut vector_string) -> *mut vector_string {
    __unwrap_iter_impl_vector_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5638(
    __orig_iter: *mut Matcher_Node_ptr,
    __iter: *mut Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    __unwrap_iter_impl_Matcher_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9fa6(
    __orig_iter: *mut DefaultExportKind,
    __iter: *mut DefaultExportKind,
) -> *mut DefaultExportKind {
    __unwrap_iter_impl_DefaultExportKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8683(
    __orig_iter: *mut DriverActionKind,
    __iter: *mut DriverActionKind,
) -> *mut DriverActionKind {
    __unwrap_iter_impl_DriverActionKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_534d(
    __orig_iter: *mut DriverActionSpec,
    __iter: *mut DriverActionSpec,
) -> *mut DriverActionSpec {
    __unwrap_iter_impl_DriverActionSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_EdgeKind_ptr_fb9a(__orig_iter: *mut EdgeKind, __iter: *mut EdgeKind) -> *mut EdgeKind {
    __unwrap_iter_impl_EdgeKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_EdgeSpec_ptr_5c75(__orig_iter: *mut EdgeSpec, __iter: *mut EdgeSpec) -> *mut EdgeSpec {
    __unwrap_iter_impl_EdgeSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_OpKind_ptr_c687(__orig_iter: *mut OpKind, __iter: *mut OpKind) -> *mut OpKind {
    __unwrap_iter_impl_OpKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e43e(
    __orig_iter: *mut SourceModuleSpec,
    __iter: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __unwrap_iter_impl_SourceModuleSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_StmtSpec_ptr_e2e1(__orig_iter: *mut StmtSpec, __iter: *mut StmtSpec) -> *mut StmtSpec {
    __unwrap_iter_impl_StmtSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bd70(
    __orig_iter: *mut SyntheticModuleKind,
    __iter: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    __unwrap_iter_impl_SyntheticModuleKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f8f0(__orig_iter: *mut ThenSettleKind, __iter: *mut ThenSettleKind) -> *mut ThenSettleKind {
    __unwrap_iter_impl_ThenSettleKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WrapperKind_ptr_fe3a(
    __orig_iter: *mut WrapperKind,
    __iter: *mut WrapperKind,
) -> *mut WrapperKind {
    __unwrap_iter_impl_WrapperKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_40fe(__orig_iter: *mut Local_String_, __iter: *mut Local_String_) -> *mut Local_String_ {
    __unwrap_iter_impl_Local_String__ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Chunk_ptr_b211(
    __orig_iter: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __iter: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __unwrap_iter_impl_Chunk_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_066a(__orig_iter: *mut NonTrivial_i32, __iter: *mut NonTrivial_i32) -> *mut NonTrivial_i32 {
    __unwrap_iter_impl_NonTrivial_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_SharedFlag_ptr_03f8(
    __orig_iter: *mut SharedFlag,
    __iter: *mut SharedFlag,
) -> *mut SharedFlag {
    __unwrap_iter_impl_SharedFlag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ScopeType_ptr_92eb(
    __orig_iter: *mut ScopeIterator_ScopeType,
    __iter: *mut ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    __unwrap_iter_impl_ScopeType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_13ee(
    __orig_iter: *mut InnerPointerResolutionTest_ObjectRequest,
    __iter: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    __unwrap_iter_impl_ObjectRequest_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1fca(
    __orig_iter: *mut SnapshotScopeId,
    __iter: *mut SnapshotScopeId,
) -> *mut SnapshotScopeId {
    __unwrap_iter_impl_SnapshotScopeId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FlagAndName_ptr_cf7f(
    __orig_iter: *mut FlagAndName,
    __iter: *mut FlagAndName,
) -> *mut FlagAndName {
    __unwrap_iter_impl_FlagAndName_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e4e6(
    __orig_iter: *mut Handle_FixedArray,
    __iter: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    __unwrap_iter_impl_Handle_FixedArray_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7e8c(__orig_iter: *mut Handle_JSArray, __iter: *mut Handle_JSArray) -> *mut Handle_JSArray {
    __unwrap_iter_impl_Handle_JSArray_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c0c9(
    __orig_iter: *const *mut HeapEntry,
    __iter: *const *mut HeapEntry,
) -> *const *mut HeapEntry {
    __unwrap_iter_impl_const_HeapEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d9d1(
    __orig_iter: *mut MicrotaskQueueTestConfig,
    __iter: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    __unwrap_iter_impl_MicrotaskQueueTestConfig_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_93fe(
    __orig_iter: *mut NumberFormatSpan,
    __iter: *mut NumberFormatSpan,
) -> *mut NumberFormatSpan {
    __unwrap_iter_impl_NumberFormatSpan_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FunctionId_ptr_9942(
    __orig_iter: *mut Runtime_FunctionId,
    __iter: *mut Runtime_FunctionId,
) -> *mut Runtime_FunctionId {
    __unwrap_iter_impl_FunctionId_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5bf6(__orig_iter: *mut Tagged_Object, __iter: *mut Tagged_Object) -> *mut Tagged_Object {
    __unwrap_iter_impl_Tagged_Object_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_77f7(__orig_iter: *mut ParameterType, __iter: *mut ParameterType) -> *mut ParameterType {
    __unwrap_iter_impl_ParameterType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a0e1(
    __orig_iter: *mut AllocatedOperand,
    __iter: *mut AllocatedOperand,
) -> *mut AllocatedOperand {
    __unwrap_iter_impl_AllocatedOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7446(
    __orig_iter: *mut ConstantOperand,
    __iter: *mut ConstantOperand,
) -> *mut ConstantOperand {
    __unwrap_iter_impl_ConstantOperand_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a3aa(__orig_iter: *mut ElementAccess, __iter: *mut ElementAccess) -> *mut ElementAccess {
    __unwrap_iter_impl_ElementAccess_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f352(
    __orig_iter: *mut *mut *mut FrameStateDescriptor,
    __iter: *mut *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    __unwrap_iter_impl_573b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5ca6(
    __orig_iter: *mut *mut *mut Instruction,
    __iter: *mut *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    __unwrap_iter_impl_Instruction_ptr_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3e77(
    __orig_iter: *mut WriteBarrierKind,
    __iter: *mut WriteBarrierKind,
) -> *mut WriteBarrierKind {
    __unwrap_iter_impl_WriteBarrierKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_31fb(__orig_iter: *mut SharedOperator, __iter: *mut SharedOperator) -> *mut SharedOperator {
    __Cr___unwrap_iter_impl_SharedOperator_ptr_1_3d49f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3af8(
    __orig_iter: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __iter: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __Cr___unwrap_iter_impl_SharedOperator_ptr_1_d3650::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PureOperator_ptr_934e(
    __orig_iter: *mut PureOperator,
    __iter: *mut PureOperator,
) -> *mut PureOperator {
    __unwrap_iter_impl_PureOperator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_1c22(
    __orig_iter: *mut BinaryOperation,
    __iter: *mut BinaryOperation,
) -> *mut BinaryOperation {
    __unwrap_iter_impl_BinaryOperation_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9251(
    __orig_iter: *mut LoadWithToInt64Extension,
    __iter: *mut LoadWithToInt64Extension,
) -> *mut LoadWithToInt64Extension {
    __unwrap_iter_impl_LoadWithToInt64Extension_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_MachInst2_ptr_be73(__orig_iter: *mut MachInst2, __iter: *mut MachInst2) -> *mut MachInst2 {
    __unwrap_iter_impl_MachInst2_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_MemoryAccess_ptr_47ab(
    __orig_iter: *mut MemoryAccess,
    __iter: *mut MemoryAccess,
) -> *mut MemoryAccess {
    __unwrap_iter_impl_MemoryAccess_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_AddOrSub128_ptr_29cf(
    __orig_iter: *mut AddOrSub128,
    __iter: *mut AddOrSub128,
) -> *mut AddOrSub128 {
    __unwrap_iter_impl_AddOrSub128_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ArchShuffle_ptr_c797(
    __orig_iter: *mut ArchShuffle,
    __iter: *mut ArchShuffle,
) -> *mut ArchShuffle {
    __unwrap_iter_impl_ArchShuffle_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_BoundedLoop_ptr_69d1(
    __orig_iter: *mut BoundedLoop,
    __iter: *mut BoundedLoop,
) -> *mut BoundedLoop {
    __unwrap_iter_impl_BoundedLoop_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8bb8(
    __orig_iter: *mut BoundedPartialLoop,
    __iter: *mut BoundedPartialLoop,
) -> *mut BoundedPartialLoop {
    __unwrap_iter_impl_BoundedPartialLoop_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Float32Type_ptr_6dfc(
    __orig_iter: *mut Float32Type,
    __iter: *mut Float32Type,
) -> *mut Float32Type {
    __unwrap_iter_impl_Float32Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Float64Type_ptr_d54c(
    __orig_iter: *mut Float64Type,
    __iter: *mut Float64Type,
) -> *mut Float64Type {
    __unwrap_iter_impl_Float64Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7e90(
    __orig_iter: *mut OverflowBinopOp,
    __iter: *mut OverflowBinopOp,
) -> *mut OverflowBinopOp {
    __unwrap_iter_impl_OverflowBinopOp_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_09fa(
    __orig_iter: *mut ShuffleWithZeroInput,
    __iter: *mut ShuffleWithZeroInput,
) -> *mut ShuffleWithZeroInput {
    __unwrap_iter_impl_ShuffleWithZeroInput_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f08c(
    __orig_iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __iter: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_75536::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a01e(
    __orig_iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __iter: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_07b3b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d1cc(
    __orig_iter: *mut *mut SnapshotTable_i32_SnapshotData,
    __iter: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __Cr___unwrap_iter_impl_SnapshotData_ptr_ptr_1_b8e1a::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d7ad(
    __orig_iter: *mut *mut SnapshotTableEntry_bool_KeyData,
    __iter: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __unwrap_iter_impl_158b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_63e6(
    __orig_iter: *mut *mut SnapshotTableEntry_i32_Data,
    __iter: *mut *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    __unwrap_iter_impl_0d97::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6d96(
    __orig_iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __unwrap_iter_impl_c64e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_210f(
    __orig_iter: *mut SwizzleConstants,
    __iter: *mut SwizzleConstants,
) -> *mut SwizzleConstants {
    __unwrap_iter_impl_SwizzleConstants_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Word32Type_ptr_6ab3(
    __orig_iter: *mut Word32Type,
    __iter: *mut Word32Type,
) -> *mut Word32Type {
    __unwrap_iter_impl_Word32Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Word64Type_ptr_fe9e(
    __orig_iter: *mut Word64Type,
    __iter: *mut Word64Type,
) -> *mut Word64Type {
    __unwrap_iter_impl_Word64Type_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestCaseData_ptr_3c51(
    __orig_iter: *mut TestCaseData,
    __iter: *mut TestCaseData,
) -> *mut TestCaseData {
    __unwrap_iter_impl_TestCaseData_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Flag_ptr_0e89(__orig_iter: *mut Flag, __iter: *mut Flag) -> *mut Flag {
    __unwrap_iter_impl_Flag_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_0c71(__orig_iter: *mut *mut Node, __iter: *mut *mut Node) -> *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c249(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Symbol_ptr_ptr_3717(
    __orig_iter: *mut *mut Symbol,
    __iter: *mut *mut Symbol,
) -> *mut *mut Symbol {
    __unwrap_iter_impl_Symbol_ptr_ptr_1::__Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_efebe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_98b8(__orig_iter: *const *mut Symbol, __iter: *const *mut Symbol) -> *const *mut Symbol {
    __unwrap_iter_impl_const_Symbol_ptr_ptr_1::__Cr___rewrap_Symbol_ptr_ptr_Symbol_ptr_ptr_c4d6c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_BreakPoint_ptr_e8d1(
    __orig_iter: *mut BreakHandler_BreakPoint,
    __iter: *mut BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    __unwrap_iter_impl_BreakPoint_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d622(
    __orig_iter: *mut CollectValuesBreakHandler_BreakpointValues,
    __iter: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    __unwrap_iter_impl_BreakpointValues_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d2b6(
    __orig_iter: *mut DebugSideTableEntry,
    __iter: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    __unwrap_iter_impl_DebugSideTableEntry_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_AddressType_ptr_5162(
    __orig_iter: *mut AddressType,
    __iter: *mut AddressType,
) -> *mut AddressType {
    __unwrap_iter_impl_AddressType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_CompileType_ptr_d9c1(
    __orig_iter: *mut CompileType,
    __iter: *mut CompileType,
) -> *mut CompileType {
    __unwrap_iter_impl_CompileType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FuzzBinopOp_ptr_8827(
    __orig_iter: *mut FuzzBinopOp,
    __iter: *mut FuzzBinopOp,
) -> *mut FuzzBinopOp {
    __unwrap_iter_impl_FuzzBinopOp_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5414(
    __orig_iter: *mut FuzzExtMulPairwiseTree,
    __iter: *mut FuzzExtMulPairwiseTree,
) -> *mut FuzzExtMulPairwiseTree {
    __unwrap_iter_impl_FuzzExtMulPairwiseTree_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_GenericKind_ptr_b41c(
    __orig_iter: *mut GenericKind,
    __iter: *mut GenericKind,
) -> *mut GenericKind {
    __unwrap_iter_impl_GenericKind_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Nullability_ptr_8a3a(
    __orig_iter: *mut Nullability,
    __iter: *mut Nullability,
) -> *mut Nullability {
    __unwrap_iter_impl_Nullability_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4e11(
    __orig_iter: *mut TrapHandlerStyle,
    __iter: *mut TrapHandlerStyle,
) -> *mut TrapHandlerStyle {
    __unwrap_iter_impl_TrapHandlerStyle_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2ae8(__orig_iter: *mut WasmCodeRange, __iter: *mut WasmCodeRange) -> *mut WasmCodeRange {
    __unwrap_iter_impl_WasmCodeRange_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WasmOpcode_ptr_0b58(
    __orig_iter: *mut WasmOpcode,
    __iter: *mut WasmOpcode,
) -> *mut WasmOpcode {
    __unwrap_iter_impl_WasmOpcode_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WasmValue_ptr_55a0(__orig_iter: *mut WasmValue, __iter: *mut WasmValue) -> *mut WasmValue {
    __unwrap_iter_impl_WasmValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_FieldType_ptr_c8ce(__orig_iter: *mut FieldType, __iter: *mut FieldType) -> *mut FieldType {
    __unwrap_iter_impl_FieldType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Module_ptr_fa5d(__orig_iter: *mut Module, __iter: *mut Module) -> *mut Module {
    __unwrap_iter_impl_Module_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6c89(__orig_iter: *mut RecursionGroup, __iter: *mut RecursionGroup) -> *mut RecursionGroup {
    __unwrap_iter_impl_RecursionGroup_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_SubType_ptr_4b4b(__orig_iter: *mut SubType, __iter: *mut SubType) -> *mut SubType {
    __unwrap_iter_impl_SubType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ValType_ptr_adc3(__orig_iter: *mut ValType, __iter: *mut ValType) -> *mut ValType {
    __unwrap_iter_impl_ValType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_void_ptr_ptr_c3b9(
    __orig_iter: *mut *mut rt::c_void,
    __iter: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    __unwrap_iter_impl_void_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9f4b(
    __orig_iter: *const *mut rt::c_void,
    __iter: *const *mut rt::c_void,
) -> *const *mut rt::c_void {
    __unwrap_iter_impl_const_void_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}
