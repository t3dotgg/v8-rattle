// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::Global_Module;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::unwrap_range::__Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398;
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_i8;
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr, _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr,
    __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_a72e2,
    __always_false, __uninitialized_allocator_copy_impl_a7a0,
    __uninitialized_allocator_copy_impl_allocator_i32_const_i32_i32_0,
};
use crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__algorithm::copy::{copy_const_i8_ptr_i8_ptr, copy_f6dd, copy_i32_ptr_i32_ptr};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __in_out_result_const_u32_ptr_u32_ptr, __in_out_result_const_usize_ptr_usize_ptr, __in_out_result_i32_ptr_i32_ptr,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_243f, __rewrap_iter_MachineType_ptr_e2f1, __rewrap_iter_MemoryRange_ptr_12e0,
    __rewrap_iter_ValueType_ptr_fa87, __rewrap_iter_Value_ptr_1acc, __rewrap_iter_f64_ptr_f64_ptr_3aa2,
    __rewrap_iter_f94b, __rewrap_iter_i32_ptr_i32_ptr_1eb3, __rewrap_iter_i8_ptr_i8_ptr_65e7,
    __rewrap_iter_string_view_ptr_4283, __rewrap_iter_u16_ptr_u16_ptr_246f, __rewrap_iter_u32_ptr_u32_ptr_7e41,
    __rewrap_iter_u8_ptr_u8_ptr_62e3, __unwrap_iter_4575, __unwrap_iter_MachineType_ptr_5dda,
    __unwrap_iter_MemoryRange_ptr_d051, __unwrap_iter_ValueType_ptr_e31a, __unwrap_iter_Value_ptr_a5dc,
    __unwrap_iter_cdf1, __unwrap_iter_f64_ptr_78d3, __unwrap_iter_i16_ptr_66f4, __unwrap_iter_i32_ptr_75bc,
    __unwrap_iter_i8_ptr_a6e6, __unwrap_iter_i8_ptr_c87f, __unwrap_iter_string_view_ptr_1136,
    __unwrap_iter_u16_ptr_e878, __unwrap_iter_u32_ptr_9efb, __unwrap_iter_u8_ptr_6b9a,
};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_MemoryRange_ptr_MemoryRange_ptr, __unwrap_range_f78f, __unwrap_range_fdd1,
    __unwrap_range_i32_ptr_i32_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_ValueType_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_f64_ptr, op_eq___wrap_iter_const_i32_ptr_ref,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Block_ptr_8552e, __Cr_allocator_Chunk_3b87f, __Cr_allocator_Type_a33b9, __Cr_allocator_Value_dfcb7,
    __Cr_allocator_u16_52d2b, allocator_CustomSpaceIndex, allocator_Handle_Map, allocator_HeapEntry_ptr,
    allocator_HeapObjectHeader_ptr, allocator_InstructionOperand, allocator_MachineType, allocator_MemoryRange,
    allocator_NumberFormatSpan, allocator_Tagged_Object, allocator_ValueType, allocator_f64, allocator_i16,
    allocator_i32, allocator_string_view, allocator_u32, allocator_u8, allocator_unique_ptr_CustomSpaceBase,
    allocator_vector_u16, allocator_void_ptr,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_78224, allocator_traits_allocator_i32, allocator_traits_allocator_string_view,
    allocator_traits_allocator_u32, allocator_traits_allocator_u8,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Type_Type_ptr_141_ab71a, __Cr___to_address_i8_i8_ptr_141_45058,
    __Cr___to_address_u16_u16_ptr_141_82f08, __to_address_Block_ptr, __to_address_Handle_Map,
    __to_address_Handle_String_, __to_address_InstructionOperand, __to_address_WasmCodePointer, __to_address_i16,
    __to_address_i32, __to_address_string_view, __to_address_u32, __to_address_u8,
    __to_address_unique_ptr_CustomSpaceBase, __to_address_vector_u16,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_19c7, __exception_guard_noexceptions_df64, __make_exception_guard_6ef1,
    __make_exception_guard_70df,
};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_Map, Handle_String_, Handle_WasmExportedFunction,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__memory::allocator::{allocator_Symbol_ptr, allocator_vector_string};
use crate::src::torque::copies::lib::__memory::allocator_traits::allocator_traits_allocator_vector_string;
use crate::src::torque::earley_parser::Symbol;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, ZoneIntAllocator};
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_path_ptr_4917, __unwrap_iter_path_ptr_c2e7,
};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_const_void_ptr, allocator_eb02, allocator_path, allocator_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::__to_address_shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_impl_allocator_path_cdf6;
use crate::test_::shared::copies::lib::__memory::allocator::allocator_vector_i32;
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_vector_i32;
use crate::test_::shared::copies::lib::__memory::pointer_traits::__to_address_vector_i32;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_240_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::lib::__algorithm::copy::{
    copy_00bf, copy_036d, copy_0487, copy_084a, copy_0862, copy_0e5f, copy_1334, copy_17bc, copy_1e45, copy_22ea,
    copy_2e1d, copy_2e30, copy_2f0d, copy_30a4, copy_3207, copy_364d, copy_3843, copy_3b06, copy_3f23, copy_4229,
    copy_4a83, copy_4d46, copy_50ae, copy_5296, copy_561e, copy_56be, copy_5858, copy_5c0c, copy_5c25, copy_5de9,
    copy_5eda, copy_6bbf, copy_6d6f, copy_75f0, copy_761b, copy_81a8, copy_85ce, copy_8db2, copy_8e86, copy_8ec7,
    copy_91b5, copy_9d8a, copy_9e33, copy_Edge_ptr_Edge_ptr, copy_GenericKind_ptr_GenericKind_ptr,
    copy_MemoryRange_ptr_MemoryRange_ptr, copy_WasmOpcode_ptr_WasmOpcode_ptr, copy_WasmValue_ptr_WasmValue_ptr,
    copy_a5af, copy_a7e4, copy_a825, copy_a8cb, copy_ab4d, copy_af47, copy_b54a, copy_baad, copy_bd1e, copy_bf8e,
    copy_c4c5, copy_const_Chunk_ptr_Chunk_ptr, copy_const_EdgeKind_ptr_EdgeKind_ptr, copy_const_Edge_ptr_Edge_ptr,
    copy_const_Flag_ptr_Flag_ptr, copy_const_Node_ptr_ptr_Node_ptr_ptr, copy_const_OldLimit_ptr_OldLimit_ptr,
    copy_const_OpKind_ptr_OpKind_ptr, copy_const_ValType_ptr_ValType_ptr, copy_const_Value_ptr_Value_ptr,
    copy_const_i16_ptr_i16_ptr, copy_const_void_ptr_ptr_void_ptr_ptr, copy_d11c, copy_d396, copy_d3b4, copy_d5f8,
    copy_d5fa, copy_d6ea, copy_da7f, copy_db8a, copy_df02, copy_dfd7, copy_e1bf, copy_e535, copy_ea83, copy_ecca,
    copy_ed5b, copy_ee3e, copy_f605, copy_f64_ptr_f64_ptr, copy_f76d, copy_f802, copy_ff1a,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __in_out_result_35e1, __in_out_result_4008, __in_out_result_4e23, __in_out_result_551b, __in_out_result_5f26,
    __in_out_result_6658, __in_out_result_8bcc, __in_out_result_Float32_ptr_Float32_ptr,
    __in_out_result_GenericKind_ptr_GenericKind_ptr, __in_out_result_LeafNode_ptr_ptr_0c29,
    __in_out_result_LeafNode_ptr_ptr_5aa3, __in_out_result_LeafNode_ptr_ptr_a3d3,
    __in_out_result_LeafNode_ptr_ptr_da6b, __in_out_result_LeafNode_ptr_ptr_e8e4, __in_out_result_cd9a,
    __in_out_result_const_Float32_ptr_Float32_ptr, __in_out_result_d324, __in_out_result_df58, __in_out_result_dff9,
    __in_out_result_e275, __in_out_result_e89a,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_016d, __rewrap_iter_02d4, __rewrap_iter_06ae, __rewrap_iter_07d2, __rewrap_iter_091d,
    __rewrap_iter_09fa, __rewrap_iter_0fb2, __rewrap_iter_118f, __rewrap_iter_13ee, __rewrap_iter_14f3,
    __rewrap_iter_153d, __rewrap_iter_1c22, __rewrap_iter_1fca, __rewrap_iter_210f, __rewrap_iter_25db,
    __rewrap_iter_2ae8, __rewrap_iter_31fb, __rewrap_iter_31fc, __rewrap_iter_346d, __rewrap_iter_3698,
    __rewrap_iter_392b, __rewrap_iter_3978, __rewrap_iter_39d7, __rewrap_iter_3af8, __rewrap_iter_3e77,
    __rewrap_iter_3fdf, __rewrap_iter_4083, __rewrap_iter_40ef, __rewrap_iter_40fe, __rewrap_iter_4181,
    __rewrap_iter_4266, __rewrap_iter_453a, __rewrap_iter_4541, __rewrap_iter_455a, __rewrap_iter_4cb5,
    __rewrap_iter_4e11, __rewrap_iter_5102, __rewrap_iter_5180, __rewrap_iter_5414, __rewrap_iter_5503,
    __rewrap_iter_5638, __rewrap_iter_56da, __rewrap_iter_587f, __rewrap_iter_5a7b, __rewrap_iter_5ad9,
    __rewrap_iter_5bf6, __rewrap_iter_61f9, __rewrap_iter_623f, __rewrap_iter_658a, __rewrap_iter_66c6,
    __rewrap_iter_6735, __rewrap_iter_6c89, __rewrap_iter_6e50, __rewrap_iter_6e65, __rewrap_iter_7016,
    __rewrap_iter_71d9, __rewrap_iter_7446, __rewrap_iter_77f7, __rewrap_iter_7dd9, __rewrap_iter_7e07,
    __rewrap_iter_7e8c, __rewrap_iter_7e90, __rewrap_iter_7f18, __rewrap_iter_7f97, __rewrap_iter_8144,
    __rewrap_iter_85af, __rewrap_iter_8683, __rewrap_iter_8872, __rewrap_iter_888f, __rewrap_iter_8b2d,
    __rewrap_iter_8bb8, __rewrap_iter_900d, __rewrap_iter_9251, __rewrap_iter_93fe, __rewrap_iter_9748,
    __rewrap_iter_9ef7, __rewrap_iter_9fa6, __rewrap_iter_ASTNode_ptr_f805, __rewrap_iter_AddOrSub128_ptr_29cf,
    __rewrap_iter_AddressType_ptr_5162, __rewrap_iter_ArchShuffle_ptr_c797, __rewrap_iter_BoundedLoop_ptr_69d1,
    __rewrap_iter_BreakPoint_ptr_e8d1, __rewrap_iter_Chunk_ptr_b211, __rewrap_iter_CompileType_ptr_d9c1,
    __rewrap_iter_CopyableAny_ptr_3754, __rewrap_iter_EdgeKind_ptr_fb9a, __rewrap_iter_Edge_ptr_0e66,
    __rewrap_iter_FieldType_ptr_c8ce, __rewrap_iter_FlagAndName_ptr_cf7f, __rewrap_iter_Flag_ptr_0e89,
    __rewrap_iter_Float32Type_ptr_6dfc, __rewrap_iter_Float64Type_ptr_d54c, __rewrap_iter_FunctionId_ptr_9942,
    __rewrap_iter_GenericKind_ptr_b41c, __rewrap_iter_IRObject_ptr_21c3, __rewrap_iter_MachInst2_ptr_be73,
    __rewrap_iter_MemoryAccess_ptr_47ab, __rewrap_iter_Node_ptr_ptr_0c71, __rewrap_iter_Nullability_ptr_8a3a,
    __rewrap_iter_OldLimit_ptr_dee3, __rewrap_iter_OpKind_ptr_c687, __rewrap_iter_PureOperator_ptr_934e,
    __rewrap_iter_ScopeType_ptr_92eb, __rewrap_iter_SharedFlag_ptr_03f8, __rewrap_iter_State_ptr_61f9,
    __rewrap_iter_SubType_ptr_4b4b, __rewrap_iter_Symbol_ptr_ptr_3717, __rewrap_iter_TestCaseData_ptr_3c51,
    __rewrap_iter_TestCase_ptr_0607, __rewrap_iter_TestCase_ptr_6a94, __rewrap_iter_TestCase_ptr_6ab0,
    __rewrap_iter_TestCase_ptr_80ff, __rewrap_iter_ValType_ptr_adc3, __rewrap_iter_Value_ptr_2eb3,
    __rewrap_iter_WasmOpcode_ptr_0b58, __rewrap_iter_WasmValue_ptr_55a0, __rewrap_iter_Word32Type_ptr_6ab3,
    __rewrap_iter_Word64Type_ptr_fe9e, __rewrap_iter_WrapperKind_ptr_fe3a, __rewrap_iter_YoungLimit_ptr_fc89,
    __rewrap_iter_a0e1, __rewrap_iter_a3aa, __rewrap_iter_a727, __rewrap_iter_a942, __rewrap_iter_abd9,
    __rewrap_iter_array_f32_16_ptr_a19e, __rewrap_iter_array_f32_8_ptr_4117, __rewrap_iter_array_f64_8_ptr_2c3e,
    __rewrap_iter_array_i16_16_ptr_c31f, __rewrap_iter_array_i32_4_ptr_0c6b, __rewrap_iter_array_i8_32_ptr_1d7a,
    __rewrap_iter_array_u16_16_ptr_70a1, __rewrap_iter_array_u8_16_ptr_0b82, __rewrap_iter_array_u8_32_ptr_37b7,
    __rewrap_iter_b52c, __rewrap_iter_b631, __rewrap_iter_b884, __rewrap_iter_b9dd, __rewrap_iter_ba91,
    __rewrap_iter_bbb0, __rewrap_iter_bce6, __rewrap_iter_bd70, __rewrap_iter_bf95, __rewrap_iter_c043,
    __rewrap_iter_c05d, __rewrap_iter_c33d, __rewrap_iter_c389, __rewrap_iter_c4ef, __rewrap_iter_ca4c,
    __rewrap_iter_ce71, __rewrap_iter_d260, __rewrap_iter_d2a5, __rewrap_iter_d2b6, __rewrap_iter_d4bd,
    __rewrap_iter_d5a6, __rewrap_iter_d5b0, __rewrap_iter_d622, __rewrap_iter_d684, __rewrap_iter_d9d1,
    __rewrap_iter_daa8, __rewrap_iter_dc7b, __rewrap_iter_dc8a, __rewrap_iter_de68, __rewrap_iter_dfcf,
    __rewrap_iter_e0bd, __rewrap_iter_e1da, __rewrap_iter_e4e6, __rewrap_iter_e5bd, __rewrap_iter_e983,
    __rewrap_iter_ed81, __rewrap_iter_f093, __rewrap_iter_f410, __rewrap_iter_f8f0, __rewrap_iter_f9a8,
    __rewrap_iter_feb1, __rewrap_iter_i16_ptr_i16_ptr_016d, __rewrap_iter_i8_ptr_i8_ptr_c1d5,
    __rewrap_iter_list_i32_ptr_c30b, __rewrap_iter_tuple_bool_ptr_14ea, __rewrap_iter_tuple_f64_ptr_63f3,
    __rewrap_iter_tuple_i32_ptr_ef92, __rewrap_iter_tuple_i8_ptr_b24d, __rewrap_iter_tuple_string_ptr_837f,
    __rewrap_iter_tuple_u32_ptr_4f31, __rewrap_iter_vector_Edge_ptr_b079, __rewrap_iter_vector_i32_ptr_c0a2,
    __rewrap_iter_void_ptr_ptr_c3b9, __unwrap_iter_007b, __unwrap_iter_0126, __unwrap_iter_0344, __unwrap_iter_0718,
    __unwrap_iter_07fd, __unwrap_iter_0815, __unwrap_iter_0843, __unwrap_iter_0a44, __unwrap_iter_0edc,
    __unwrap_iter_108d, __unwrap_iter_1454, __unwrap_iter_14ff, __unwrap_iter_15ff, __unwrap_iter_1774,
    __unwrap_iter_1833, __unwrap_iter_1c46, __unwrap_iter_24d5, __unwrap_iter_28a8, __unwrap_iter_296b,
    __unwrap_iter_2a70, __unwrap_iter_2c8b, __unwrap_iter_2cad, __unwrap_iter_2df8, __unwrap_iter_2e4a,
    __unwrap_iter_306b, __unwrap_iter_3258, __unwrap_iter_32b4, __unwrap_iter_36b0, __unwrap_iter_36f0,
    __unwrap_iter_38dd, __unwrap_iter_3baf, __unwrap_iter_3bf5, __unwrap_iter_3e3f, __unwrap_iter_3e90,
    __unwrap_iter_4172, __unwrap_iter_4394, __unwrap_iter_492b, __unwrap_iter_49f4, __unwrap_iter_4d10,
    __unwrap_iter_4d5e, __unwrap_iter_4dc1, __unwrap_iter_4f5b, __unwrap_iter_4fe8, __unwrap_iter_5164,
    __unwrap_iter_5225, __unwrap_iter_5289, __unwrap_iter_52f7, __unwrap_iter_544f, __unwrap_iter_549f,
    __unwrap_iter_56c7, __unwrap_iter_588a, __unwrap_iter_5b6a, __unwrap_iter_5c9e, __unwrap_iter_5e68,
    __unwrap_iter_6a81, __unwrap_iter_6ac6, __unwrap_iter_6ae7, __unwrap_iter_6b79, __unwrap_iter_6bfa,
    __unwrap_iter_6c20, __unwrap_iter_6ee0, __unwrap_iter_7174, __unwrap_iter_72f0, __unwrap_iter_78c0,
    __unwrap_iter_7a7b, __unwrap_iter_7b84, __unwrap_iter_7f6f, __unwrap_iter_7fb3, __unwrap_iter_801a,
    __unwrap_iter_823b, __unwrap_iter_84ad, __unwrap_iter_84ef, __unwrap_iter_863b, __unwrap_iter_87de,
    __unwrap_iter_8c88, __unwrap_iter_8dea, __unwrap_iter_90e9, __unwrap_iter_9245, __unwrap_iter_95a2,
    __unwrap_iter_98bc, __unwrap_iter_9dff, __unwrap_iter_ASTNode_ptr_cce2, __unwrap_iter_AddOrSub128_ptr_f2dd,
    __unwrap_iter_AddressType_ptr_a6d4, __unwrap_iter_ArchShuffle_ptr_9fcd, __unwrap_iter_BoundedLoop_ptr_1c70,
    __unwrap_iter_BreakPoint_ptr_ae0a, __unwrap_iter_Chunk_ptr_bddd, __unwrap_iter_CompileType_ptr_1694,
    __unwrap_iter_CopyableAny_ptr_24dd, __unwrap_iter_EdgeKind_ptr_426c, __unwrap_iter_Edge_ptr_98a1,
    __unwrap_iter_FieldType_ptr_731e, __unwrap_iter_FlagAndName_ptr_d42a, __unwrap_iter_Flag_ptr_3d36,
    __unwrap_iter_Float32Type_ptr_5678, __unwrap_iter_Float64Type_ptr_0330, __unwrap_iter_FunctionId_ptr_362c,
    __unwrap_iter_GenericKind_ptr_79cc, __unwrap_iter_IRObject_ptr_8ccc, __unwrap_iter_MachInst2_ptr_24b6,
    __unwrap_iter_MemoryAccess_ptr_0531, __unwrap_iter_Node_ptr_ptr_b02b, __unwrap_iter_Nullability_ptr_a5ff,
    __unwrap_iter_OldLimit_ptr_40e1, __unwrap_iter_OpKind_ptr_afb2, __unwrap_iter_PureOperator_ptr_0603,
    __unwrap_iter_ScopeType_ptr_ba88, __unwrap_iter_SharedFlag_ptr_c27e, __unwrap_iter_State_ptr_f28d,
    __unwrap_iter_SubType_ptr_b029, __unwrap_iter_Symbol_ptr_ptr_8a96, __unwrap_iter_TestCaseData_ptr_3b40,
    __unwrap_iter_TestCase_ptr_0268, __unwrap_iter_TestCase_ptr_6da7, __unwrap_iter_TestCase_ptr_98f5,
    __unwrap_iter_TestCase_ptr_ced1, __unwrap_iter_ValType_ptr_b4a4, __unwrap_iter_Value_ptr_1916,
    __unwrap_iter_WasmOpcode_ptr_c6f9, __unwrap_iter_WasmValue_ptr_04f5, __unwrap_iter_Word32Type_ptr_b654,
    __unwrap_iter_Word64Type_ptr_df55, __unwrap_iter_WrapperKind_ptr_b051, __unwrap_iter_YoungLimit_ptr_ff69,
    __unwrap_iter_a028, __unwrap_iter_a07f, __unwrap_iter_a4cb, __unwrap_iter_a763, __unwrap_iter_a871,
    __unwrap_iter_a963, __unwrap_iter_aa1d, __unwrap_iter_aabd, __unwrap_iter_ad65,
    __unwrap_iter_array_f32_16_ptr_5009, __unwrap_iter_array_f32_8_ptr_11ce, __unwrap_iter_array_f64_8_ptr_8d67,
    __unwrap_iter_array_i16_16_ptr_3a1b, __unwrap_iter_array_i32_4_ptr_2c51, __unwrap_iter_array_i8_32_ptr_694e,
    __unwrap_iter_array_u16_16_ptr_9104, __unwrap_iter_array_u8_16_ptr_27f5, __unwrap_iter_array_u8_32_ptr_89e3,
    __unwrap_iter_b176, __unwrap_iter_bafe, __unwrap_iter_bb98, __unwrap_iter_be63, __unwrap_iter_c336,
    __unwrap_iter_c670, __unwrap_iter_c81c, __unwrap_iter_cae6, __unwrap_iter_cb0e, __unwrap_iter_ccf8,
    __unwrap_iter_cf92, __unwrap_iter_d0eb, __unwrap_iter_d49c, __unwrap_iter_d5bb, __unwrap_iter_d647,
    __unwrap_iter_d943, __unwrap_iter_dd7e, __unwrap_iter_de05, __unwrap_iter_e15e, __unwrap_iter_e4f7,
    __unwrap_iter_e63e, __unwrap_iter_e958, __unwrap_iter_e9b2, __unwrap_iter_ea0d, __unwrap_iter_eb1e,
    __unwrap_iter_ec1f, __unwrap_iter_ee3b, __unwrap_iter_f297, __unwrap_iter_f30e, __unwrap_iter_f3f9,
    __unwrap_iter_f43a, __unwrap_iter_f4ee, __unwrap_iter_f9b0, __unwrap_iter_list_i32_ptr_ddc6,
    __unwrap_iter_tuple_bool_ptr_1871, __unwrap_iter_tuple_f64_ptr_942f, __unwrap_iter_tuple_i32_ptr_4e5e,
    __unwrap_iter_tuple_i8_ptr_8ac4, __unwrap_iter_tuple_string_ptr_913f, __unwrap_iter_tuple_u32_ptr_1733,
    __unwrap_iter_vector_Edge_ptr_6932, __unwrap_iter_vector_i32_ptr_f0ee, __unwrap_iter_void_ptr_ptr_ae20,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_5cbc1,
    __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_61723,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_72a3e,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_79dd5,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_7daea,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_834a9,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_858f9,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_e098d,
    __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_f03a5, __unwrap_range_0078, __unwrap_range_0186,
    __unwrap_range_037a, __unwrap_range_03aa, __unwrap_range_0433, __unwrap_range_048a, __unwrap_range_056e,
    __unwrap_range_070e, __unwrap_range_0a7d, __unwrap_range_0a89, __unwrap_range_0aa5, __unwrap_range_0aa6,
    __unwrap_range_0aac, __unwrap_range_0af6, __unwrap_range_0b89, __unwrap_range_0c2d, __unwrap_range_0ddb,
    __unwrap_range_0e01, __unwrap_range_0f78, __unwrap_range_1146, __unwrap_range_1249, __unwrap_range_127b,
    __unwrap_range_13cc, __unwrap_range_1410, __unwrap_range_167f, __unwrap_range_1786, __unwrap_range_17e2,
    __unwrap_range_2054, __unwrap_range_2072, __unwrap_range_218c, __unwrap_range_222d, __unwrap_range_23d4,
    __unwrap_range_2405, __unwrap_range_245b, __unwrap_range_2607, __unwrap_range_272d, __unwrap_range_28f7,
    __unwrap_range_290b, __unwrap_range_294a, __unwrap_range_298a, __unwrap_range_299d, __unwrap_range_29e6,
    __unwrap_range_2a62, __unwrap_range_2cba, __unwrap_range_2ced, __unwrap_range_2dfa, __unwrap_range_2fda,
    __unwrap_range_30a7, __unwrap_range_310e, __unwrap_range_3263, __unwrap_range_34ab, __unwrap_range_34d2,
    __unwrap_range_3709, __unwrap_range_3a91, __unwrap_range_3af6, __unwrap_range_3eb0, __unwrap_range_3f64,
    __unwrap_range_41f0, __unwrap_range_4457, __unwrap_range_473b, __unwrap_range_4910, __unwrap_range_495b,
    __unwrap_range_4bd4, __unwrap_range_4d1a, __unwrap_range_4dbd, __unwrap_range_4ec2, __unwrap_range_5023,
    __unwrap_range_5098, __unwrap_range_5553, __unwrap_range_5556, __unwrap_range_563f, __unwrap_range_5654,
    __unwrap_range_56ff, __unwrap_range_57f6, __unwrap_range_58f0, __unwrap_range_5914, __unwrap_range_5982,
    __unwrap_range_5c2e, __unwrap_range_5db9, __unwrap_range_5e17, __unwrap_range_5fed, __unwrap_range_60cf,
    __unwrap_range_6101, __unwrap_range_630e, __unwrap_range_642d, __unwrap_range_646b, __unwrap_range_6504,
    __unwrap_range_656d, __unwrap_range_6589, __unwrap_range_6624, __unwrap_range_6773, __unwrap_range_6a0b,
    __unwrap_range_6b14, __unwrap_range_6b14_tuple_string_ptr, __unwrap_range_6b31, __unwrap_range_6baf,
    __unwrap_range_6ea9, __unwrap_range_6f4f, __unwrap_range_725b, __unwrap_range_7283, __unwrap_range_74e2,
    __unwrap_range_75e3, __unwrap_range_767a, __unwrap_range_7795, __unwrap_range_7985, __unwrap_range_79e9,
    __unwrap_range_7a42, __unwrap_range_7f2e, __unwrap_range_839b, __unwrap_range_8464, __unwrap_range_853d,
    __unwrap_range_88dd, __unwrap_range_8940, __unwrap_range_8b04, __unwrap_range_8e4b, __unwrap_range_8ed3,
    __unwrap_range_8f45, __unwrap_range_8f92, __unwrap_range_9082, __unwrap_range_90be, __unwrap_range_931e,
    __unwrap_range_94a7, __unwrap_range_9583, __unwrap_range_95f3, __unwrap_range_96e3, __unwrap_range_99e6,
    __unwrap_range_9b10, __unwrap_range_9c33, __unwrap_range_9d94, __unwrap_range_9e83, __unwrap_range_9f7c,
    __unwrap_range_9f8a, __unwrap_range_Iterator__Iterator_, __unwrap_range_a05c, __unwrap_range_a270,
    __unwrap_range_a27b, __unwrap_range_a421, __unwrap_range_a49d, __unwrap_range_a604, __unwrap_range_a65c,
    __unwrap_range_a6c6, __unwrap_range_a7d1, __unwrap_range_a8b6, __unwrap_range_adb6, __unwrap_range_aeb4,
    __unwrap_range_af6e, __unwrap_range_afb6, __unwrap_range_b0bf, __unwrap_range_b203, __unwrap_range_b29c,
    __unwrap_range_ba6b, __unwrap_range_ba74, __unwrap_range_bad4, __unwrap_range_bc16, __unwrap_range_be21,
    __unwrap_range_be3a, __unwrap_range_be84, __unwrap_range_c093, __unwrap_range_c35b, __unwrap_range_c360,
    __unwrap_range_c509, __unwrap_range_c549, __unwrap_range_c56b, __unwrap_range_c6cf, __unwrap_range_c925,
    __unwrap_range_c998, __unwrap_range_cae4, __unwrap_range_ce4c, __unwrap_range_ce4d, __unwrap_range_ce76,
    __unwrap_range_cef3, __unwrap_range_cf4d, __unwrap_range_cfba, __unwrap_range_const_Chunk_ptr_const_Chunk_ptr,
    __unwrap_range_const_Edge_ptr_const_Edge_ptr, __unwrap_range_const_Flag_ptr_const_Flag_ptr,
    __unwrap_range_const_OpKind_ptr_7301, __unwrap_range_const_State_ptr_const_State_ptr,
    __unwrap_range_const_i16_ptr_const_i16_ptr, __unwrap_range_const_i8_ptr_const_i8_ptr, __unwrap_range_d018,
    __unwrap_range_d019, __unwrap_range_d0b8, __unwrap_range_d0fd, __unwrap_range_d16f, __unwrap_range_d386,
    __unwrap_range_d3a8, __unwrap_range_d3fb, __unwrap_range_d472, __unwrap_range_d6fd, __unwrap_range_d72c,
    __unwrap_range_db5b, __unwrap_range_ddd9, __unwrap_range_de55, __unwrap_range_de7e, __unwrap_range_df66,
    __unwrap_range_e15c, __unwrap_range_e3d5, __unwrap_range_e627, __unwrap_range_e8b5, __unwrap_range_ed12,
    __unwrap_range_eebd, __unwrap_range_ef47, __unwrap_range_f017, __unwrap_range_f067, __unwrap_range_f322,
    __unwrap_range_f595, __unwrap_range_f5c6, __unwrap_range_f688, __unwrap_range_f8b3, __unwrap_range_fac5,
    __unwrap_range_faf6, __unwrap_range_fc50, __unwrap_range_fd96, __unwrap_range_fdc0, __unwrap_range_fe4a,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr,
    __wrap_iter_GenericKind_ptr, __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_WasmOpcode_ptr,
    __wrap_iter_WasmValue_ptr, __wrap_iter_const_AddressType_ptr, __wrap_iter_const_CompileType_ptr,
    __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr, __wrap_iter_const_FieldType_ptr,
    __wrap_iter_const_FlagAndName_ptr, __wrap_iter_const_FunctionId_ptr, __wrap_iter_const_MachineType_ptr,
    __wrap_iter_const_NonTrivial_i32_ptr, __wrap_iter_const_SharedFlag_ptr, __wrap_iter_const_TrapHandlerStyle_ptr,
    __wrap_iter_const_ValType_ptr, __wrap_iter_const_WriteBarrierKind_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_const_path_ptr, __wrap_iter_raw_view_ptr, op_eq___wrap_iter_const_NonTrivial_i32_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Chunk_773b5, __Cr_allocator_Chunk_ad100, __Cr_allocator_InstantiationInfo_1058b,
    __Cr_allocator_InstantiationInfo_1c79e, __Cr_allocator_InstantiationInfo_2600a,
    __Cr_allocator_InstantiationInfo_272bc, __Cr_allocator_InstantiationInfo_2ca35,
    __Cr_allocator_InstantiationInfo_43040, __Cr_allocator_InstantiationInfo_4a470,
    __Cr_allocator_InstantiationInfo_4c001, __Cr_allocator_InstantiationInfo_4c1fc,
    __Cr_allocator_InstantiationInfo_4cebd, __Cr_allocator_InstantiationInfo_4d724,
    __Cr_allocator_InstantiationInfo_4e9d8, __Cr_allocator_InstantiationInfo_57bc6,
    __Cr_allocator_InstantiationInfo_60d85, __Cr_allocator_InstantiationInfo_6e622,
    __Cr_allocator_InstantiationInfo_6feea, __Cr_allocator_InstantiationInfo_77d43,
    __Cr_allocator_InstantiationInfo_8782a, __Cr_allocator_InstantiationInfo_9bea0,
    __Cr_allocator_InstantiationInfo_a0773, __Cr_allocator_InstantiationInfo_b09ba,
    __Cr_allocator_InstantiationInfo_b4e96, __Cr_allocator_InstantiationInfo_c0681,
    __Cr_allocator_InstantiationInfo_c19dc, __Cr_allocator_InstantiationInfo_c37ff,
    __Cr_allocator_InstantiationInfo_c462e, __Cr_allocator_InstantiationInfo_c6a93,
    __Cr_allocator_InstantiationInfo_ccda7, __Cr_allocator_InstantiationInfo_d04da,
    __Cr_allocator_InstantiationInfo_d342d, __Cr_allocator_InstantiationInfo_e6f6c,
    __Cr_allocator_InstantiationInfo_e7b66, __Cr_allocator_InstantiationInfo_f7089,
    __Cr_allocator_SharedOperator_da978, __Cr_allocator_SharedOperator_e1a16, __Cr_allocator_State_8f3d0,
    __Cr_allocator_TestCase_207b2, __Cr_allocator_TestCase_d66e8, __Cr_allocator_TestCase_db987,
    __Cr_allocator_TestCase_f53b5, __Cr_allocator_Value_56af6, __Cr_allocator_Value_e93dc,
    __Cr_allocator_shared_ptr_TestInfo_01699, __Cr_allocator_shared_ptr_TestInfo_03c28,
    __Cr_allocator_shared_ptr_TestInfo_094b5, __Cr_allocator_shared_ptr_TestInfo_0f17a,
    __Cr_allocator_shared_ptr_TestInfo_14141, __Cr_allocator_shared_ptr_TestInfo_1705b,
    __Cr_allocator_shared_ptr_TestInfo_1d3bc, __Cr_allocator_shared_ptr_TestInfo_1f10d,
    __Cr_allocator_shared_ptr_TestInfo_2511b, __Cr_allocator_shared_ptr_TestInfo_3478e,
    __Cr_allocator_shared_ptr_TestInfo_37044, __Cr_allocator_shared_ptr_TestInfo_41b81,
    __Cr_allocator_shared_ptr_TestInfo_4d600, __Cr_allocator_shared_ptr_TestInfo_57e34,
    __Cr_allocator_shared_ptr_TestInfo_584f1, __Cr_allocator_shared_ptr_TestInfo_5f218,
    __Cr_allocator_shared_ptr_TestInfo_626b4, __Cr_allocator_shared_ptr_TestInfo_69515,
    __Cr_allocator_shared_ptr_TestInfo_6a51f, __Cr_allocator_shared_ptr_TestInfo_6ce2e,
    __Cr_allocator_shared_ptr_TestInfo_77cfb, __Cr_allocator_shared_ptr_TestInfo_8ccd6,
    __Cr_allocator_shared_ptr_TestInfo_9aaa4, __Cr_allocator_shared_ptr_TestInfo_a593d,
    __Cr_allocator_shared_ptr_TestInfo_c9bd9, __Cr_allocator_shared_ptr_TestInfo_cb8e5,
    __Cr_allocator_shared_ptr_TestInfo_d9503, __Cr_allocator_shared_ptr_TestInfo_dd6b8,
    __Cr_allocator_shared_ptr_TestInfo_ded6c, __Cr_allocator_shared_ptr_TestInfo_e0e62,
    __Cr_allocator_shared_ptr_TestInfo_e90b8, __Cr_allocator_shared_ptr_TestInfo_f08de,
    __Cr_allocator_shared_ptr_TestInfo_fb6b8, allocator_0420, allocator_07af, allocator_0c54, allocator_1143,
    allocator_11ad, allocator_1975, allocator_1c93, allocator_1dbf, allocator_1f0c, allocator_2225, allocator_24fb,
    allocator_2503, allocator_2980, allocator_2981, allocator_2c53, allocator_2ed2, allocator_329d, allocator_32cd,
    allocator_356a, allocator_36b4, allocator_375c, allocator_39d9, allocator_3db1, allocator_419f, allocator_4b70,
    allocator_504b, allocator_5308, allocator_589b, allocator_63d3, allocator_6ab5, allocator_6cb4, allocator_7137,
    allocator_72b9, allocator_75ea, allocator_77ff, allocator_7c77, allocator_8197, allocator_8216, allocator_856f,
    allocator_8671, allocator_8761, allocator_894b, allocator_8ccc, allocator_ASTNode, allocator_ASTNode_ptr,
    allocator_AddOrSub128, allocator_AddressType, allocator_AllocatedOperand, allocator_Allocation,
    allocator_AnyInvocable_fn, allocator_ArchShuffle, allocator_BinaryOperation, allocator_Block,
    allocator_BlockCompletion, allocator_BoundedLoop, allocator_BoundedPartialLoop, allocator_BreakPoint,
    allocator_BreakpointValues, allocator_CompileType, allocator_ConstantOperand, allocator_CopyableAny,
    allocator_DebugSideTableEntry, allocator_DefaultExportKind, allocator_DictionaryEntry_string,
    allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8,
    allocator_DirectHandleUnchecked_HeapNumber, allocator_DirectHandleUnchecked_JSObject, allocator_DriverActionKind,
    allocator_DriverActionSpec, allocator_Edge, allocator_EdgeKind, allocator_EdgeSpec, allocator_ElementAccess,
    allocator_ElementOfImplCorpusType, allocator_Entry, allocator_FeedbackSlot, allocator_FeedbackSource,
    allocator_FieldType, allocator_FilePathAndData, allocator_Flag, allocator_FlagAndName, allocator_Float32Type,
    allocator_Float64Type, allocator_Frame, allocator_FunctionId, allocator_FuzzBinopOp,
    allocator_FuzzExtMulPairwiseTree, allocator_GenerationLimit, allocator_GenericKind, allocator_Global_Module,
    allocator_GoldenCase, allocator_Handle_FixedArray, allocator_Handle_HeapNumber, allocator_Handle_JSArray,
    allocator_Handle_String_, allocator_Handle_WasmExportedFunction, allocator_IRObject, allocator_Input,
    allocator_Inst, allocator_InternalFieldData_ptr, allocator_Isolate_ptr, allocator_LastEdgeAndCounter,
    allocator_LoadWithToInt64Extension, allocator_Local_String_, allocator_Location, allocator_LoopData,
    allocator_MachInst2, allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr,
    allocator_Matcher_Node_ptr_ref, allocator_Matcher_TryAbortResult_ref, allocator_Matcher_i32_ref,
    allocator_Matcher_string_ref, allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref,
    allocator_MemoryAccess, allocator_MicrotaskQueueTestConfig, allocator_Module, allocator_Node_ptr,
    allocator_Nullability, allocator_ObjectRequest, allocator_OldLimit, allocator_OneByteResource_ptr,
    allocator_OpKind, allocator_OverflowBinopOp, allocator_ParameterType, allocator_ParkedThread_ptr,
    allocator_PersistentMap_i32_i32, allocator_PositionTableEntry, allocator_Prefilter_ptr, allocator_PropertyDetails,
    allocator_PureOperator, allocator_RE2_ptr, allocator_RecursionGroup, allocator_Regexp_ptr, allocator_Register,
    allocator_RegisterTransfer, allocator_RuneRange, allocator_RunningThread_ptr, allocator_ScopeType,
    allocator_SegmentBase, allocator_Segment_ptr, allocator_SharedFlag, allocator_ShuffleWithZeroInput,
    allocator_SnapshotScopeId, allocator_SnapshotSourceScopeData, allocator_SnapshotSourceScopeData_ptr,
    allocator_SourceModuleSpec, allocator_Splice, allocator_StackEntry, allocator_StateTransition, allocator_StmtSpec,
    allocator_SubType, allocator_SwizzleConstants, allocator_SyntheticModuleKind, allocator_Tagged_FixedArray,
    allocator_TestCaseData, allocator_ThenSettleKind, allocator_TracedReferenceWrapper_ptr,
    allocator_TracedReference_Object, allocator_TrapHandlerStyle, allocator_TwoByteResource_ptr, allocator_ValType,
    allocator_VariableDefinition, allocator_WasmCodePointer, allocator_WasmCodeRange, allocator_WasmModuleCompiled,
    allocator_WasmModuleDecoded, allocator_WasmModuleInstantiated, allocator_WasmOpcode, allocator_WasmValue,
    allocator_Word32Type, allocator_Word64Type, allocator_WrapperKind, allocator_WriteBarrierKind,
    allocator_XMMRegister, allocator_YoungLimit, allocator_a290, allocator_a590, allocator_a669, allocator_a6e7,
    allocator_aca7, allocator_array_f32_16, allocator_array_f32_8, allocator_array_f64_8, allocator_array_i16_16,
    allocator_array_i32_4, allocator_array_i8_32, allocator_array_u16_16, allocator_array_u8_16, allocator_array_u8_32,
    allocator_array_usize_12, allocator_array_usize_4, allocator_array_usize_8, allocator_b34d, allocator_b739,
    allocator_bedc, allocator_c0b9, allocator_c7f2, allocator_cd9a, allocator_cdb2, allocator_ce71, allocator_cf61,
    allocator_cf8a, allocator_const_HeapGraphEdge_ptr, allocator_const_Operator_ptr, allocator_const_SubType_ptr,
    allocator_const_TestInfo_ptr, allocator_const_string_ptr, allocator_d288, allocator_d56d, allocator_d5ef,
    allocator_d625, allocator_d7fb, allocator_d9a9, allocator_dc00, allocator_dde4, allocator_df65, allocator_e56d,
    allocator_e7a9, allocator_eac5, allocator_ed8e, allocator_f876, allocator_faa9, allocator_list_CopyableAny,
    allocator_list_ElementOfImplCorpusType, allocator_list_i32, allocator_list_tuple_i8,
    allocator_list_tuple_string_CopyableAny, allocator_map_i32_i32, allocator_optional_ASTNode,
    allocator_pair_HeapObjectHeader_ptr_bool, allocator_pair_const_UseCounterFeature_i32,
    allocator_pair_const_i8_ptr_const_i8_ptr, allocator_pair_f64_usize, allocator_pair_fn_const_void_ptr,
    allocator_pair_string_ByteSize, allocator_pair_string_Regexp_ptr, allocator_pair_string_usize,
    allocator_pair_u32_string, allocator_pair_usize_i32, allocator_pair_vector_i32_vector_i32,
    allocator_tuple_CopyableAny, allocator_tuple_CopyableAny_CopyableAny, allocator_tuple_ElementOfImplCorpusType,
    allocator_tuple_ElementOfImplCorpusType_u8, allocator_tuple_array_i32_4, allocator_tuple_bool,
    allocator_tuple_const_i8_ptr_i32, allocator_tuple_f64, allocator_tuple_i32, allocator_tuple_i32_i32_tuple_i32,
    allocator_tuple_i32_i32_vector_u8, allocator_tuple_i32_i32_vector_u8_bool, allocator_tuple_i8,
    allocator_tuple_list_CopyableAny, allocator_tuple_list_i32_list_i32, allocator_tuple_string,
    allocator_tuple_string_CopyableAny, allocator_tuple_string_string, allocator_tuple_tuple_CopyableAny,
    allocator_tuple_u32, allocator_tuple_u8_ElementOfImplCorpusType, allocator_tuple_variant_Flag_Flag,
    allocator_tuple_vector_i32_i32, allocator_unique_ptr_CachedData, allocator_unique_ptr_ConsumeCodeCacheTask,
    allocator_unique_ptr_DeserializeThread, allocator_unique_ptr_InfiniteLooperThread,
    allocator_unique_ptr_MergeThread, allocator_unique_ptr_u32, allocator_unique_ptr_u8_array,
    allocator_variant_Flag_Flag, allocator_vector_Edge,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Chunk_c9432, __Cr_allocator_traits_allocator_InstantiationInfo_040f5,
    __Cr_allocator_traits_allocator_InstantiationInfo_06398, __Cr_allocator_traits_allocator_InstantiationInfo_0fb12,
    __Cr_allocator_traits_allocator_InstantiationInfo_1ee71, __Cr_allocator_traits_allocator_InstantiationInfo_26d92,
    __Cr_allocator_traits_allocator_InstantiationInfo_2b189, __Cr_allocator_traits_allocator_InstantiationInfo_30dd2,
    __Cr_allocator_traits_allocator_InstantiationInfo_3ec31, __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a,
    __Cr_allocator_traits_allocator_InstantiationInfo_51c2b, __Cr_allocator_traits_allocator_InstantiationInfo_579d5,
    __Cr_allocator_traits_allocator_InstantiationInfo_5a05c, __Cr_allocator_traits_allocator_InstantiationInfo_5eb46,
    __Cr_allocator_traits_allocator_InstantiationInfo_62fdd, __Cr_allocator_traits_allocator_InstantiationInfo_7491c,
    __Cr_allocator_traits_allocator_InstantiationInfo_89f48, __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e,
    __Cr_allocator_traits_allocator_InstantiationInfo_90ced, __Cr_allocator_traits_allocator_InstantiationInfo_92613,
    __Cr_allocator_traits_allocator_InstantiationInfo_a31a8, __Cr_allocator_traits_allocator_InstantiationInfo_ad493,
    __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf, __Cr_allocator_traits_allocator_InstantiationInfo_b4343,
    __Cr_allocator_traits_allocator_InstantiationInfo_b4a39, __Cr_allocator_traits_allocator_InstantiationInfo_be760,
    __Cr_allocator_traits_allocator_InstantiationInfo_cac51, __Cr_allocator_traits_allocator_InstantiationInfo_cb277,
    __Cr_allocator_traits_allocator_InstantiationInfo_def7f, __Cr_allocator_traits_allocator_InstantiationInfo_e14cb,
    __Cr_allocator_traits_allocator_InstantiationInfo_edb87, __Cr_allocator_traits_allocator_InstantiationInfo_f0682,
    __Cr_allocator_traits_allocator_InstantiationInfo_f333a, __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d,
    __Cr_allocator_traits_allocator_TestCase_02173, __Cr_allocator_traits_allocator_TestCase_768a2,
    __Cr_allocator_traits_allocator_TestCase_a5565, __Cr_allocator_traits_allocator_TestCase_b58d1,
    __Cr_allocator_traits_allocator_Value_3ba48, __Cr_allocator_traits_f702_ff702, allocator_traits_00ca,
    allocator_traits_010a, allocator_traits_03e2, allocator_traits_058e, allocator_traits_07c6, allocator_traits_08d8,
    allocator_traits_093e, allocator_traits_1ab5, allocator_traits_1aef, allocator_traits_24e9, allocator_traits_2800,
    allocator_traits_3276, allocator_traits_356e, allocator_traits_3b17, allocator_traits_40bb, allocator_traits_450d,
    allocator_traits_453f, allocator_traits_4953, allocator_traits_4b9e, allocator_traits_4dcf, allocator_traits_4df1,
    allocator_traits_6738, allocator_traits_6c13, allocator_traits_6c44, allocator_traits_6ccf, allocator_traits_7082,
    allocator_traits_74ff, allocator_traits_7765, allocator_traits_7a50, allocator_traits_7b2e, allocator_traits_7d3b,
    allocator_traits_7e6f, allocator_traits_802f, allocator_traits_867a, allocator_traits_871c, allocator_traits_89aa,
    allocator_traits_8be0, allocator_traits_8c8a, allocator_traits_8f5b, allocator_traits_911e, allocator_traits_9370,
    allocator_traits_9f84, allocator_traits_9ff2, allocator_traits_a3f5, allocator_traits_a4e9, allocator_traits_a6a0,
    allocator_traits_a6b7, allocator_traits_a7eb, allocator_traits_ae3e, allocator_traits_allocator_ASTNode,
    allocator_traits_allocator_AnyInvocable_fn, allocator_traits_allocator_Block,
    allocator_traits_allocator_BreakPoint, allocator_traits_allocator_BreakpointValues,
    allocator_traits_allocator_CopyableAny, allocator_traits_allocator_DebugSideTableEntry,
    allocator_traits_allocator_DictionaryEntry_string, allocator_traits_allocator_Entry,
    allocator_traits_allocator_FilePathAndData, allocator_traits_allocator_Frame,
    allocator_traits_allocator_Global_Module, allocator_traits_allocator_GoldenCase,
    allocator_traits_allocator_IRObject, allocator_traits_allocator_Input, allocator_traits_allocator_Matcher_Node_ptr,
    allocator_traits_allocator_Matcher_Node_ptr_ref, allocator_traits_allocator_Matcher_i32_ref,
    allocator_traits_allocator_Matcher_string_ref, allocator_traits_allocator_Matcher_u16_ref,
    allocator_traits_allocator_Matcher_u32_ref, allocator_traits_allocator_Matcher_u8_ref,
    allocator_traits_allocator_Module, allocator_traits_allocator_RecursionGroup,
    allocator_traits_allocator_SourceModuleSpec, allocator_traits_allocator_State,
    allocator_traits_allocator_StateTransition, allocator_traits_allocator_SubType,
    allocator_traits_allocator_TestCaseData, allocator_traits_allocator_TracedReference_Object,
    allocator_traits_allocator_VariableDefinition, allocator_traits_allocator_list_CopyableAny,
    allocator_traits_allocator_list_i32, allocator_traits_allocator_list_tuple_i8,
    allocator_traits_allocator_map_i32_i32, allocator_traits_allocator_optional_ASTNode,
    allocator_traits_allocator_pair_f64_usize, allocator_traits_allocator_pair_string_ByteSize,
    allocator_traits_allocator_pair_string_usize, allocator_traits_allocator_tuple_CopyableAny,
    allocator_traits_allocator_tuple_array_i32_4, allocator_traits_allocator_tuple_bool,
    allocator_traits_allocator_tuple_const_i8_ptr_i32, allocator_traits_allocator_tuple_f64,
    allocator_traits_allocator_tuple_i32, allocator_traits_allocator_tuple_i8,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_allocator_tuple_string,
    allocator_traits_allocator_tuple_string_string, allocator_traits_allocator_tuple_u32,
    allocator_traits_allocator_tuple_vector_i32_i32, allocator_traits_allocator_vector_Edge, allocator_traits_b355,
    allocator_traits_b623, allocator_traits_b670, allocator_traits_c21a, allocator_traits_c2b1, allocator_traits_c2ef,
    allocator_traits_c6ee, allocator_traits_c93b, allocator_traits_ce48, allocator_traits_d037, allocator_traits_d598,
    allocator_traits_d740, allocator_traits_d844, allocator_traits_d8e0, allocator_traits_d8ef, allocator_traits_e9ea,
    allocator_traits_ec2e, allocator_traits_ecd2, allocator_traits_f0ef, allocator_traits_f319, allocator_traits_f3f2,
    allocator_traits_f6d8, allocator_traits_f7e8, allocator_traits_f9ec, allocator_traits_fc9a, allocator_traits_fdee,
    allocator_traits_ff4b,
};
use crate::test_::unittests::copies::lib::__memory::destroy::{
    __allocator_destroy_00b0, __allocator_destroy_0621, __allocator_destroy_08f7, __allocator_destroy_0acf,
    __allocator_destroy_0ee2, __allocator_destroy_0f26, __allocator_destroy_0fd2, __allocator_destroy_12b1,
    __allocator_destroy_162c, __allocator_destroy_1b02, __allocator_destroy_1ce8, __allocator_destroy_1e8f,
    __allocator_destroy_218d, __allocator_destroy_277d, __allocator_destroy_282a, __allocator_destroy_28af,
    __allocator_destroy_28e6, __allocator_destroy_2a75, __allocator_destroy_2ae5, __allocator_destroy_2c28,
    __allocator_destroy_2fd2, __allocator_destroy_331a, __allocator_destroy_339e, __allocator_destroy_34ea,
    __allocator_destroy_3565, __allocator_destroy_39e7, __allocator_destroy_402a, __allocator_destroy_445a,
    __allocator_destroy_4561, __allocator_destroy_4717, __allocator_destroy_4752, __allocator_destroy_4b9b,
    __allocator_destroy_4c3a, __allocator_destroy_5363, __allocator_destroy_55bf, __allocator_destroy_5605,
    __allocator_destroy_5672, __allocator_destroy_567b, __allocator_destroy_56bc, __allocator_destroy_6612,
    __allocator_destroy_6746, __allocator_destroy_68fb, __allocator_destroy_69e2, __allocator_destroy_6b44,
    __allocator_destroy_6bc7, __allocator_destroy_6c68, __allocator_destroy_6cbb, __allocator_destroy_705c,
    __allocator_destroy_7377, __allocator_destroy_7424, __allocator_destroy_756c, __allocator_destroy_7661,
    __allocator_destroy_797a, __allocator_destroy_7b4e, __allocator_destroy_7d10, __allocator_destroy_7f15,
    __allocator_destroy_805c, __allocator_destroy_826d, __allocator_destroy_8423, __allocator_destroy_8f32,
    __allocator_destroy_9052, __allocator_destroy_9197, __allocator_destroy_952f, __allocator_destroy_99fb,
    __allocator_destroy_9ab6, __allocator_destroy_9e16, __allocator_destroy_a0b9, __allocator_destroy_a406,
    __allocator_destroy_a5da, __allocator_destroy_a7b0, __allocator_destroy_ab88, __allocator_destroy_abc9,
    __allocator_destroy_afe2, __allocator_destroy_allocator_Block_a3e7, __allocator_destroy_allocator_Chunk_a283,
    __allocator_destroy_allocator_Entry_33f0, __allocator_destroy_allocator_Frame_54a7,
    __allocator_destroy_allocator_Input_6796, __allocator_destroy_allocator_Module_f3a3,
    __allocator_destroy_allocator_State_0ee6, __allocator_destroy_allocator_Value_b26d, __allocator_destroy_b03f,
    __allocator_destroy_b563, __allocator_destroy_b602, __allocator_destroy_bc2f, __allocator_destroy_bd2a,
    __allocator_destroy_c0c8, __allocator_destroy_c1e8, __allocator_destroy_c459, __allocator_destroy_c466,
    __allocator_destroy_c506, __allocator_destroy_c5da, __allocator_destroy_c6fb, __allocator_destroy_c7b3,
    __allocator_destroy_c880, __allocator_destroy_cd17, __allocator_destroy_cece, __allocator_destroy_d0a5,
    __allocator_destroy_d11d, __allocator_destroy_d32b, __allocator_destroy_d584, __allocator_destroy_d70a,
    __allocator_destroy_d79f, __allocator_destroy_d95d, __allocator_destroy_da52, __allocator_destroy_db10,
    __allocator_destroy_dbab, __allocator_destroy_dd17, __allocator_destroy_de14, __allocator_destroy_e096,
    __allocator_destroy_e2c1, __allocator_destroy_e7c2, __allocator_destroy_ea80, __allocator_destroy_eae3,
    __allocator_destroy_ed87, __allocator_destroy_f256, __allocator_destroy_f48b, __allocator_destroy_f6e9,
    __allocator_destroy_fcda, __allocator_destroy_fcec, __allocator_destroy_fe3c, __allocator_destroy_ff99,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Chunk_Chunk_ptr_141_4289a, __Cr___to_address_Chunk_Chunk_ptr_141_5e8f7,
    __Cr___to_address_Entry_Entry_ptr_141_6be86, __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_03ed2,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_09f29,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_177e8,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_28f42,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_2f30f,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_35a74,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_44cb6,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_4b489,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_515ae,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_59f2f,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_5f34d,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_688ea,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_6d661,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7d10e,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7f917,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_8d44b,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_90d40,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_9c5c3,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a6556,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a804d,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b420c,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b571f,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_bfb2f,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_cc4c9,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d1577,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d5c5a,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_ddb94,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e33c5,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e54b3,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e7a0f,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fbaf1,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fd93d,
    __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fe2f9,
    __Cr___to_address_TestCase_TestCase_ptr_141_3823b, __Cr___to_address_TestCase_TestCase_ptr_141_5c81b,
    __Cr___to_address_TestCase_TestCase_ptr_141_6613e, __Cr___to_address_TestCase_TestCase_ptr_141_661b3,
    __Cr___to_address_Value_Value_ptr_141_1c6d2, __Cr___to_address_Value_Value_ptr_141_3f5e7,
    __Cr___to_address_const_void_ptr_void_ptr_ptr_141_266e5,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_10185,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1116a,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_143c4,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_160a2,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1cc16,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1d68b,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_30e39,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3c706,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3d480,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_41313,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_47e55,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4b4e5,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4bbed,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4d962,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_671d1,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_67bf3,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_70b42,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_79371,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9106f,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95748,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95b9b,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9b9fc,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a1af3,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a6bdc,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adb1a,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adf5b,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_aea81,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_afcf9,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_bc7f6,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ccec4,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_dcb7d,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ea2c2,
    __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ebd21, __to_address_15ea, __to_address_1841,
    __to_address_1a79, __to_address_1c4f, __to_address_1d37, __to_address_1d9b, __to_address_1e71, __to_address_225d,
    __to_address_2495, __to_address_25e9, __to_address_2ca4, __to_address_3b1b, __to_address_45ff, __to_address_46df,
    __to_address_4859, __to_address_48c2, __to_address_4a46, __to_address_4b13, __to_address_4ca7, __to_address_4e9b,
    __to_address_50bc, __to_address_50c8, __to_address_51f9, __to_address_5dea, __to_address_643e, __to_address_6719,
    __to_address_6c81, __to_address_73c7, __to_address_7adf, __to_address_7c26, __to_address_7c3e, __to_address_7c9e,
    __to_address_82ac, __to_address_82d3, __to_address_8743, __to_address_87f1, __to_address_8bcf, __to_address_8c6b,
    __to_address_8f10, __to_address_928f, __to_address_9387, __to_address_9434, __to_address_96c8, __to_address_9af9,
    __to_address_9c7b, __to_address_9f50, __to_address_ASTNode, __to_address_ASTNode_ptr,
    __to_address_AllocatedOperand, __to_address_Allocation, __to_address_AnyInvocable_fn, __to_address_Block,
    __to_address_BlockCompletion, __to_address_BreakPoint, __to_address_BreakpointValues, __to_address_ConstantOperand,
    __to_address_CopyableAny, __to_address_DebugSideTableEntry, __to_address_DictionaryEntry_string,
    __to_address_DictionaryEntry_vector_i32, __to_address_DictionaryEntry_vector_u16,
    __to_address_DictionaryEntry_vector_u8, __to_address_DirectHandleUnchecked_HeapNumber,
    __to_address_DirectHandleUnchecked_JSObject, __to_address_DriverActionSpec, __to_address_Edge,
    __to_address_EdgeSpec, __to_address_ElementOfImplCorpusType, __to_address_FeedbackSlot,
    __to_address_FeedbackSource, __to_address_FieldType, __to_address_FilePathAndData, __to_address_Flag,
    __to_address_Frame, __to_address_FuzzBinopOp, __to_address_Global_Module, __to_address_GoldenCase,
    __to_address_Handle_FixedArray, __to_address_Handle_HeapNumber, __to_address_Handle_JSArray,
    __to_address_Handle_WasmExportedFunction, __to_address_HeapObjectHeader_ptr, __to_address_IRObject,
    __to_address_Input, __to_address_Inst, __to_address_InternalFieldData_ptr, __to_address_Isolate_ptr,
    __to_address_Local_String_, __to_address_Location, __to_address_LoopData, __to_address_Matcher_BasicBlock_ptr_ref,
    __to_address_Matcher_Node_ptr, __to_address_Matcher_Node_ptr_ref, __to_address_Matcher_TryAbortResult_ref,
    __to_address_Matcher_i32_ref, __to_address_Matcher_string_ref, __to_address_Matcher_u16_ref,
    __to_address_Matcher_u32_ref, __to_address_Matcher_u8_ref, __to_address_Module, __to_address_Node_ptr,
    __to_address_ObjectRequest, __to_address_OneByteResource_ptr, __to_address_ParkedThread_ptr,
    __to_address_PersistentMap_i32_i32, __to_address_PositionTableEntry, __to_address_Prefilter_ptr,
    __to_address_PropertyDetails, __to_address_RE2_ptr, __to_address_RecursionGroup, __to_address_Regexp_ptr,
    __to_address_Register, __to_address_RegisterTransfer, __to_address_RuneRange, __to_address_RunningThread_ptr,
    __to_address_ScopeType, __to_address_SegmentBase, __to_address_Segment_ptr, __to_address_SnapshotScopeId,
    __to_address_SnapshotSourceScopeData, __to_address_SnapshotSourceScopeData_ptr, __to_address_SourceModuleSpec,
    __to_address_Splice, __to_address_StackEntry, __to_address_State, __to_address_StateTransition,
    __to_address_StmtSpec, __to_address_SubType, __to_address_SyntheticModuleKind, __to_address_Tagged_FixedArray,
    __to_address_TestCaseData, __to_address_TracedReferenceWrapper_ptr, __to_address_TracedReference_Object,
    __to_address_TwoByteResource_ptr, __to_address_ValType, __to_address_VariableDefinition,
    __to_address_WasmModuleCompiled, __to_address_WasmModuleDecoded, __to_address_WasmModuleInstantiated,
    __to_address_XMMRegister, __to_address_a1f4, __to_address_a7d9, __to_address_a88f, __to_address_a8fa,
    __to_address_acab, __to_address_array_i32_4, __to_address_array_u8_16, __to_address_b075, __to_address_b1c4,
    __to_address_b568, __to_address_b720, __to_address_be0f, __to_address_c1ad, __to_address_cc72,
    __to_address_const_HeapGraphEdge_ptr, __to_address_const_Operator_ptr, __to_address_const_SubType_ptr,
    __to_address_const_TestInfo_ptr, __to_address_const_string_ptr, __to_address_d6fb, __to_address_d7e9,
    __to_address_da29, __to_address_dbbd, __to_address_de57, __to_address_df81, __to_address_e2ec, __to_address_e802,
    __to_address_ec60, __to_address_eff7, __to_address_f346, __to_address_f38d, __to_address_f526, __to_address_f766,
    __to_address_f949, __to_address_fbed, __to_address_list_CopyableAny, __to_address_list_ElementOfImplCorpusType,
    __to_address_list_i32, __to_address_list_tuple_i8, __to_address_list_tuple_string_CopyableAny,
    __to_address_map_i32_i32, __to_address_optional_ASTNode, __to_address_pair_HeapObjectHeader_ptr_bool,
    __to_address_pair_const_UseCounterFeature_i32, __to_address_pair_const_i8_ptr_const_i8_ptr,
    __to_address_pair_f64_usize, __to_address_pair_fn_const_void_ptr, __to_address_pair_string_ByteSize,
    __to_address_pair_string_Regexp_ptr, __to_address_pair_string_usize, __to_address_pair_u32_string,
    __to_address_pair_usize_i32, __to_address_pair_vector_i32_vector_i32, __to_address_tuple_CopyableAny,
    __to_address_tuple_CopyableAny_CopyableAny, __to_address_tuple_ElementOfImplCorpusType,
    __to_address_tuple_ElementOfImplCorpusType_u8, __to_address_tuple_array_i32_4, __to_address_tuple_bool,
    __to_address_tuple_const_i8_ptr_i32, __to_address_tuple_f64, __to_address_tuple_i32,
    __to_address_tuple_i32_i32_tuple_i32, __to_address_tuple_i32_i32_vector_u8,
    __to_address_tuple_i32_i32_vector_u8_bool, __to_address_tuple_i8, __to_address_tuple_list_CopyableAny,
    __to_address_tuple_list_i32_list_i32, __to_address_tuple_string, __to_address_tuple_string_CopyableAny,
    __to_address_tuple_string_string, __to_address_tuple_tuple_CopyableAny, __to_address_tuple_u32,
    __to_address_tuple_u8_ElementOfImplCorpusType, __to_address_tuple_variant_Flag_Flag,
    __to_address_tuple_vector_i32_i32, __to_address_unique_ptr_CachedData,
    __to_address_unique_ptr_ConsumeCodeCacheTask, __to_address_unique_ptr_DeserializeThread,
    __to_address_unique_ptr_InfiniteLooperThread, __to_address_unique_ptr_MergeThread, __to_address_unique_ptr_u32,
    __to_address_unique_ptr_u8_array, __to_address_variant_Flag_Flag, __to_address_vector_Edge,
    __to_address_vector_string,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_TestInfo_012c5, __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b,
    __Cr_shared_ptr_TestInfo_22a01, __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7,
    __Cr_shared_ptr_TestInfo_32115, __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626,
    __Cr_shared_ptr_TestInfo_47978, __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c,
    __Cr_shared_ptr_TestInfo_58c94, __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d,
    __Cr_shared_ptr_TestInfo_8fbc1, __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa,
    __Cr_shared_ptr_TestInfo_9a36f, __Cr_shared_ptr_TestInfo_a4087, __Cr_shared_ptr_TestInfo_a4fb9,
    __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03, __Cr_shared_ptr_TestInfo_acf37,
    __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c, __Cr_shared_ptr_TestInfo_d00de,
    __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5, __Cr_shared_ptr_TestInfo_e090a,
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_i32,
    unique_ptr_u32,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
use crate::test_::unittests::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_05ebd, __Cr___exception_guard_noexceptions_Lambda_08f16,
    __Cr___exception_guard_noexceptions_Lambda_0cc20, __Cr___exception_guard_noexceptions_Lambda_0dfed,
    __Cr___exception_guard_noexceptions_Lambda_4684a, __Cr___exception_guard_noexceptions_Lambda_494f4,
    __Cr___exception_guard_noexceptions_Lambda_569b5, __Cr___exception_guard_noexceptions_Lambda_5803d,
    __Cr___exception_guard_noexceptions_Lambda_6062b, __Cr___exception_guard_noexceptions_Lambda_69f6d,
    __Cr___exception_guard_noexceptions_Lambda_77319, __Cr___exception_guard_noexceptions_Lambda_799aa,
    __Cr___exception_guard_noexceptions_Lambda_7f7d5, __Cr___exception_guard_noexceptions_Lambda_8798b,
    __Cr___exception_guard_noexceptions_Lambda_90be8, __Cr___exception_guard_noexceptions_Lambda_91e41,
    __Cr___exception_guard_noexceptions_Lambda_93a28, __Cr___exception_guard_noexceptions_Lambda_a2de2,
    __Cr___exception_guard_noexceptions_Lambda_c12a8, __Cr___exception_guard_noexceptions_Lambda_c2295,
    __Cr___exception_guard_noexceptions_Lambda_c63b4, __Cr___exception_guard_noexceptions_Lambda_cd2e4,
    __Cr___exception_guard_noexceptions_Lambda_d4246, __Cr___exception_guard_noexceptions_Lambda_dad5b,
    __Cr___exception_guard_noexceptions_Lambda_de67c, __Cr___exception_guard_noexceptions_Lambda_df39d,
    __Cr___exception_guard_noexceptions_Lambda_e0ed9, __Cr___exception_guard_noexceptions_Lambda_eeae3,
    __Cr___exception_guard_noexceptions_Lambda_f0793, __Cr___exception_guard_noexceptions_Lambda_f0dca,
    __Cr___exception_guard_noexceptions_Lambda_f8eca, __Cr___make_exception_guard_Lambda_Lambda_135_003ed,
    __Cr___make_exception_guard_Lambda_Lambda_135_0e621, __Cr___make_exception_guard_Lambda_Lambda_135_0e844,
    __Cr___make_exception_guard_Lambda_Lambda_135_15a31, __Cr___make_exception_guard_Lambda_Lambda_135_2787a,
    __Cr___make_exception_guard_Lambda_Lambda_135_33644, __Cr___make_exception_guard_Lambda_Lambda_135_34a41,
    __Cr___make_exception_guard_Lambda_Lambda_135_3ca1b, __Cr___make_exception_guard_Lambda_Lambda_135_3f1b3,
    __Cr___make_exception_guard_Lambda_Lambda_135_435f6, __Cr___make_exception_guard_Lambda_Lambda_135_52efa,
    __Cr___make_exception_guard_Lambda_Lambda_135_56b49, __Cr___make_exception_guard_Lambda_Lambda_135_6d058,
    __Cr___make_exception_guard_Lambda_Lambda_135_97273, __Cr___make_exception_guard_Lambda_Lambda_135_9c05f,
    __Cr___make_exception_guard_Lambda_Lambda_135_a1ba9, __Cr___make_exception_guard_Lambda_Lambda_135_ae94a,
    __Cr___make_exception_guard_Lambda_Lambda_135_b1969, __Cr___make_exception_guard_Lambda_Lambda_135_b43f9,
    __Cr___make_exception_guard_Lambda_Lambda_135_b9af2, __Cr___make_exception_guard_Lambda_Lambda_135_b9dbf,
    __Cr___make_exception_guard_Lambda_Lambda_135_c059c, __Cr___make_exception_guard_Lambda_Lambda_135_c19ea,
    __Cr___make_exception_guard_Lambda_Lambda_135_d3d8d, __Cr___make_exception_guard_Lambda_Lambda_135_de6e4,
    __Cr___make_exception_guard_Lambda_Lambda_135_df9ac, __Cr___make_exception_guard_Lambda_Lambda_135_ed527,
    __Cr___make_exception_guard_Lambda_Lambda_135_edd3e, __Cr___make_exception_guard_Lambda_Lambda_135_efd7a,
    __Cr___make_exception_guard_Lambda_Lambda_135_f8aed, __Cr___make_exception_guard_Lambda_Lambda_135_f9ee0,
    __exception_guard_noexceptions_0113, __exception_guard_noexceptions_0176, __exception_guard_noexceptions_0267,
    __exception_guard_noexceptions_0320, __exception_guard_noexceptions_03ea, __exception_guard_noexceptions_099a,
    __exception_guard_noexceptions_09ac, __exception_guard_noexceptions_0a6b, __exception_guard_noexceptions_0b01,
    __exception_guard_noexceptions_0d6c, __exception_guard_noexceptions_0ecb, __exception_guard_noexceptions_10db,
    __exception_guard_noexceptions_10e6, __exception_guard_noexceptions_139b, __exception_guard_noexceptions_13be,
    __exception_guard_noexceptions_1413, __exception_guard_noexceptions_1431, __exception_guard_noexceptions_15ea,
    __exception_guard_noexceptions_1739, __exception_guard_noexceptions_1873, __exception_guard_noexceptions_190e,
    __exception_guard_noexceptions_1a9e, __exception_guard_noexceptions_1adc, __exception_guard_noexceptions_1bbf,
    __exception_guard_noexceptions_1be5, __exception_guard_noexceptions_1efe, __exception_guard_noexceptions_1fd0,
    __exception_guard_noexceptions_2047, __exception_guard_noexceptions_2448, __exception_guard_noexceptions_2756,
    __exception_guard_noexceptions_27e3, __exception_guard_noexceptions_281a, __exception_guard_noexceptions_295d,
    __exception_guard_noexceptions_29fd, __exception_guard_noexceptions_2b9c, __exception_guard_noexceptions_2cc0,
    __exception_guard_noexceptions_2dac, __exception_guard_noexceptions_2dc7, __exception_guard_noexceptions_2e54,
    __exception_guard_noexceptions_301c, __exception_guard_noexceptions_3130, __exception_guard_noexceptions_33b9,
    __exception_guard_noexceptions_34f5, __exception_guard_noexceptions_36d0, __exception_guard_noexceptions_370f,
    __exception_guard_noexceptions_3775, __exception_guard_noexceptions_37a4, __exception_guard_noexceptions_3964,
    __exception_guard_noexceptions_3a3b, __exception_guard_noexceptions_3b70, __exception_guard_noexceptions_3f32,
    __exception_guard_noexceptions_3f78, __exception_guard_noexceptions_4219, __exception_guard_noexceptions_4265,
    __exception_guard_noexceptions_44ea, __exception_guard_noexceptions_450e, __exception_guard_noexceptions_451c,
    __exception_guard_noexceptions_4952, __exception_guard_noexceptions_4bfd, __exception_guard_noexceptions_4db7,
    __exception_guard_noexceptions_4f1b, __exception_guard_noexceptions_4f26, __exception_guard_noexceptions_5064,
    __exception_guard_noexceptions_51c1, __exception_guard_noexceptions_53ad, __exception_guard_noexceptions_5463,
    __exception_guard_noexceptions_56f3, __exception_guard_noexceptions_5b7d, __exception_guard_noexceptions_5fb6,
    __exception_guard_noexceptions_60b3, __exception_guard_noexceptions_611f, __exception_guard_noexceptions_61ef,
    __exception_guard_noexceptions_6237, __exception_guard_noexceptions_6343, __exception_guard_noexceptions_63c6,
    __exception_guard_noexceptions_643f, __exception_guard_noexceptions_64f9, __exception_guard_noexceptions_6621,
    __exception_guard_noexceptions_673b, __exception_guard_noexceptions_692d, __exception_guard_noexceptions_6965,
    __exception_guard_noexceptions_6b28, __exception_guard_noexceptions_6c67, __exception_guard_noexceptions_6d42,
    __exception_guard_noexceptions_6eee, __exception_guard_noexceptions_6fe8, __exception_guard_noexceptions_7006,
    __exception_guard_noexceptions_72d3, __exception_guard_noexceptions_72ef, __exception_guard_noexceptions_7563,
    __exception_guard_noexceptions_782c, __exception_guard_noexceptions_78cc, __exception_guard_noexceptions_7968,
    __exception_guard_noexceptions_79ae, __exception_guard_noexceptions_7a02, __exception_guard_noexceptions_7b8b,
    __exception_guard_noexceptions_7bc8, __exception_guard_noexceptions_7cd8, __exception_guard_noexceptions_7ffa,
    __exception_guard_noexceptions_808a, __exception_guard_noexceptions_80e0, __exception_guard_noexceptions_845b,
    __exception_guard_noexceptions_84bd, __exception_guard_noexceptions_87f3, __exception_guard_noexceptions_893d,
    __exception_guard_noexceptions_89ac, __exception_guard_noexceptions_8abd, __exception_guard_noexceptions_8d8b,
    __exception_guard_noexceptions_8e91, __exception_guard_noexceptions_90d6, __exception_guard_noexceptions_93a5,
    __exception_guard_noexceptions_9b39, __exception_guard_noexceptions_9b6b, __exception_guard_noexceptions_9bdb,
    __exception_guard_noexceptions_9e48, __exception_guard_noexceptions_9e78, __exception_guard_noexceptions_9ec0,
    __exception_guard_noexceptions_a00a, __exception_guard_noexceptions_a175, __exception_guard_noexceptions_a4cd,
    __exception_guard_noexceptions_a4fe, __exception_guard_noexceptions_a5e5, __exception_guard_noexceptions_a6a4,
    __exception_guard_noexceptions_a6c4, __exception_guard_noexceptions_a7f8, __exception_guard_noexceptions_ac9a,
    __exception_guard_noexceptions_ae02, __exception_guard_noexceptions_af5c, __exception_guard_noexceptions_afbd,
    __exception_guard_noexceptions_b21e, __exception_guard_noexceptions_b3c6, __exception_guard_noexceptions_b3f8,
    __exception_guard_noexceptions_b55d, __exception_guard_noexceptions_b5f1, __exception_guard_noexceptions_b7d2,
    __exception_guard_noexceptions_b929, __exception_guard_noexceptions_bc31, __exception_guard_noexceptions_bd33,
    __exception_guard_noexceptions_be10, __exception_guard_noexceptions_bf26, __exception_guard_noexceptions_bf52,
    __exception_guard_noexceptions_c777, __exception_guard_noexceptions_c7cb, __exception_guard_noexceptions_ca45,
    __exception_guard_noexceptions_ca4b, __exception_guard_noexceptions_ce6b, __exception_guard_noexceptions_cfef,
    __exception_guard_noexceptions_d5cf, __exception_guard_noexceptions_d830, __exception_guard_noexceptions_dbf2,
    __exception_guard_noexceptions_df5d, __exception_guard_noexceptions_e289, __exception_guard_noexceptions_e56d,
    __exception_guard_noexceptions_e5c2, __exception_guard_noexceptions_e5c5, __exception_guard_noexceptions_e7a9,
    __exception_guard_noexceptions_e884, __exception_guard_noexceptions_e8eb, __exception_guard_noexceptions_ea48,
    __exception_guard_noexceptions_ed18, __exception_guard_noexceptions_ef10, __exception_guard_noexceptions_f075,
    __exception_guard_noexceptions_f11e, __exception_guard_noexceptions_f21d, __exception_guard_noexceptions_f57b,
    __exception_guard_noexceptions_f5df, __exception_guard_noexceptions_f785, __exception_guard_noexceptions_f7f6,
    __exception_guard_noexceptions_f888, __exception_guard_noexceptions_f950, __exception_guard_noexceptions_f9c2,
    __exception_guard_noexceptions_fa26, __exception_guard_noexceptions_fae8, __exception_guard_noexceptions_fe1c,
    __make_exception_guard_00ad, __make_exception_guard_02ef, __make_exception_guard_061b, __make_exception_guard_0a0c,
    __make_exception_guard_0a78, __make_exception_guard_0d17, __make_exception_guard_0dc1, __make_exception_guard_0e23,
    __make_exception_guard_0f72, __make_exception_guard_0f82, __make_exception_guard_0fc8, __make_exception_guard_1028,
    __make_exception_guard_1547, __make_exception_guard_1687, __make_exception_guard_1877, __make_exception_guard_19a0,
    __make_exception_guard_1a9c, __make_exception_guard_1bb5, __make_exception_guard_1c3e, __make_exception_guard_22c8,
    __make_exception_guard_24de, __make_exception_guard_255b, __make_exception_guard_2668, __make_exception_guard_2728,
    __make_exception_guard_2b35, __make_exception_guard_2d57, __make_exception_guard_2ecb, __make_exception_guard_2f23,
    __make_exception_guard_2f26, __make_exception_guard_2f5b, __make_exception_guard_30df, __make_exception_guard_325b,
    __make_exception_guard_3301, __make_exception_guard_3678, __make_exception_guard_3a55, __make_exception_guard_3d63,
    __make_exception_guard_3df6, __make_exception_guard_3ec1, __make_exception_guard_3f9d, __make_exception_guard_3ff2,
    __make_exception_guard_4006, __make_exception_guard_42a6, __make_exception_guard_43de, __make_exception_guard_4428,
    __make_exception_guard_4436, __make_exception_guard_44f9, __make_exception_guard_4664, __make_exception_guard_46e4,
    __make_exception_guard_474c, __make_exception_guard_47c0, __make_exception_guard_4bc1, __make_exception_guard_4e0d,
    __make_exception_guard_50f7, __make_exception_guard_5130, __make_exception_guard_5144, __make_exception_guard_52cc,
    __make_exception_guard_5447, __make_exception_guard_579a, __make_exception_guard_57c6, __make_exception_guard_5c6c,
    __make_exception_guard_5da2, __make_exception_guard_5e17, __make_exception_guard_6748, __make_exception_guard_6757,
    __make_exception_guard_686d, __make_exception_guard_6ad1, __make_exception_guard_6d51, __make_exception_guard_723c,
    __make_exception_guard_731e, __make_exception_guard_735d, __make_exception_guard_7423, __make_exception_guard_75a1,
    __make_exception_guard_75eb, __make_exception_guard_768a, __make_exception_guard_7734, __make_exception_guard_77f0,
    __make_exception_guard_7812, __make_exception_guard_78eb, __make_exception_guard_790e, __make_exception_guard_8014,
    __make_exception_guard_845b, __make_exception_guard_84ef, __make_exception_guard_857d, __make_exception_guard_86bf,
    __make_exception_guard_8798, __make_exception_guard_8ad9, __make_exception_guard_8c85, __make_exception_guard_8c91,
    __make_exception_guard_8d3e, __make_exception_guard_93f1, __make_exception_guard_94be, __make_exception_guard_9566,
    __make_exception_guard_958a, __make_exception_guard_95a8, __make_exception_guard_96bd, __make_exception_guard_96fa,
    __make_exception_guard_9842, __make_exception_guard_98fd, __make_exception_guard_9962, __make_exception_guard_99c7,
    __make_exception_guard_9a0b, __make_exception_guard_9a16, __make_exception_guard_9a8d, __make_exception_guard_9dc6,
    __make_exception_guard_9e12, __make_exception_guard_9e6e, __make_exception_guard_a383, __make_exception_guard_a46b,
    __make_exception_guard_a534, __make_exception_guard_a795, __make_exception_guard_ac04, __make_exception_guard_ad44,
    __make_exception_guard_ad66, __make_exception_guard_b03c, __make_exception_guard_b0d9, __make_exception_guard_b3af,
    __make_exception_guard_b43a, __make_exception_guard_b82d, __make_exception_guard_b8bd, __make_exception_guard_b9ac,
    __make_exception_guard_beae, __make_exception_guard_c02b, __make_exception_guard_c227, __make_exception_guard_c252,
    __make_exception_guard_c4a8, __make_exception_guard_c4c1, __make_exception_guard_c556, __make_exception_guard_c643,
    __make_exception_guard_c740, __make_exception_guard_cb58, __make_exception_guard_cc61, __make_exception_guard_cc6c,
    __make_exception_guard_ccbf, __make_exception_guard_ccdb, __make_exception_guard_cdb1, __make_exception_guard_cea7,
    __make_exception_guard_d095, __make_exception_guard_d0b1, __make_exception_guard_d169, __make_exception_guard_d24a,
    __make_exception_guard_d340, __make_exception_guard_d391, __make_exception_guard_d863, __make_exception_guard_d8db,
    __make_exception_guard_d914, __make_exception_guard_d9eb, __make_exception_guard_da1b, __make_exception_guard_da67,
    __make_exception_guard_daff, __make_exception_guard_de1a, __make_exception_guard_df89, __make_exception_guard_e02e,
    __make_exception_guard_e337, __make_exception_guard_e36c, __make_exception_guard_e46f, __make_exception_guard_e52b,
    __make_exception_guard_e536, __make_exception_guard_e67f, __make_exception_guard_e744, __make_exception_guard_ed08,
    __make_exception_guard_ed62, __make_exception_guard_ef4e, __make_exception_guard_eff8, __make_exception_guard_f319,
    __make_exception_guard_f3a8, __make_exception_guard_f3d8, __make_exception_guard_f760, __make_exception_guard_f8dc,
    __make_exception_guard_f9dd, __make_exception_guard_fa0c, __make_exception_guard_fb8f, __make_exception_guard_fbb4,
    __make_exception_guard_fd24, __make_exception_guard_fdcc,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_3bd7, pair_HeapObjectHeader_ptr_bool, pair_LocationOperand_LocationOperand, pair_const_UseCounterFeature_i32,
    pair_f64_usize, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_Regexp_ptr,
    pair_u32_string, pair_vector_i32_vector_i32,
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
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_13617, container_internal_op_ne_iterator_ref_iterator_ref_2b836,
    container_internal_op_ne_iterator_ref_iterator_ref_8989f, container_internal_op_ne_iterator_ref_iterator_ref_89a4f,
    container_internal_op_ne_iterator_ref_iterator_ref_93539, container_internal_op_ne_iterator_ref_iterator_ref_9c171,
    container_internal_op_ne_iterator_ref_iterator_ref_ed889, raw_hash_set_2a54_iterator, raw_hash_set_939e_iterator,
    raw_hash_set_9456_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
    raw_hash_set_ea0c_iterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_f37d,
    Matcher_i32_ref, Matcher_u16_ref, Matcher_u32_ref, Matcher_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, ParameterizedTestSuiteInfo_35d5_InstantiationInfo, ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo, ParameterizedTestSuiteInfo_86e2_InstantiationInfo, ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ParameterizedTestSuiteInfo_9090_InstantiationInfo, ParameterizedTestSuiteInfo_9591_InstantiationInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo, ParameterizedTestSuiteInfo_a031_InstantiationInfo, ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, ParameterizedTestSuiteInfo_cc61_InstantiationInfo, ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, ParameterizedTestSuiteInfo_e22d_InstantiationInfo, ParameterizedTestSuiteInfo_e542_InstantiationInfo,
ParameterizedTestSuiteInfo_ee71_InstantiationInfo, ParameterizedTestSuiteInfo_f291_InstantiationInfo};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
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
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherDescriberInterface, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};

impl __always_false {
    #[inline]
    pub unsafe fn call_unique_ptr_i32_ptr_ref(self, p1: *mut *mut unique_ptr_i32) -> bool { false }

    #[inline]
    pub unsafe fn call_2efe(self, p1: *mut *mut ImplicitLifetimeNonTrivialConstructor) -> bool { false }

    #[inline]
    pub unsafe fn call_NonTrivial_i32_ptr_ref(self, p1: *mut *mut NonTrivial_i32) -> bool { false }

    #[inline]
    pub unsafe fn call_2dcb(self, p1: *mut *mut DirectHandleUnchecked_HeapNumber) -> bool { false }

    #[inline]
    pub unsafe fn call_Float32_ptr_ref(self, p1: *mut *mut Float32) -> bool { false }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_38ff2(
        self,
        p1: *mut *mut *mut KnaMap_i32_i32_4_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_74067(
        self,
        p1: *mut *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_2a251(
        self,
        p1: *mut *mut *mut KnaMap_i32_i32_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_f45d0(
        self,
        p1: *mut *mut *mut KnaMap_i32_i32_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_a9f27(
        self,
        p1: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_8019b(
        self,
        p1: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_23fba(
        self,
        p1: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_ed46d(
        self,
        p1: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_adcde(
        self,
        p1: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn __Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_4cf2f(
        self,
        p1: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn call_GenericKind_ptr_ref(self, p1: *mut *mut GenericKind) -> bool { false }
}

#[inline]
pub unsafe fn __uninitialized_copy_i32_i32_ptr_1574(
    mut __ifirst: *mut i32,
    __ilast: *mut i32,
    mut __ofirst: *mut i32,
    __stop_copying: __always_false,
) -> __in_out_result_i32_ptr_i32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_df39d);
    __Cr___make_exception_guard_Lambda_Lambda_135_56b49(
        &raw mut guard,
        __uninitialized_copy_i32_i32_ptr_1574_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_i32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst);
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_df39d::__complete(&raw mut guard);
    __in_out_result_i32_ptr_i32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_i32_6b19(
    mut __ifirst: __wrap_iter_const_i32_ptr,
    __ilast: __wrap_iter_const_i32_ptr,
    mut __ofirst: *mut i32,
    __stop_copying: __always_false,
) -> __in_out_result_e89a {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f0793);
    __Cr___make_exception_guard_Lambda_Lambda_135_0e844(
        &raw mut guard,
        __uninitialized_copy_i32_6b19_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !op_eq___wrap_iter_const_i32_ptr_ref(__ifirst, __ilast) && !__stop_copying.call_i32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *__ifirst.op_deref());
        __wrap_iter_const_i32_ptr::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f0793::__complete(&raw mut guard);
    __in_out_result_e89a { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_NonTrivial_i32_53ae(
    mut __ifirst: __wrap_iter_const_NonTrivial_i32_ptr,
    __ilast: __wrap_iter_const_NonTrivial_i32_ptr,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_copying: __always_false,
) -> __in_out_result_5f26 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_e0ed9);
    __Cr___make_exception_guard_Lambda_Lambda_135_2787a(
        &raw mut guard,
        __uninitialized_copy_NonTrivial_i32_53ae_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while !op_eq___wrap_iter_const_NonTrivial_i32_ptr_ref(__ifirst, __ilast)
        && !__stop_copying.call_NonTrivial_i32_ptr_ref(&raw mut idx)
    {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__ifirst.op_deref()));
        __wrap_iter_const_NonTrivial_i32_ptr::op_inc(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_e0ed9::__complete(&raw mut guard);
    __in_out_result_5f26 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_NonTrivial_i32_cb05(
    mut __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_copying: __always_false,
) -> __in_out_result_551b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f0dca);
    __Cr___make_exception_guard_Lambda_Lambda_135_d3d8d(
        &raw mut guard,
        __uninitialized_copy_NonTrivial_i32_cb05_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_copying.call_NonTrivial_i32_ptr_ref(&raw mut idx) {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__ifirst));
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f0dca::__complete(&raw mut guard);
    __in_out_result_551b { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_NonTrivial_i32_cb05_Lambda {
    pub __ofirst: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_NonTrivial_i32_53ae_Lambda {
    pub __ofirst: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_i32_i32_ptr_1574_Lambda {
    pub __ofirst: *mut *mut i32,
    pub __idx: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_copy_i32_6b19_Lambda {
    pub __ofirst: *mut *mut i32,
    pub __idx: *mut *mut i32,
}

pub unsafe fn uninitialized_copy_i32_ptr_i32_ptr(
    __ifirst: *mut i32,
    __ilast: *mut i32,
    __ofirst: *mut i32,
) -> *mut i32 {
    let result = __uninitialized_copy_i32_i32_ptr_1574(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_90f7(
    __ifirst: __wrap_iter_const_i32_ptr,
    __ilast: __wrap_iter_const_i32_ptr,
    __ofirst: *mut i32,
) -> *mut i32 {
    let result = __uninitialized_copy_i32_6b19(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_d539(
    __ifirst: __wrap_iter_const_NonTrivial_i32_ptr,
    __ilast: __wrap_iter_const_NonTrivial_i32_ptr,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let result = __uninitialized_copy_NonTrivial_i32_53ae(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_c1fb(
    __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let result = __uninitialized_copy_NonTrivial_i32_cb05(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

#[inline]
pub unsafe fn __uninitialized_fill_NonTrivial_i32_d4ce(
    mut __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __x: *const NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_a2de2);
    __Cr___make_exception_guard_Lambda_Lambda_135_c19ea(
        &raw mut guard,
        __uninitialized_fill_NonTrivial_i32_d4ce_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__x));
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_a2de2::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_fill_NonTrivial_i32_d4ce_Lambda {
    pub __first: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[inline]
pub unsafe fn uninitialized_fill_2e3e(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __x: *const NonTrivial_i32,
) {
    __uninitialized_fill_NonTrivial_i32_d4ce(__first, __last, __x);
}

#[inline]
pub unsafe fn __deref_move_const_u32_ptr(__it: *const u32) -> *const u32 { __it }

#[inline]
pub unsafe fn __deref_move_const_usize_ptr(__it: *const usize) -> *const usize { __it }

#[inline]
pub unsafe fn __deref_move_const_NonTrivial_i32_ptr(__it: *const NonTrivial_i32) -> *const NonTrivial_i32 { __it }

#[inline]
pub unsafe fn __deref_move_const_Float32_ptr(__it: *const Float32) -> *const Float32 { __it }

#[inline]
pub unsafe fn __deref_move_const_RegisterRepresentation_ptr(
    __it: *const RegisterRepresentation,
) -> *const RegisterRepresentation {
    __it
}

#[inline]
pub unsafe fn __deref_move_unique_ptr_i32_ptr(__it: *mut unique_ptr_i32) -> *mut unique_ptr_i32 { __it }

#[inline]
pub unsafe fn __deref_move_e20b(
    __it: *mut ImplicitLifetimeNonTrivialConstructor,
) -> *mut ImplicitLifetimeNonTrivialConstructor {
    __it
}

#[inline]
pub unsafe fn __deref_move_NonTrivial_i32_ptr(__it: *mut NonTrivial_i32) -> *mut NonTrivial_i32 { __it }

#[inline]
pub unsafe fn __deref_move_24e6(__it: *mut DirectHandleUnchecked_HeapNumber) -> *mut DirectHandleUnchecked_HeapNumber {
    __it
}

#[inline]
pub unsafe fn __deref_move_Float32_ptr(__it: *mut Float32) -> *mut Float32 { __it }

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_f57a4(
    __it: *mut *mut KnaMap_i32_i32_4_LeafNode,
) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_5b75a(
    __it: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_a8679(
    __it: *mut *mut KnaMap_i32_i32_LeafNode,
) -> *mut *mut KnaMap_i32_i32_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_40357(
    __it: *mut *mut KnaMap_i32_i32_TreeNodeBase,
) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_50895(
    __it: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_e8dd6(
    __it: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_692a1(
    __it: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_b28e6(
    __it: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_1760a(
    __it: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
    __it
}

#[inline]
pub unsafe fn __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_a7bab(
    __it: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
    __it
}

#[inline]
pub unsafe fn __deref_move_GenericKind_ptr(__it: *mut GenericKind) -> *mut GenericKind { __it }

#[inline]
pub unsafe fn __uninitialized_default_construct_eed9(
    mut __first: *mut ImplicitLifetimeNonTrivialConstructor,
    __last: *mut ImplicitLifetimeNonTrivialConstructor,
) -> *mut ImplicitLifetimeNonTrivialConstructor {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_77319);
    __Cr___make_exception_guard_Lambda_Lambda_135_9c05f(
        &raw mut guard,
        __uninitialized_default_construct_eed9_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, ImplicitLifetimeNonTrivialConstructor::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_77319::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_NonTrivial_i32_b774(
    mut __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_6062b);
    __Cr___make_exception_guard_Lambda_Lambda_135_de6e4(
        &raw mut guard,
        __uninitialized_default_construct_NonTrivial_i32_b774_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, NonTrivial_i32::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_6062b::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_eed9_Lambda {
    pub __first: *mut *mut ImplicitLifetimeNonTrivialConstructor,
    pub __idx: *mut *mut ImplicitLifetimeNonTrivialConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_default_construct_NonTrivial_i32_b774_Lambda {
    pub __first: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[inline]
pub unsafe fn uninitialized_default_construct_9030(
    __first: *mut ImplicitLifetimeNonTrivialConstructor,
    __last: *mut ImplicitLifetimeNonTrivialConstructor,
) {
    __uninitialized_default_construct_eed9(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_NonTrivial_i32_ptr(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
) {
    __uninitialized_default_construct_NonTrivial_i32_b774(__first, __last);
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_7cb98(
    mut __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    mut __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0cc20);
    __Cr___make_exception_guard_Lambda_Lambda_135_6d058(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_85c6d {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0cc20::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_55a16(
    mut __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    mut __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_0dfed);
    __Cr___make_exception_guard_Lambda_Lambda_135_ed527(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_45892 {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_0dfed::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_b8d66(
    mut __first: *mut ValueNumberingReducer_c194_Entry,
    mut __n: usize,
) -> *mut ValueNumberingReducer_c194_Entry {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c12a8);
    __Cr___make_exception_guard_Lambda_Lambda_135_3ca1b(
        &raw mut guard,
        __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_76d9c {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        rt::new_at(idx, ValueNumberingReducer_c194_Entry::new());
        idx = idx.add(1);
        __n = __n.wrapping_sub(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c12a8::__complete(&raw mut guard);
    idx
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_45892 {
    pub __first: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    pub __idx: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_76d9c {
    pub __first: *mut *mut ValueNumberingReducer_c194_Entry,
    pub __idx: *mut *mut ValueNumberingReducer_c194_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Lambda_222_85c6d {
    pub __first: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    pub __idx: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_41a2d(
    __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_7cb98(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_3a592(
    __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    __n: usize,
) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_55a16(__first, __n)
}

#[inline]
pub unsafe fn __Cr_uninitialized_value_construct_n_Entry_ptr_usize_Entry_ptr_usize_232_d6d03(
    __first: *mut ValueNumberingReducer_c194_Entry,
    __n: usize,
) -> *mut ValueNumberingReducer_c194_Entry {
    __Cr___uninitialized_value_construct_n_Entry_Entry_ptr_usize_Entry_ptr_usize_220_b8d66(__first, __n)
}

#[inline]
pub unsafe fn __uninitialized_move_unique_ptr_i32_d71b(
    mut __ifirst: *mut unique_ptr_i32,
    __ilast: *mut unique_ptr_i32,
    mut __ofirst: *mut unique_ptr_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_b6d6_Lambda,
) -> __in_out_result_e275 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_91e41);
    __Cr___make_exception_guard_Lambda_Lambda_135_df9ac(
        &raw mut guard,
        __uninitialized_move_unique_ptr_i32_d71b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_unique_ptr_i32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            unique_ptr_i32::new(uninitialized_move_b6d6_Lambda::call_unique_ptr_i32_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            )),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_91e41::__complete(&raw mut guard);
    __in_out_result_e275 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_u32_738e(
    mut __ifirst: *const u32,
    __ilast: *const u32,
    mut __ofirst: *mut u32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_u32_ptr_u32_ptr_Lambda,
) -> __in_out_result_const_u32_ptr_u32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_494f4);
    __Cr___make_exception_guard_Lambda_Lambda_135_3f1b3(
        &raw mut guard,
        __uninitialized_move_u32_738e_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_u32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_u32_ptr_u32_ptr_Lambda::call_u32_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_494f4::__complete(&raw mut guard);
    __in_out_result_const_u32_ptr_u32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_usize_a5cf(
    mut __ifirst: *const usize,
    __ilast: *const usize,
    mut __ofirst: *mut usize,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_usize_ptr_usize_ptr_Lambda,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f8eca);
    __Cr___make_exception_guard_Lambda_Lambda_135_34a41(
        &raw mut guard,
        __uninitialized_move_usize_a5cf_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_usize_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_usize_ptr_usize_ptr_Lambda::call_usize_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f8eca::__complete(&raw mut guard);
    __in_out_result_const_usize_ptr_usize_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_86ef(
    mut __ifirst: *mut ImplicitLifetimeNonTrivialConstructor,
    __ilast: *mut ImplicitLifetimeNonTrivialConstructor,
    mut __ofirst: *mut ImplicitLifetimeNonTrivialConstructor,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_dde2_Lambda,
) -> __in_out_result_cd9a {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_90be8);
    __Cr___make_exception_guard_Lambda_Lambda_135_435f6(
        &raw mut guard,
        __uninitialized_move_86ef_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_2efe(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_dde2_Lambda::call_50f9(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_90be8::__complete(&raw mut guard);
    __in_out_result_cd9a { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_NonTrivial_i32_573f(
    mut __ifirst: *const NonTrivial_i32,
    __ilast: *const NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_0e3d_Lambda,
) -> __in_out_result_df58 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_dad5b);
    __Cr___make_exception_guard_Lambda_Lambda_135_97273(
        &raw mut guard,
        __uninitialized_move_NonTrivial_i32_573f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_NonTrivial_i32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(
                uninitialized_move_0e3d_Lambda::call_NonTrivial_i32_ptr_ref(&raw const __iter_move, __ifirst),
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_dad5b::__complete(&raw mut guard);
    __in_out_result_df58 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_NonTrivial_i32_c92f(
    mut __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f2a0_Lambda,
) -> __in_out_result_551b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c63b4);
    __Cr___make_exception_guard_Lambda_Lambda_135_efd7a(
        &raw mut guard,
        __uninitialized_move_NonTrivial_i32_c92f_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_NonTrivial_i32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(
                uninitialized_move_f2a0_Lambda::call_NonTrivial_i32_ptr_ref(&raw const __iter_move, __ifirst),
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c63b4::__complete(&raw mut guard);
    __in_out_result_551b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_c845(
    mut __ifirst: *mut DirectHandleUnchecked_HeapNumber,
    __ilast: *mut DirectHandleUnchecked_HeapNumber,
    mut __ofirst: *mut DirectHandleUnchecked_HeapNumber,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_f542_Lambda,
) -> __in_out_result_dff9 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8798b);
    __Cr___make_exception_guard_Lambda_Lambda_135_003ed(
        &raw mut guard,
        __uninitialized_move_c845_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_2dcb(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_f542_Lambda::call_54e5(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_8798b::__complete(&raw mut guard);
    __in_out_result_dff9 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Float32_c063(
    mut __ifirst: *const Float32,
    __ilast: *const Float32,
    mut __ofirst: *mut Float32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_const_Float32_ptr_Float32_ptr_Lambda,
) -> __in_out_result_const_Float32_ptr_Float32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5803d);
    __Cr___make_exception_guard_Lambda_Lambda_135_0e621(
        &raw mut guard,
        __uninitialized_move_Float32_c063_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Float32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_const_Float32_ptr_Float32_ptr_Lambda::call_Float32_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5803d::__complete(&raw mut guard);
    __in_out_result_const_Float32_ptr_Float32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_Float32_e9cc(
    mut __ifirst: *mut Float32,
    __ilast: *mut Float32,
    mut __ofirst: *mut Float32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Float32_ptr_Float32_ptr_Lambda,
) -> __in_out_result_Float32_ptr_Float32_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_799aa);
    __Cr___make_exception_guard_Lambda_Lambda_135_a1ba9(
        &raw mut guard,
        __uninitialized_move_Float32_e9cc_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_Float32_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_Float32_ptr_Float32_ptr_Lambda::call_Float32_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_799aa::__complete(&raw mut guard);
    __in_out_result_Float32_ptr_Float32_ptr { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_a2a8(
    mut __ifirst: *const RegisterRepresentation,
    __ilast: *const RegisterRepresentation,
    mut __ofirst: *mut RegisterRepresentation,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_3200_Lambda,
) -> __in_out_result_35e1 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_eeae3);
    __Cr___make_exception_guard_Lambda_Lambda_135_b9dbf(
        &raw mut guard,
        __uninitialized_move_a2a8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_RegisterRepresentation_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_3200_Lambda::call_RegisterRepresentation_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_eeae3::__complete(&raw mut guard);
    __in_out_result_35e1 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_2e87(
    mut __ifirst: *mut *mut KnaMap_i32_i32_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_i32_4_LeafNode,
    mut __ofirst: *mut *mut KnaMap_i32_i32_4_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_cb5e_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_5aa3 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c2295);
    __Cr___make_exception_guard_Lambda_Lambda_135_33644(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_2e87_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_38ff2(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_cb5e_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c2295::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_5aa3 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_f9be(
    mut __ifirst: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_a745_Lambda,
) -> __in_out_result_d324 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_69f6d);
    __Cr___make_exception_guard_Lambda_Lambda_135_ae94a(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_f9be_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_74067(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_a745_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_69f6d::__complete(&raw mut guard);
    __in_out_result_d324 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_7439(
    mut __ifirst: *mut *mut KnaMap_i32_i32_LeafNode,
    __ilast: *mut *mut KnaMap_i32_i32_LeafNode,
    mut __ofirst: *mut *mut KnaMap_i32_i32_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_e8e4 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_93a28);
    __Cr___make_exception_guard_Lambda_Lambda_135_b1969(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_7439_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_2a251(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_93a28::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_e8e4 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_101b(
    mut __ifirst: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_63e8_Lambda,
) -> __in_out_result_4e23 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_05ebd);
    __Cr___make_exception_guard_Lambda_Lambda_135_b9af2(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_101b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_f45d0(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_63e8_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_05ebd::__complete(&raw mut guard);
    __in_out_result_4e23 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_be0b(
    mut __ifirst: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    mut __ofirst: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_b716_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_0c29 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_de67c);
    __Cr___make_exception_guard_Lambda_Lambda_135_b43f9(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_be0b_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_a9f27(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_b716_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_de67c::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_0c29 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_a093(
    mut __ifirst: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_a98b_Lambda,
) -> __in_out_result_8bcc {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_7f7d5);
    __Cr___make_exception_guard_Lambda_Lambda_135_15a31(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_a093_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_8019b(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_a98b_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_7f7d5::__complete(&raw mut guard);
    __in_out_result_8bcc { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_dc90(
    mut __ifirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    mut __ofirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_0642_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_da6b {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4684a);
    __Cr___make_exception_guard_Lambda_Lambda_135_f9ee0(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_dc90_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_23fba(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_0642_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4684a::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_da6b { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_31c4(
    mut __ifirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_3812_Lambda,
) -> __in_out_result_4008 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_cd2e4);
    __Cr___make_exception_guard_Lambda_Lambda_135_c059c(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_31c4_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_ed46d(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_3812_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_cd2e4::__complete(&raw mut guard);
    __in_out_result_4008 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_LeafNode_ptr_7036(
    mut __ifirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    __ilast: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    mut __ofirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_LeafNode_ptr_ptr_b98c_Lambda,
) -> __in_out_result_LeafNode_ptr_ptr_a3d3 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_d4246);
    __Cr___make_exception_guard_Lambda_Lambda_135_f8aed(
        &raw mut guard,
        __uninitialized_move_LeafNode_ptr_7036_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_LeafNode_ptr_ptr_ref_LeafNode_ptr_ptr_ref_const_49_adcde(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_LeafNode_ptr_ptr_b98c_Lambda::call_LeafNode_ptr_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_d4246::__complete(&raw mut guard);
    __in_out_result_LeafNode_ptr_ptr_a3d3 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TreeNodeBase_ptr_b52d(
    mut __ifirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    mut __ofirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_c5cb_Lambda,
) -> __in_out_result_6658 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_569b5);
    __Cr___make_exception_guard_Lambda_Lambda_135_52efa(
        &raw mut guard,
        __uninitialized_move_TreeNodeBase_ptr_b52d_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast
        && !__stop_moving.__Cr_call_TreeNodeBase_ptr_ptr_ref_TreeNodeBase_ptr_ptr_ref_const_49_4cf2f(&raw mut idx)
    {
        rt::new_at(
            idx,
            *uninitialized_move_c5cb_Lambda::call_TreeNodeBase_ptr_ptr_ref(&raw const __iter_move, __ifirst),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_569b5::__complete(&raw mut guard);
    __in_out_result_6658 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_GenericKind_6bd8(
    mut __ifirst: *mut GenericKind,
    __ilast: *mut GenericKind,
    mut __ofirst: *mut GenericKind,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_GenericKind_ptr_GenericKind_ptr_Lambda,
) -> __in_out_result_GenericKind_ptr_GenericKind_ptr {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_08f16);
    __Cr___make_exception_guard_Lambda_Lambda_135_edd3e(
        &raw mut guard,
        __uninitialized_move_GenericKind_6bd8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_GenericKind_ptr_ref(&raw mut idx) {
        rt::new_at(
            idx,
            *uninitialized_move_GenericKind_ptr_GenericKind_ptr_Lambda::call_GenericKind_ptr_ref(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_08f16::__complete(&raw mut guard);
    __in_out_result_GenericKind_ptr_GenericKind_ptr { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Float32_e9cc_Lambda {
    pub __ofirst: *mut *mut Float32,
    pub __idx: *mut *mut Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_Float32_c063_Lambda {
    pub __ofirst: *mut *mut Float32,
    pub __idx: *mut *mut Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_a2a8_Lambda {
    pub __ofirst: *mut *mut RegisterRepresentation,
    pub __idx: *mut *mut RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_86ef_Lambda {
    pub __ofirst: *mut *mut ImplicitLifetimeNonTrivialConstructor,
    pub __idx: *mut *mut ImplicitLifetimeNonTrivialConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_NonTrivial_i32_573f_Lambda {
    pub __ofirst: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_NonTrivial_i32_c92f_Lambda {
    pub __ofirst: *mut *mut NonTrivial_i32,
    pub __idx: *mut *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_GenericKind_6bd8_Lambda {
    pub __ofirst: *mut *mut GenericKind,
    pub __idx: *mut *mut GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_c845_Lambda {
    pub __ofirst: *mut *mut DirectHandleUnchecked_HeapNumber,
    pub __idx: *mut *mut DirectHandleUnchecked_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_unique_ptr_i32_d71b_Lambda {
    pub __ofirst: *mut *mut unique_ptr_i32,
    pub __idx: *mut *mut unique_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_f9be_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_a093_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_7439_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_i32_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_i32_i32_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_7036_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_2e87_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_i32_4_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_i32_i32_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_b52d_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_31c4_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_be0b_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_LeafNode_ptr_dc90_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub __idx: *mut *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TreeNodeBase_ptr_101b_Lambda {
    pub __ofirst: *mut *mut *mut KnaMap_i32_i32_TreeNodeBase,
    pub __idx: *mut *mut *mut KnaMap_i32_i32_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_u32_738e_Lambda {
    pub __ofirst: *mut *mut u32,
    pub __idx: *mut *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_usize_a5cf_Lambda {
    pub __ofirst: *mut *mut usize,
    pub __idx: *mut *mut usize,
}

#[inline]
pub unsafe fn uninitialized_move_const_u32_ptr_u32_ptr(
    __ifirst: *const u32,
    __ilast: *const u32,
    __ofirst: *mut u32,
) -> *mut u32 {
    let iter_move = uninitialized_move_const_u32_ptr_u32_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_u32_738e(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_const_usize_ptr_usize_ptr(
    __ifirst: *const usize,
    __ilast: *const usize,
    __ofirst: *mut usize,
) -> *mut usize {
    let iter_move = uninitialized_move_const_usize_ptr_usize_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_usize_a5cf(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_0e3d(
    __ifirst: *const NonTrivial_i32,
    __ilast: *const NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let iter_move = uninitialized_move_0e3d_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_NonTrivial_i32_573f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_const_Float32_ptr_Float32_ptr(
    __ifirst: *const Float32,
    __ilast: *const Float32,
    __ofirst: *mut Float32,
) -> *mut Float32 {
    let iter_move = uninitialized_move_const_Float32_ptr_Float32_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_Float32_c063(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_3200(
    __ifirst: *const RegisterRepresentation,
    __ilast: *const RegisterRepresentation,
    __ofirst: *mut RegisterRepresentation,
) -> *mut RegisterRepresentation {
    let iter_move = uninitialized_move_3200_Lambda { _empty: 0 };
    let result = __uninitialized_move_a2a8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b6d6(
    __ifirst: *mut unique_ptr_i32,
    __ilast: *mut unique_ptr_i32,
    __ofirst: *mut unique_ptr_i32,
) -> *mut unique_ptr_i32 {
    let iter_move = uninitialized_move_b6d6_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_unique_ptr_i32_d71b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_dde2(
    __ifirst: *mut ImplicitLifetimeNonTrivialConstructor,
    __ilast: *mut ImplicitLifetimeNonTrivialConstructor,
    __ofirst: *mut ImplicitLifetimeNonTrivialConstructor,
) -> *mut ImplicitLifetimeNonTrivialConstructor {
    let iter_move = uninitialized_move_dde2_Lambda { _empty: 0 };
    let result = __uninitialized_move_86ef(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f2a0(
    __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let iter_move = uninitialized_move_f2a0_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_NonTrivial_i32_c92f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f542(
    __ifirst: *mut DirectHandleUnchecked_HeapNumber,
    __ilast: *mut DirectHandleUnchecked_HeapNumber,
    __ofirst: *mut DirectHandleUnchecked_HeapNumber,
) -> *mut DirectHandleUnchecked_HeapNumber {
    let iter_move = uninitialized_move_f542_Lambda { _empty: 0 };
    let result = __uninitialized_move_c845(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_Float32_ptr_Float32_ptr(
    __ifirst: *mut Float32,
    __ilast: *mut Float32,
    __ofirst: *mut Float32,
) -> *mut Float32 {
    let iter_move = uninitialized_move_Float32_ptr_Float32_ptr_Lambda { _empty: 0 };
    let result = __uninitialized_move_Float32_e9cc(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_cb5e(
    __ifirst: *mut *mut KnaMap_i32_i32_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_i32_4_LeafNode,
    __ofirst: *mut *mut KnaMap_i32_i32_4_LeafNode,
) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_cb5e_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_2e87(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_a745(
    __ifirst: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
    let iter_move = uninitialized_move_a745_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_f9be(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_70a6(
    __ifirst: *mut *mut KnaMap_i32_i32_LeafNode,
    __ilast: *mut *mut KnaMap_i32_i32_LeafNode,
    __ofirst: *mut *mut KnaMap_i32_i32_LeafNode,
) -> *mut *mut KnaMap_i32_i32_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_7439(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_63e8(
    __ifirst: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_i32_i32_TreeNodeBase,
) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
    let iter_move = uninitialized_move_63e8_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_101b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_b716(
    __ifirst: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    __ofirst: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_b716_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_be0b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_a98b(
    __ifirst: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
    let iter_move = uninitialized_move_a98b_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_a093(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_0642(
    __ifirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    __ilast: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    __ofirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_0642_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_dc90(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_3812(
    __ifirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
    let iter_move = uninitialized_move_3812_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_31c4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_LeafNode_ptr_ptr_b98c(
    __ifirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    __ilast: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    __ofirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
    let iter_move = uninitialized_move_LeafNode_ptr_ptr_b98c_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_LeafNode_ptr_7036(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_c5cb(
    __ifirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    __ilast: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    __ofirst: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
    let iter_move = uninitialized_move_c5cb_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TreeNodeBase_ptr_b52d(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_GenericKind_ptr_GenericKind_ptr(
    __ifirst: *mut GenericKind,
    __ilast: *mut GenericKind,
    __ofirst: *mut GenericKind,
) -> *mut GenericKind {
    let iter_move = uninitialized_move_GenericKind_ptr_GenericKind_ptr_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_GenericKind_6bd8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f542_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_3200_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_63e8_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_Float32_ptr_Float32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_cb5e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_dde2_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_3812_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_u32_ptr_u32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_a98b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_GenericKind_ptr_GenericKind_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_b716_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_Float32_ptr_Float32_ptr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_c5cb_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_b6d6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_a745_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_f2a0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_b98c_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_0e3d_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_LeafNode_ptr_ptr_0642_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_const_usize_ptr_usize_ptr_Lambda {
    pub _empty: u8,
}

impl uninitialized_move_const_u32_ptr_u32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_u32_ptr_ref(this: *const Self, __iter: *const u32) -> *const u32 {
        __deref_move_const_u32_ptr(__iter)
    }
}

impl uninitialized_move_const_usize_ptr_usize_ptr_Lambda {
    #[inline]
    pub unsafe fn call_usize_ptr_ref(this: *const Self, __iter: *const usize) -> *const usize {
        __deref_move_const_usize_ptr(__iter)
    }
}

impl uninitialized_move_0e3d_Lambda {
    #[inline]
    pub unsafe fn call_NonTrivial_i32_ptr_ref(
        this: *const Self,
        __iter: *const NonTrivial_i32,
    ) -> *const NonTrivial_i32 {
        __deref_move_const_NonTrivial_i32_ptr(__iter)
    }
}

impl uninitialized_move_const_Float32_ptr_Float32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Float32_ptr_ref(this: *const Self, __iter: *const Float32) -> *const Float32 {
        __deref_move_const_Float32_ptr(__iter)
    }
}

impl uninitialized_move_3200_Lambda {
    #[inline]
    pub unsafe fn call_RegisterRepresentation_ptr_ref(
        this: *const Self,
        __iter: *const RegisterRepresentation,
    ) -> *const RegisterRepresentation {
        __deref_move_const_RegisterRepresentation_ptr(__iter)
    }
}

impl uninitialized_move_b6d6_Lambda {
    #[inline]
    pub unsafe fn call_unique_ptr_i32_ptr_ref(this: *const Self, __iter: *mut unique_ptr_i32) -> *mut unique_ptr_i32 {
        __deref_move_unique_ptr_i32_ptr(__iter)
    }
}

impl uninitialized_move_dde2_Lambda {
    #[inline]
    pub unsafe fn call_50f9(
        this: *const Self,
        __iter: *mut ImplicitLifetimeNonTrivialConstructor,
    ) -> *mut ImplicitLifetimeNonTrivialConstructor {
        __deref_move_e20b(__iter)
    }
}

impl uninitialized_move_f2a0_Lambda {
    #[inline]
    pub unsafe fn call_NonTrivial_i32_ptr_ref(this: *const Self, __iter: *mut NonTrivial_i32) -> *mut NonTrivial_i32 {
        __deref_move_NonTrivial_i32_ptr(__iter)
    }
}

impl uninitialized_move_f542_Lambda {
    #[inline]
    pub unsafe fn call_54e5(
        this: *const Self,
        __iter: *mut DirectHandleUnchecked_HeapNumber,
    ) -> *mut DirectHandleUnchecked_HeapNumber {
        __deref_move_24e6(__iter)
    }
}

impl uninitialized_move_Float32_ptr_Float32_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Float32_ptr_ref(this: *const Self, __iter: *mut Float32) -> *mut Float32 {
        __deref_move_Float32_ptr(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_cb5e_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_i32_4_LeafNode,
    ) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_f57a4(__iter)
    }
}

impl uninitialized_move_a745_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    ) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_5b75a(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_70a6_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_i32_LeafNode,
    ) -> *mut *mut KnaMap_i32_i32_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_a8679(__iter)
    }
}

impl uninitialized_move_63e8_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    ) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_40357(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_b716_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_50895(__iter)
    }
}

impl uninitialized_move_a98b_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    ) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_e8dd6(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_0642_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_692a1(__iter)
    }
}

impl uninitialized_move_3812_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    ) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_b28e6(__iter)
    }
}

impl uninitialized_move_LeafNode_ptr_ptr_b98c_Lambda {
    #[inline]
    pub unsafe fn call_LeafNode_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        __Cr___deref_move_LeafNode_ptr_ptr_LeafNode_ptr_ptr_ref_146_1760a(__iter)
    }
}

impl uninitialized_move_c5cb_Lambda {
    #[inline]
    pub unsafe fn call_TreeNodeBase_ptr_ptr_ref(
        this: *const Self,
        __iter: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    ) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        __Cr___deref_move_TreeNodeBase_ptr_ptr_TreeNodeBase_ptr_ptr_ref_146_a7bab(__iter)
    }
}

impl uninitialized_move_GenericKind_ptr_GenericKind_ptr_Lambda {
    #[inline]
    pub unsafe fn call_GenericKind_ptr_ref(this: *const Self, __iter: *mut GenericKind) -> *mut GenericKind {
        __deref_move_GenericKind_ptr(__iter)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr {
    pub __alloc_: *mut __Cr_allocator_Value_56af6,
    pub __first_: *mut *mut Value,
    pub __last_: *mut *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212 {
    pub __alloc_: *mut __Cr_allocator_TestCase_f53b5,
    pub __first_: *mut *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    pub __last_: *mut *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a {
    pub __alloc_: *mut __Cr_allocator_TestCase_db987,
    pub __first_: *mut *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    pub __last_: *mut *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c {
    pub __alloc_: *mut __Cr_allocator_TestCase_207b2,
    pub __first_: *mut *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    pub __last_: *mut *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122 {
    pub __alloc_: *mut __Cr_allocator_TestCase_d66e8,
    pub __first_: *mut *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    pub __last_: *mut *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_69c6 {
    pub __alloc_: *mut allocator_AnyInvocable_fn,
    pub __first_: *mut *mut absl_AnyInvocable_fn_1c00c,
    pub __last_: *mut *mut absl_AnyInvocable_fn_1c00c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr {
    pub __alloc_: *mut allocator_i8,
    pub __first_: *mut *mut i8,
    pub __last_: *mut *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr {
    pub __alloc_: *mut allocator_Block,
    pub __first_: *mut *mut Block,
    pub __last_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7b51 {
    pub __alloc_: *mut allocator_375c,
    pub __first_: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
    pub __last_: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5f20 {
    pub __alloc_: *mut allocator_3db1,
    pub __first_: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
    pub __last_: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_dbe7 {
    pub __alloc_: *mut allocator_cf8a,
    pub __first_: *mut *mut BasicMember_GCed_50b4,
    pub __last_: *mut *mut BasicMember_GCed_50b4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4cb2 {
    pub __alloc_: *mut allocator_ce71,
    pub __first_: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    pub __last_: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1715 {
    pub __alloc_: *mut allocator_75ea,
    pub __first_: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    pub __last_: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ee22 {
    pub __alloc_: *mut allocator_8671,
    pub __first_: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    pub __last_: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4f51 {
    pub __alloc_: *mut allocator_77ff,
    pub __first_: *mut *mut BasicPersistent_EphemeronKey_9f7d,
    pub __last_: *mut *mut BasicPersistent_EphemeronKey_9f7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_812b {
    pub __alloc_: *mut allocator_CopyableAny,
    pub __first_: *mut *mut CopyableAny,
    pub __last_: *mut *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d96f {
    pub __alloc_: *mut allocator_DictionaryEntry_string,
    pub __first_: *mut *mut DictionaryEntry_string,
    pub __last_: *mut *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b6c8 {
    pub __alloc_: *mut allocator_DictionaryEntry_vector_i32,
    pub __first_: *mut *mut DictionaryEntry_vector_i32,
    pub __last_: *mut *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3c3c {
    pub __alloc_: *mut allocator_DictionaryEntry_vector_u8,
    pub __first_: *mut *mut DictionaryEntry_vector_u8,
    pub __last_: *mut *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_22c7 {
    pub __alloc_: *mut allocator_DictionaryEntry_vector_u16,
    pub __first_: *mut *mut DictionaryEntry_vector_u16,
    pub __last_: *mut *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_40e2 {
    pub __alloc_: *mut allocator_FilePathAndData,
    pub __first_: *mut *mut FilePathAndData,
    pub __last_: *mut *mut FilePathAndData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr {
    pub __alloc_: *mut allocator_Input,
    pub __first_: *mut *mut FuzzTestFuzzerImpl_Input,
    pub __last_: *mut *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8258 {
    pub __alloc_: *mut allocator_StateTransition,
    pub __first_: *mut *mut RegexpDFA_State_StateTransition,
    pub __last_: *mut *mut RegexpDFA_State_StateTransition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_State_State_ptr {
    pub __alloc_: *mut __Cr_allocator_State_8f3d0,
    pub __first_: *mut *mut RegexpDFA_State,
    pub __last_: *mut *mut RegexpDFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr {
    pub __alloc_: *mut allocator_ASTNode,
    pub __first_: *mut *mut ASTNode,
    pub __last_: *mut *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr {
    pub __alloc_: *mut allocator_IRObject,
    pub __first_: *mut *mut IRObject,
    pub __last_: *mut *mut IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr {
    pub __alloc_: *mut allocator_Frame,
    pub __first_: *mut *mut Frame,
    pub __last_: *mut *mut Frame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    pub __alloc_: *mut allocator_Entry,
    pub __first_: *mut *mut PrefilterTree_Entry,
    pub __last_: *mut *mut PrefilterTree_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4c28 {
    pub __alloc_: *mut allocator_list_CopyableAny,
    pub __first_: *mut *mut list_CopyableAny,
    pub __last_: *mut *mut list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_83f7 {
    pub __alloc_: *mut allocator_list_ElementOfImplCorpusType,
    pub __first_: *mut *mut list_ElementOfImplCorpusType,
    pub __last_: *mut *mut list_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr {
    pub __alloc_: *mut allocator_list_i32,
    pub __first_: *mut *mut list_i32,
    pub __last_: *mut *mut list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ae96 {
    pub __alloc_: *mut allocator_list_tuple_i8,
    pub __first_: *mut *mut list_tuple_i8,
    pub __last_: *mut *mut list_tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_719b {
    pub __alloc_: *mut allocator_5308,
    pub __first_: *mut *mut list_db77,
    pub __last_: *mut *mut list_db77,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_57ae {
    pub __alloc_: *mut allocator_8761,
    pub __first_: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
    pub __last_: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ab69 {
    pub __alloc_: *mut allocator_1143,
    pub __first_: *mut *mut list_6dd3,
    pub __last_: *mut *mut list_6dd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b2e8 {
    pub __alloc_: *mut allocator_list_tuple_string_CopyableAny,
    pub __first_: *mut *mut list_tuple_string_CopyableAny,
    pub __last_: *mut *mut list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8cfe {
    pub __alloc_: *mut allocator_a590,
    pub __first_: *mut *mut list_ff33,
    pub __last_: *mut *mut list_ff33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a6d2 {
    pub __alloc_: *mut allocator_cf61,
    pub __first_: *mut *mut list_98dd,
    pub __last_: *mut *mut list_98dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0863 {
    pub __alloc_: *mut allocator_8216,
    pub __first_: *mut *mut list_c7b7,
    pub __last_: *mut *mut list_c7b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b661 {
    pub __alloc_: *mut allocator_eac5,
    pub __first_: *mut *mut list_c801,
    pub __last_: *mut *mut list_c801,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_eb5d {
    pub __alloc_: *mut allocator_b34d,
    pub __first_: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
    pub __last_: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_bc38 {
    pub __alloc_: *mut allocator_d288,
    pub __first_: *mut *mut list_24c3,
    pub __last_: *mut *mut list_24c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b95e {
    pub __alloc_: *mut allocator_map_i32_i32,
    pub __first_: *mut *mut map_i32_i32,
    pub __last_: *mut *mut map_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a8a8 {
    pub __alloc_: *mut allocator_optional_ASTNode,
    pub __first_: *mut *mut optional_ASTNode,
    pub __last_: *mut *mut optional_ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9f2a {
    pub __alloc_: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
    pub __first_: *mut *mut pair_const_i8_ptr_const_i8_ptr,
    pub __last_: *mut *mut pair_const_i8_ptr_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_cda7 {
    pub __alloc_: *mut allocator_pair_const_UseCounterFeature_i32,
    pub __first_: *mut *mut pair_const_UseCounterFeature_i32,
    pub __last_: *mut *mut pair_const_UseCounterFeature_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a0bb {
    pub __alloc_: *mut allocator_pair_f64_usize,
    pub __first_: *mut *mut pair_f64_usize,
    pub __last_: *mut *mut pair_f64_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8c5e {
    pub __alloc_: *mut allocator_pair_string_usize,
    pub __first_: *mut *mut pair_string_usize,
    pub __last_: *mut *mut pair_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8853 {
    pub __alloc_: *mut allocator_pair_string_ByteSize,
    pub __first_: *mut *mut pair_string_ByteSize,
    pub __last_: *mut *mut pair_string_ByteSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7005 {
    pub __alloc_: *mut allocator_pair_vector_i32_vector_i32,
    pub __first_: *mut *mut pair_vector_i32_vector_i32,
    pub __last_: *mut *mut pair_vector_i32_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e991 {
    pub __alloc_: *mut allocator_faa9,
    pub __first_: *mut *mut pair_3bd7,
    pub __last_: *mut *mut pair_3bd7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_23b1 {
    pub __alloc_: *mut allocator_string_view,
    pub __first_: *mut *mut string_view,
    pub __last_: *mut *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3036 {
    pub __alloc_: *mut allocator_tuple_bool,
    pub __first_: *mut *mut tuple_bool,
    pub __last_: *mut *mut tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr {
    pub __alloc_: *mut allocator_tuple_i8,
    pub __first_: *mut *mut tuple_i8,
    pub __last_: *mut *mut tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1f30 {
    pub __alloc_: *mut allocator_tuple_const_i8_ptr_i32,
    pub __first_: *mut *mut tuple_const_i8_ptr_i32,
    pub __last_: *mut *mut tuple_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_89f9 {
    pub __alloc_: *mut allocator_tuple_f64,
    pub __first_: *mut *mut tuple_f64,
    pub __last_: *mut *mut tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_89c1 {
    pub __alloc_: *mut allocator_df65,
    pub __first_: *mut *mut tuple_CopyableAny_7dda,
    pub __last_: *mut *mut tuple_CopyableAny_7dda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f755 {
    pub __alloc_: *mut allocator_0c54,
    pub __first_: *mut *mut tuple_CopyableAny_aefe,
    pub __last_: *mut *mut tuple_CopyableAny_aefe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_620e {
    pub __alloc_: *mut allocator_tuple_CopyableAny_CopyableAny,
    pub __first_: *mut *mut tuple_CopyableAny_CopyableAny,
    pub __last_: *mut *mut tuple_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c61f {
    pub __alloc_: *mut allocator_tuple_CopyableAny,
    pub __first_: *mut *mut tuple_CopyableAny,
    pub __last_: *mut *mut tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ce5a {
    pub __alloc_: *mut allocator_a6e7,
    pub __first_: *mut *mut tuple_b38f,
    pub __last_: *mut *mut tuple_b38f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7eda {
    pub __alloc_: *mut allocator_cd9a,
    pub __first_: *mut *mut tuple_1705,
    pub __last_: *mut *mut tuple_1705,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8b8b {
    pub __alloc_: *mut allocator_d5ef,
    pub __first_: *mut *mut tuple_c20e,
    pub __last_: *mut *mut tuple_c20e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_51b3 {
    pub __alloc_: *mut allocator_b739,
    pub __first_: *mut *mut tuple_5abf,
    pub __last_: *mut *mut tuple_5abf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5553 {
    pub __alloc_: *mut allocator_7c77,
    pub __first_: *mut *mut tuple_8723,
    pub __last_: *mut *mut tuple_8723,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0dd9 {
    pub __alloc_: *mut allocator_2225,
    pub __first_: *mut *mut tuple_59c5,
    pub __last_: *mut *mut tuple_59c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d467 {
    pub __alloc_: *mut allocator_2503,
    pub __first_: *mut *mut tuple_cefd,
    pub __last_: *mut *mut tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_10f5 {
    pub __alloc_: *mut allocator_36b4,
    pub __first_: *mut *mut tuple_225c,
    pub __last_: *mut *mut tuple_225c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_dc4d {
    pub __alloc_: *mut allocator_7137,
    pub __first_: *mut *mut tuple_292b,
    pub __last_: *mut *mut tuple_292b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1aa0 {
    pub __alloc_: *mut allocator_tuple_ElementOfImplCorpusType_u8,
    pub __first_: *mut *mut tuple_ElementOfImplCorpusType_u8,
    pub __last_: *mut *mut tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d0c0 {
    pub __alloc_: *mut allocator_tuple_ElementOfImplCorpusType,
    pub __first_: *mut *mut tuple_ElementOfImplCorpusType,
    pub __last_: *mut *mut tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9776 {
    pub __alloc_: *mut allocator_dc00,
    pub __first_: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
    pub __last_: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9365 {
    pub __alloc_: *mut allocator_tuple_i32_i32_tuple_i32,
    pub __first_: *mut *mut tuple_i32_i32_tuple_i32,
    pub __last_: *mut *mut tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9b48 {
    pub __alloc_: *mut allocator_tuple_i32_i32_vector_u8_bool,
    pub __first_: *mut *mut tuple_i32_i32_vector_u8_bool,
    pub __last_: *mut *mut tuple_i32_i32_vector_u8_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_64bd {
    pub __alloc_: *mut allocator_tuple_i32_i32_vector_u8,
    pub __first_: *mut *mut tuple_i32_i32_vector_u8,
    pub __last_: *mut *mut tuple_i32_i32_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9e43 {
    pub __alloc_: *mut allocator_tuple_i32,
    pub __first_: *mut *mut tuple_i32,
    pub __last_: *mut *mut tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7da3 {
    pub __alloc_: *mut allocator_tuple_array_i32_4,
    pub __first_: *mut *mut tuple_array_i32_4,
    pub __last_: *mut *mut tuple_array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7c13 {
    pub __alloc_: *mut allocator_tuple_list_CopyableAny,
    pub __first_: *mut *mut tuple_list_CopyableAny,
    pub __last_: *mut *mut tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2f12 {
    pub __alloc_: *mut allocator_tuple_list_i32_list_i32,
    pub __first_: *mut *mut tuple_list_i32_list_i32,
    pub __last_: *mut *mut tuple_list_i32_list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8081 {
    pub __alloc_: *mut allocator_d7fb,
    pub __first_: *mut *mut tuple_fff1,
    pub __last_: *mut *mut tuple_fff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_13d7 {
    pub __alloc_: *mut allocator_24fb,
    pub __first_: *mut *mut tuple_list_tuple_string_CopyableAny,
    pub __last_: *mut *mut tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b003 {
    pub __alloc_: *mut allocator_dde4,
    pub __first_: *mut *mut tuple_4b37,
    pub __last_: *mut *mut tuple_4b37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9335 {
    pub __alloc_: *mut allocator_07af,
    pub __first_: *mut *mut tuple_7018,
    pub __last_: *mut *mut tuple_7018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2d4f {
    pub __alloc_: *mut allocator_1f0c,
    pub __first_: *mut *mut tuple_a178,
    pub __last_: *mut *mut tuple_a178,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_beaa {
    pub __alloc_: *mut allocator_4b70,
    pub __first_: *mut *mut tuple_5bd2,
    pub __last_: *mut *mut tuple_5bd2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e8bc {
    pub __alloc_: *mut allocator_63d3,
    pub __first_: *mut *mut tuple_44cc,
    pub __last_: *mut *mut tuple_44cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4c2f {
    pub __alloc_: *mut allocator_tuple_string_CopyableAny,
    pub __first_: *mut *mut tuple_string_CopyableAny,
    pub __last_: *mut *mut tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d8c1 {
    pub __alloc_: *mut allocator_tuple_string_string,
    pub __first_: *mut *mut tuple_string_string,
    pub __last_: *mut *mut tuple_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_906e {
    pub __alloc_: *mut allocator_tuple_string,
    pub __first_: *mut *mut tuple_string,
    pub __last_: *mut *mut tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1cd5 {
    pub __alloc_: *mut allocator_2c53,
    pub __first_: *mut *mut tuple_8356,
    pub __last_: *mut *mut tuple_8356,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1794 {
    pub __alloc_: *mut allocator_tuple_tuple_CopyableAny,
    pub __first_: *mut *mut tuple_tuple_CopyableAny,
    pub __last_: *mut *mut tuple_tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f5ad {
    pub __alloc_: *mut allocator_419f,
    pub __first_: *mut *mut tuple_tuple_ElementOfImplCorpusType,
    pub __last_: *mut *mut tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8c1b {
    pub __alloc_: *mut allocator_2ed2,
    pub __first_: *mut *mut tuple_59d1,
    pub __last_: *mut *mut tuple_59d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d103 {
    pub __alloc_: *mut allocator_2980,
    pub __first_: *mut *mut tuple_07ea,
    pub __last_: *mut *mut tuple_07ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_893e {
    pub __alloc_: *mut allocator_356a,
    pub __first_: *mut *mut tuple_e895,
    pub __last_: *mut *mut tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_63e7 {
    pub __alloc_: *mut allocator_72b9,
    pub __first_: *mut *mut tuple_7caf,
    pub __last_: *mut *mut tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9321 {
    pub __alloc_: *mut allocator_11ad,
    pub __first_: *mut *mut tuple_8365,
    pub __last_: *mut *mut tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_00c8 {
    pub __alloc_: *mut allocator_cdb2,
    pub __first_: *mut *mut tuple_d73d,
    pub __last_: *mut *mut tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5cbb {
    pub __alloc_: *mut allocator_d625,
    pub __first_: *mut *mut tuple_f893,
    pub __last_: *mut *mut tuple_f893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_63d1 {
    pub __alloc_: *mut allocator_tuple_variant_Flag_Flag,
    pub __first_: *mut *mut tuple_variant_Flag_Flag,
    pub __last_: *mut *mut tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d6ec {
    pub __alloc_: *mut allocator_tuple_vector_i32_i32,
    pub __first_: *mut *mut tuple_vector_i32_i32,
    pub __last_: *mut *mut tuple_vector_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_846c {
    pub __alloc_: *mut allocator_tuple_u8_ElementOfImplCorpusType,
    pub __first_: *mut *mut tuple_u8_ElementOfImplCorpusType,
    pub __last_: *mut *mut tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0e1a {
    pub __alloc_: *mut allocator_tuple_u32,
    pub __first_: *mut *mut tuple_u32,
    pub __last_: *mut *mut tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c3e3 {
    pub __alloc_: *mut allocator_32cd,
    pub __first_: *mut *mut variant_CopyableAny_dc04,
    pub __last_: *mut *mut variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_68ab {
    pub __alloc_: *mut allocator_a290,
    pub __first_: *mut *mut variant_CopyableAny_f486,
    pub __last_: *mut *mut variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ab7a {
    pub __alloc_: *mut allocator_6ab5,
    pub __first_: *mut *mut variant_ede0,
    pub __last_: *mut *mut variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2329 {
    pub __alloc_: *mut allocator_aca7,
    pub __first_: *mut *mut variant_d3fa,
    pub __last_: *mut *mut variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4fa2 {
    pub __alloc_: *mut allocator_c0b9,
    pub __first_: *mut *mut variant_e1d0,
    pub __last_: *mut *mut variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5c43 {
    pub __alloc_: *mut allocator_d56d,
    pub __first_: *mut *mut variant_09ab,
    pub __last_: *mut *mut variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6314 {
    pub __alloc_: *mut allocator_856f,
    pub __first_: *mut *mut variant_00fe,
    pub __last_: *mut *mut variant_00fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d947 {
    pub __alloc_: *mut allocator_1975,
    pub __first_: *mut *mut variant_37e9,
    pub __last_: *mut *mut variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8d33 {
    pub __alloc_: *mut allocator_f876,
    pub __first_: *mut *mut variant_1f78,
    pub __last_: *mut *mut variant_1f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8f5f {
    pub __alloc_: *mut allocator_vector_Edge,
    pub __first_: *mut *mut vector_Edge,
    pub __last_: *mut *mut vector_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_35db {
    pub __alloc_: *mut allocator_vector_i32,
    pub __first_: *mut *mut vector_i32,
    pub __last_: *mut *mut vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_1653 {
    pub __alloc_: *mut allocator_vector_string,
    pub __first_: *mut *mut vector_string,
    pub __last_: *mut *mut vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2159 {
    pub __alloc_: *mut allocator_Matcher_i32_ref,
    pub __first_: *mut *mut Matcher_i32_ref,
    pub __last_: *mut *mut Matcher_i32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_786a {
    pub __alloc_: *mut allocator_6cb4,
    pub __first_: *mut *mut Matcher_f37d,
    pub __last_: *mut *mut Matcher_f37d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_918c {
    pub __alloc_: *mut allocator_Matcher_string_ref,
    pub __first_: *mut *mut Matcher_string_ref,
    pub __last_: *mut *mut Matcher_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5313 {
    pub __alloc_: *mut allocator_Matcher_u8_ref,
    pub __first_: *mut *mut Matcher_u8_ref,
    pub __last_: *mut *mut Matcher_u8_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5183 {
    pub __alloc_: *mut allocator_Matcher_u32_ref,
    pub __first_: *mut *mut Matcher_u32_ref,
    pub __last_: *mut *mut Matcher_u32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0e41 {
    pub __alloc_: *mut allocator_Matcher_u16_ref,
    pub __first_: *mut *mut Matcher_u16_ref,
    pub __last_: *mut *mut Matcher_u16_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_fe70 {
    pub __alloc_: *mut allocator_Matcher_TryAbortResult_ref,
    pub __first_: *mut *mut Matcher_TryAbortResult_ref,
    pub __last_: *mut *mut Matcher_TryAbortResult_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ded5 {
    pub __alloc_: *mut allocator_Matcher_BasicBlock_ptr_ref,
    pub __first_: *mut *mut Matcher_BasicBlock_ptr_ref,
    pub __last_: *mut *mut Matcher_BasicBlock_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_770f {
    pub __alloc_: *mut allocator_Matcher_Node_ptr,
    pub __first_: *mut *mut Matcher_Node_ptr,
    pub __last_: *mut *mut Matcher_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_340c {
    pub __alloc_: *mut allocator_Matcher_Node_ptr_ref,
    pub __first_: *mut *mut Matcher_Node_ptr_ref,
    pub __last_: *mut *mut Matcher_Node_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6eb6 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_1058b,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e5d7 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_f7089,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c810 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_c6a93,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_df2c {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4c001,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d880 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_d342d,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c25d {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_a0773,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_76d9 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4d724,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_425d {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_77d43,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_bcf8 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4a470,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b35a {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_d04da,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5627 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4c1fc,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_cf78 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_c19dc,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_997f {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_c462e,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_79dc {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_c37ff,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_38bb {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_b4e96,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_89c6 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_1c79e,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_02cd {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_57bc6,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_968f {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_6feea,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e26f {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_8782a,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_765c {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_e7b66,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9a08 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_272bc,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_93da {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_c0681,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9491 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_2ca35,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0181 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_b09ba,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0809 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_2600a,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_4099 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_ccda7,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_832a {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_9bea0,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5362 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4cebd,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a0cf {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_6e622,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d726 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_60d85,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0dd7 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_e6f6c,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_b649 {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_4e9d8,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_045f {
    pub __alloc_: *mut __Cr_allocator_InstantiationInfo_43040,
    pub __first_: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    pub __last_: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr {
    pub __alloc_: *mut allocator_u32,
    pub __first_: *mut *mut u32,
    pub __last_: *mut *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr {
    pub __alloc_: *mut __Cr_allocator_u16_52d2b,
    pub __first_: *mut *mut u16,
    pub __last_: *mut *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6cb2 {
    pub __alloc_: *mut allocator_SourceModuleSpec,
    pub __first_: *mut *mut SourceModuleSpec,
    pub __last_: *mut *mut SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9da7 {
    pub __alloc_: *mut allocator_Global_Module,
    pub __first_: *mut *mut Global_Module,
    pub __last_: *mut *mut Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_05d1 {
    pub __alloc_: *mut allocator_TracedReference_Object,
    pub __first_: *mut *mut TracedReference_Object,
    pub __last_: *mut *mut TracedReference_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0efc {
    pub __alloc_: *mut allocator_SnapshotSourceScopeData,
    pub __first_: *mut *mut SnapshotSourceScopeData,
    pub __last_: *mut *mut SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d958 {
    pub __alloc_: *mut allocator_VariableDefinition,
    pub __first_: *mut *mut VariableDefinition,
    pub __last_: *mut *mut VariableDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr {
    pub __alloc_: *mut __Cr_allocator_Chunk_ad100,
    pub __first_: *mut *mut Collector_i32_Chunk,
    pub __last_: *mut *mut Collector_i32_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9b64 {
    pub __alloc_: *mut allocator_GoldenCase,
    pub __first_: *mut *mut GoldenCase,
    pub __last_: *mut *mut GoldenCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3c96 {
    pub __alloc_: *mut allocator_TestCaseData,
    pub __first_: *mut *mut TestCaseData,
    pub __last_: *mut *mut TestCaseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9195 {
    pub __alloc_: *mut allocator_BreakPoint,
    pub __first_: *mut *mut BreakHandler_BreakPoint,
    pub __last_: *mut *mut BreakHandler_BreakPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_cf76 {
    pub __alloc_: *mut allocator_BreakpointValues,
    pub __first_: *mut *mut CollectValuesBreakHandler_BreakpointValues,
    pub __last_: *mut *mut CollectValuesBreakHandler_BreakpointValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_5eb5 {
    pub __alloc_: *mut allocator_DebugSideTableEntry,
    pub __first_: *mut *mut DebugSideTableEntry,
    pub __last_: *mut *mut DebugSideTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr {
    pub __alloc_: *mut allocator_Module,
    pub __first_: *mut *mut Module,
    pub __last_: *mut *mut Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8061 {
    pub __alloc_: *mut allocator_RecursionGroup,
    pub __first_: *mut *mut RecursionGroup,
    pub __last_: *mut *mut RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr {
    pub __alloc_: *mut allocator_SubType,
    pub __first_: *mut *mut SubType,
    pub __last_: *mut *mut SubType,
}

impl _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Value_56af6,
        __first: *mut *mut Value,
        __last: *mut *mut Value,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_TestCase_f53b5,
        __first: *mut *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __last: *mut *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_TestCase_db987,
        __first: *mut *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __last: *mut *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_TestCase_207b2,
        __first: *mut *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __last: *mut *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_TestCase_d66e8,
        __first: *mut *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __last: *mut *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_69c6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_AnyInvocable_fn,
        __first: *mut *mut absl_AnyInvocable_fn_1c00c,
        __last: *mut *mut absl_AnyInvocable_fn_1c00c,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_i8, __first: *mut *mut i8, __last: *mut *mut i8) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Block, __first: *mut *mut Block, __last: *mut *mut Block) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7b51 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_375c,
        __first: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
        __last: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5f20 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_3db1,
        __first: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
        __last: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_dbe7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_cf8a,
        __first: *mut *mut BasicMember_GCed_50b4,
        __last: *mut *mut BasicMember_GCed_50b4,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4cb2 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ce71,
        __first: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        __last: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1715 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_75ea,
        __first: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        __last: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ee22 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_8671,
        __first: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
        __last: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4f51 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_77ff,
        __first: *mut *mut BasicPersistent_EphemeronKey_9f7d,
        __last: *mut *mut BasicPersistent_EphemeronKey_9f7d,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_812b {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_CopyableAny,
        __first: *mut *mut CopyableAny,
        __last: *mut *mut CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d96f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DictionaryEntry_string,
        __first: *mut *mut DictionaryEntry_string,
        __last: *mut *mut DictionaryEntry_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b6c8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DictionaryEntry_vector_i32,
        __first: *mut *mut DictionaryEntry_vector_i32,
        __last: *mut *mut DictionaryEntry_vector_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3c3c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DictionaryEntry_vector_u8,
        __first: *mut *mut DictionaryEntry_vector_u8,
        __last: *mut *mut DictionaryEntry_vector_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_22c7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DictionaryEntry_vector_u16,
        __first: *mut *mut DictionaryEntry_vector_u16,
        __last: *mut *mut DictionaryEntry_vector_u16,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_40e2 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_FilePathAndData,
        __first: *mut *mut FilePathAndData,
        __last: *mut *mut FilePathAndData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Input,
        __first: *mut *mut FuzzTestFuzzerImpl_Input,
        __last: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8258 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_StateTransition,
        __first: *mut *mut RegexpDFA_State_StateTransition,
        __last: *mut *mut RegexpDFA_State_StateTransition,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_State_State_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_State_8f3d0,
        __first: *mut *mut RegexpDFA_State,
        __last: *mut *mut RegexpDFA_State,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ASTNode, __first: *mut *mut ASTNode, __last: *mut *mut ASTNode) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_IRObject,
        __first: *mut *mut IRObject,
        __last: *mut *mut IRObject,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Frame, __first: *mut *mut Frame, __last: *mut *mut Frame) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Entry,
        __first: *mut *mut PrefilterTree_Entry,
        __last: *mut *mut PrefilterTree_Entry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4c28 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_list_CopyableAny,
        __first: *mut *mut list_CopyableAny,
        __last: *mut *mut list_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_83f7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_list_ElementOfImplCorpusType,
        __first: *mut *mut list_ElementOfImplCorpusType,
        __last: *mut *mut list_ElementOfImplCorpusType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_list_i32,
        __first: *mut *mut list_i32,
        __last: *mut *mut list_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ae96 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_list_tuple_i8,
        __first: *mut *mut list_tuple_i8,
        __last: *mut *mut list_tuple_i8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_719b {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_5308, __first: *mut *mut list_db77, __last: *mut *mut list_db77) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_57ae {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_8761,
        __first: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
        __last: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ab69 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_1143, __first: *mut *mut list_6dd3, __last: *mut *mut list_6dd3) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b2e8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_list_tuple_string_CopyableAny,
        __first: *mut *mut list_tuple_string_CopyableAny,
        __last: *mut *mut list_tuple_string_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8cfe {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_a590, __first: *mut *mut list_ff33, __last: *mut *mut list_ff33) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a6d2 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_cf61, __first: *mut *mut list_98dd, __last: *mut *mut list_98dd) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0863 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_8216, __first: *mut *mut list_c7b7, __last: *mut *mut list_c7b7) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b661 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_eac5, __first: *mut *mut list_c801, __last: *mut *mut list_c801) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_eb5d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_b34d,
        __first: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
        __last: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_bc38 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_d288, __first: *mut *mut list_24c3, __last: *mut *mut list_24c3) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b95e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_map_i32_i32,
        __first: *mut *mut map_i32_i32,
        __last: *mut *mut map_i32_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a8a8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_optional_ASTNode,
        __first: *mut *mut optional_ASTNode,
        __last: *mut *mut optional_ASTNode,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9f2a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
        __first: *mut *mut pair_const_i8_ptr_const_i8_ptr,
        __last: *mut *mut pair_const_i8_ptr_const_i8_ptr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_cda7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_const_UseCounterFeature_i32,
        __first: *mut *mut pair_const_UseCounterFeature_i32,
        __last: *mut *mut pair_const_UseCounterFeature_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a0bb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_f64_usize,
        __first: *mut *mut pair_f64_usize,
        __last: *mut *mut pair_f64_usize,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8c5e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_usize,
        __first: *mut *mut pair_string_usize,
        __last: *mut *mut pair_string_usize,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8853 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_ByteSize,
        __first: *mut *mut pair_string_ByteSize,
        __last: *mut *mut pair_string_ByteSize,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7005 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_vector_i32_vector_i32,
        __first: *mut *mut pair_vector_i32_vector_i32,
        __last: *mut *mut pair_vector_i32_vector_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e991 {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_faa9, __first: *mut *mut pair_3bd7, __last: *mut *mut pair_3bd7) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_23b1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_string_view,
        __first: *mut *mut string_view,
        __last: *mut *mut string_view,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3036 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_bool,
        __first: *mut *mut tuple_bool,
        __last: *mut *mut tuple_bool,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_i8,
        __first: *mut *mut tuple_i8,
        __last: *mut *mut tuple_i8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1f30 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_const_i8_ptr_i32,
        __first: *mut *mut tuple_const_i8_ptr_i32,
        __last: *mut *mut tuple_const_i8_ptr_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_89f9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_f64,
        __first: *mut *mut tuple_f64,
        __last: *mut *mut tuple_f64,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_89c1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_df65,
        __first: *mut *mut tuple_CopyableAny_7dda,
        __last: *mut *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f755 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_0c54,
        __first: *mut *mut tuple_CopyableAny_aefe,
        __last: *mut *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_620e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
        __first: *mut *mut tuple_CopyableAny_CopyableAny,
        __last: *mut *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c61f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_CopyableAny,
        __first: *mut *mut tuple_CopyableAny,
        __last: *mut *mut tuple_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ce5a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_a6e7,
        __first: *mut *mut tuple_b38f,
        __last: *mut *mut tuple_b38f,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7eda {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_cd9a,
        __first: *mut *mut tuple_1705,
        __last: *mut *mut tuple_1705,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8b8b {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_d5ef,
        __first: *mut *mut tuple_c20e,
        __last: *mut *mut tuple_c20e,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_51b3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_b739,
        __first: *mut *mut tuple_5abf,
        __last: *mut *mut tuple_5abf,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5553 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_7c77,
        __first: *mut *mut tuple_8723,
        __last: *mut *mut tuple_8723,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0dd9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_2225,
        __first: *mut *mut tuple_59c5,
        __last: *mut *mut tuple_59c5,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d467 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_2503,
        __first: *mut *mut tuple_cefd,
        __last: *mut *mut tuple_cefd,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_10f5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_36b4,
        __first: *mut *mut tuple_225c,
        __last: *mut *mut tuple_225c,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_dc4d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_7137,
        __first: *mut *mut tuple_292b,
        __last: *mut *mut tuple_292b,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1aa0 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_ElementOfImplCorpusType_u8,
        __first: *mut *mut tuple_ElementOfImplCorpusType_u8,
        __last: *mut *mut tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d0c0 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_ElementOfImplCorpusType,
        __first: *mut *mut tuple_ElementOfImplCorpusType,
        __last: *mut *mut tuple_ElementOfImplCorpusType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9776 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_dc00,
        __first: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __last: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9365 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_i32_i32_tuple_i32,
        __first: *mut *mut tuple_i32_i32_tuple_i32,
        __last: *mut *mut tuple_i32_i32_tuple_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9b48 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_i32_i32_vector_u8_bool,
        __first: *mut *mut tuple_i32_i32_vector_u8_bool,
        __last: *mut *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_64bd {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_i32_i32_vector_u8,
        __first: *mut *mut tuple_i32_i32_vector_u8,
        __last: *mut *mut tuple_i32_i32_vector_u8,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9e43 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_i32,
        __first: *mut *mut tuple_i32,
        __last: *mut *mut tuple_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7da3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_array_i32_4,
        __first: *mut *mut tuple_array_i32_4,
        __last: *mut *mut tuple_array_i32_4,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7c13 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_list_CopyableAny,
        __first: *mut *mut tuple_list_CopyableAny,
        __last: *mut *mut tuple_list_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2f12 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_list_i32_list_i32,
        __first: *mut *mut tuple_list_i32_list_i32,
        __last: *mut *mut tuple_list_i32_list_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8081 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_d7fb,
        __first: *mut *mut tuple_fff1,
        __last: *mut *mut tuple_fff1,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_13d7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_24fb,
        __first: *mut *mut tuple_list_tuple_string_CopyableAny,
        __last: *mut *mut tuple_list_tuple_string_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b003 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_dde4,
        __first: *mut *mut tuple_4b37,
        __last: *mut *mut tuple_4b37,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9335 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_07af,
        __first: *mut *mut tuple_7018,
        __last: *mut *mut tuple_7018,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2d4f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_1f0c,
        __first: *mut *mut tuple_a178,
        __last: *mut *mut tuple_a178,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_beaa {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_4b70,
        __first: *mut *mut tuple_5bd2,
        __last: *mut *mut tuple_5bd2,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e8bc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_63d3,
        __first: *mut *mut tuple_44cc,
        __last: *mut *mut tuple_44cc,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4c2f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_string_CopyableAny,
        __first: *mut *mut tuple_string_CopyableAny,
        __last: *mut *mut tuple_string_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d8c1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_string_string,
        __first: *mut *mut tuple_string_string,
        __last: *mut *mut tuple_string_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_906e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_string,
        __first: *mut *mut tuple_string,
        __last: *mut *mut tuple_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1cd5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_2c53,
        __first: *mut *mut tuple_8356,
        __last: *mut *mut tuple_8356,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1794 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_tuple_CopyableAny,
        __first: *mut *mut tuple_tuple_CopyableAny,
        __last: *mut *mut tuple_tuple_CopyableAny,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_f5ad {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_419f,
        __first: *mut *mut tuple_tuple_ElementOfImplCorpusType,
        __last: *mut *mut tuple_tuple_ElementOfImplCorpusType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8c1b {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_2ed2,
        __first: *mut *mut tuple_59d1,
        __last: *mut *mut tuple_59d1,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d103 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_2980,
        __first: *mut *mut tuple_07ea,
        __last: *mut *mut tuple_07ea,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_893e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_356a,
        __first: *mut *mut tuple_e895,
        __last: *mut *mut tuple_e895,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_63e7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_72b9,
        __first: *mut *mut tuple_7caf,
        __last: *mut *mut tuple_7caf,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9321 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_11ad,
        __first: *mut *mut tuple_8365,
        __last: *mut *mut tuple_8365,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_00c8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_cdb2,
        __first: *mut *mut tuple_d73d,
        __last: *mut *mut tuple_d73d,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5cbb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_d625,
        __first: *mut *mut tuple_f893,
        __last: *mut *mut tuple_f893,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_63d1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_variant_Flag_Flag,
        __first: *mut *mut tuple_variant_Flag_Flag,
        __last: *mut *mut tuple_variant_Flag_Flag,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d6ec {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_vector_i32_i32,
        __first: *mut *mut tuple_vector_i32_i32,
        __last: *mut *mut tuple_vector_i32_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_846c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_u8_ElementOfImplCorpusType,
        __first: *mut *mut tuple_u8_ElementOfImplCorpusType,
        __last: *mut *mut tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0e1a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_tuple_u32,
        __first: *mut *mut tuple_u32,
        __last: *mut *mut tuple_u32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c3e3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_32cd,
        __first: *mut *mut variant_CopyableAny_dc04,
        __last: *mut *mut variant_CopyableAny_dc04,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_68ab {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_a290,
        __first: *mut *mut variant_CopyableAny_f486,
        __last: *mut *mut variant_CopyableAny_f486,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ab7a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_6ab5,
        __first: *mut *mut variant_ede0,
        __last: *mut *mut variant_ede0,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2329 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_aca7,
        __first: *mut *mut variant_d3fa,
        __last: *mut *mut variant_d3fa,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4fa2 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_c0b9,
        __first: *mut *mut variant_e1d0,
        __last: *mut *mut variant_e1d0,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5c43 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_d56d,
        __first: *mut *mut variant_09ab,
        __last: *mut *mut variant_09ab,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6314 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_856f,
        __first: *mut *mut variant_00fe,
        __last: *mut *mut variant_00fe,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d947 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_1975,
        __first: *mut *mut variant_37e9,
        __last: *mut *mut variant_37e9,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8d33 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_f876,
        __first: *mut *mut variant_1f78,
        __last: *mut *mut variant_1f78,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8f5f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_Edge,
        __first: *mut *mut vector_Edge,
        __last: *mut *mut vector_Edge,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_35db {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_i32,
        __first: *mut *mut vector_i32,
        __last: *mut *mut vector_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_1653 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_string,
        __first: *mut *mut vector_string,
        __last: *mut *mut vector_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2159 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_i32_ref,
        __first: *mut *mut Matcher_i32_ref,
        __last: *mut *mut Matcher_i32_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_786a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_6cb4,
        __first: *mut *mut Matcher_f37d,
        __last: *mut *mut Matcher_f37d,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_918c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_string_ref,
        __first: *mut *mut Matcher_string_ref,
        __last: *mut *mut Matcher_string_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5313 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_u8_ref,
        __first: *mut *mut Matcher_u8_ref,
        __last: *mut *mut Matcher_u8_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5183 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_u32_ref,
        __first: *mut *mut Matcher_u32_ref,
        __last: *mut *mut Matcher_u32_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0e41 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_u16_ref,
        __first: *mut *mut Matcher_u16_ref,
        __last: *mut *mut Matcher_u16_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_fe70 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_TryAbortResult_ref,
        __first: *mut *mut Matcher_TryAbortResult_ref,
        __last: *mut *mut Matcher_TryAbortResult_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ded5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_BasicBlock_ptr_ref,
        __first: *mut *mut Matcher_BasicBlock_ptr_ref,
        __last: *mut *mut Matcher_BasicBlock_ptr_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_770f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_Node_ptr,
        __first: *mut *mut Matcher_Node_ptr,
        __last: *mut *mut Matcher_Node_ptr,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_340c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Matcher_Node_ptr_ref,
        __first: *mut *mut Matcher_Node_ptr_ref,
        __last: *mut *mut Matcher_Node_ptr_ref,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6eb6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_1058b,
        __first: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e5d7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_f7089,
        __first: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c810 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_c6a93,
        __first: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_df2c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4c001,
        __first: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d880 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_d342d,
        __first: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c25d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_a0773,
        __first: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_76d9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4d724,
        __first: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_425d {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_77d43,
        __first: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_bcf8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4a470,
        __first: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b35a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_d04da,
        __first: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5627 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4c1fc,
        __first: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_cf78 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_c19dc,
        __first: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_997f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_c462e,
        __first: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_79dc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_c37ff,
        __first: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_38bb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_b4e96,
        __first: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_89c6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_1c79e,
        __first: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_02cd {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_57bc6,
        __first: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_968f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_6feea,
        __first: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e26f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_8782a,
        __first: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_765c {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_e7b66,
        __first: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9a08 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_272bc,
        __first: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_93da {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_c0681,
        __first: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9491 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_2ca35,
        __first: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0181 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_b09ba,
        __first: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0809 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_2600a,
        __first: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_4099 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_ccda7,
        __first: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_832a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_9bea0,
        __first: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5362 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4cebd,
        __first: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a0cf {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_6e622,
        __first: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d726 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_60d85,
        __first: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0dd7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_e6f6c,
        __first: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_b649 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_4e9d8,
        __first: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_045f {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_InstantiationInfo_43040,
        __first: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __last: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_u32, __first: *mut *mut u32, __last: *mut *mut u32) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut __Cr_allocator_u16_52d2b, __first: *mut *mut u16, __last: *mut *mut u16) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6cb2 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SourceModuleSpec,
        __first: *mut *mut SourceModuleSpec,
        __last: *mut *mut SourceModuleSpec,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9da7 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_Module,
        __first: *mut *mut Global_Module,
        __last: *mut *mut Global_Module,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_05d1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TracedReference_Object,
        __first: *mut *mut TracedReference_Object,
        __last: *mut *mut TracedReference_Object,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0efc {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SnapshotSourceScopeData,
        __first: *mut *mut SnapshotSourceScopeData,
        __last: *mut *mut SnapshotSourceScopeData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d958 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_VariableDefinition,
        __first: *mut *mut VariableDefinition,
        __last: *mut *mut VariableDefinition,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut __Cr_allocator_Chunk_ad100,
        __first: *mut *mut Collector_i32_Chunk,
        __last: *mut *mut Collector_i32_Chunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9b64 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_GoldenCase,
        __first: *mut *mut GoldenCase,
        __last: *mut *mut GoldenCase,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3c96 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TestCaseData,
        __first: *mut *mut TestCaseData,
        __last: *mut *mut TestCaseData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9195 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BreakPoint,
        __first: *mut *mut BreakHandler_BreakPoint,
        __last: *mut *mut BreakHandler_BreakPoint,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_cf76 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BreakpointValues,
        __first: *mut *mut CollectValuesBreakHandler_BreakpointValues,
        __last: *mut *mut CollectValuesBreakHandler_BreakpointValues,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_5eb5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DebugSideTableEntry,
        __first: *mut *mut DebugSideTableEntry,
        __last: *mut *mut DebugSideTableEntry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Module, __first: *mut *mut Module, __last: *mut *mut Module) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8061 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_RecursionGroup,
        __first: *mut *mut RecursionGroup,
        __last: *mut *mut RecursionGroup,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_SubType, __first: *mut *mut SubType, __last: *mut *mut SubType) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Value_839c(
    __alloc: *mut __Cr_allocator_Value_56af6,
    mut __first1: *const Value,
    __last1: *const Value,
    mut __first2: *mut Value,
) -> *mut Value {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_643f);
    __make_exception_guard_4e0d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_Value_3ba48::construct_Value_Value_ref_0(
            *__alloc,
            __Cr___to_address_Value_Value_ptr_141_1c6d2(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_643f::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a9f9(
    __alloc: *mut __Cr_allocator_TestCase_f53b5,
    mut __first1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2dac);
    __make_exception_guard_7812(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_TestCase_02173::construct_TestCase_TestCase_ref_0(
            *__alloc,
            __Cr___to_address_TestCase_TestCase_ptr_141_6613e(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2dac::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_96c8(
    __alloc: *mut __Cr_allocator_TestCase_db987,
    mut __first1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_15ea);
    __make_exception_guard_0e23(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_TestCase_768a2::construct_TestCase_TestCase_ref_0(
            *__alloc,
            __Cr___to_address_TestCase_TestCase_ptr_141_3823b(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_15ea::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_226e(
    __alloc: *mut __Cr_allocator_TestCase_207b2,
    mut __first1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_63c6);
    __make_exception_guard_9842(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_TestCase_a5565::construct_TestCase_TestCase_ref_0(
            *__alloc,
            __Cr___to_address_TestCase_TestCase_ptr_141_661b3(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_63c6::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f5f3(
    __alloc: *mut __Cr_allocator_TestCase_d66e8,
    mut __first1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3f78);
    __make_exception_guard_ed62(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_allocator_TestCase_b58d1::construct_TestCase_TestCase_ref_0(
            *__alloc,
            __Cr___to_address_TestCase_TestCase_ptr_141_5c81b(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3f78::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i8_9c60(
    __alloc: *mut allocator_i8,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    mut __first2: *mut i8,
) -> *mut i8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_36d0);
    __make_exception_guard_ef4e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_ed889(&raw const __first1, &raw const __last1) {
        let a_2 = __Cr___to_address_i8_i8_ptr_141_45058(__first2);
        let p_3 = raw_hash_set_FlatHashSetPolicy_u8_iterator::op_deref(&raw const __first1);
        allocator_traits_allocator_i8::construct_i8_u8_ref_0(*__alloc, a_2, *p_3);
        raw_hash_set_FlatHashSetPolicy_u8_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_36d0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0db0(
    __alloc: *mut allocator_CopyableAny,
    mut __first1: *const CopyableAny,
    __last1: *const CopyableAny,
    mut __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ae02);
    __make_exception_guard_e337(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_812b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_CopyableAny::construct_CopyableAny_CopyableAny_ref_0(
            *__alloc,
            __to_address_CopyableAny(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ae02::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4128(
    __alloc: *mut allocator_DictionaryEntry_string,
    mut __first1: raw_hash_set_2a54_iterator,
    __last1: raw_hash_set_2a54_iterator,
    mut __first2: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3a3b);
    __make_exception_guard_d169(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_9c171(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_DictionaryEntry_string(__first2);
        let a_3 = raw_hash_set_2a54_iterator::op_deref(&raw const __first1);
        allocator_traits_allocator_DictionaryEntry_string::construct_b5e4(*__alloc, a_2, a_3);
        raw_hash_set_2a54_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3a3b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d13e(
    __alloc: *mut allocator_DictionaryEntry_string,
    mut __first1: *const DictionaryEntry_string,
    __last1: *const DictionaryEntry_string,
    mut __first2: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3a3b);
    __make_exception_guard_d169(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_DictionaryEntry_string::construct_b5e4(
            *__alloc,
            __to_address_DictionaryEntry_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3a3b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9987(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    mut __first1: raw_hash_set_9456_iterator,
    __last1: raw_hash_set_9456_iterator,
    mut __first2: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4f26);
    __make_exception_guard_93f1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b6c8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_89a4f(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_DictionaryEntry_vector_i32(__first2);
        let a_3 = raw_hash_set_9456_iterator::op_deref(&raw const __first1);
        allocator_traits_08d8::construct_3603(*__alloc, a_2, a_3);
        raw_hash_set_9456_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4f26::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b67c(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    mut __first1: *const DictionaryEntry_vector_i32,
    __last1: *const DictionaryEntry_vector_i32,
    mut __first2: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4f26);
    __make_exception_guard_93f1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b6c8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_08d8::construct_3603(*__alloc, __to_address_DictionaryEntry_vector_i32(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4f26::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bdd1(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    mut __first1: raw_hash_set_939e_iterator,
    __last1: raw_hash_set_939e_iterator,
    mut __first2: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_93a5);
    __make_exception_guard_e744(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3c3c::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_93539(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_DictionaryEntry_vector_u8(__first2);
        let a_3 = raw_hash_set_939e_iterator::op_deref(&raw const __first1);
        allocator_traits_a3f5::construct_371e(*__alloc, a_2, a_3);
        raw_hash_set_939e_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_93a5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0bf1(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    mut __first1: *const DictionaryEntry_vector_u8,
    __last1: *const DictionaryEntry_vector_u8,
    mut __first2: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_93a5);
    __make_exception_guard_e744(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3c3c::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_a3f5::construct_371e(*__alloc, __to_address_DictionaryEntry_vector_u8(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_93a5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6eea(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    mut __first1: raw_hash_set_ea0c_iterator,
    __last1: raw_hash_set_ea0c_iterator,
    mut __first2: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2cc0);
    __make_exception_guard_1a9c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_22c7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_8989f(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_DictionaryEntry_vector_u16(__first2);
        let a_3 = raw_hash_set_ea0c_iterator::op_deref(&raw const __first1);
        allocator_traits_f0ef::construct_6f91(*__alloc, a_2, a_3);
        raw_hash_set_ea0c_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2cc0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_78cb(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    mut __first1: *const DictionaryEntry_vector_u16,
    __last1: *const DictionaryEntry_vector_u16,
    mut __first2: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2cc0);
    __make_exception_guard_1a9c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_22c7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f0ef::construct_6f91(*__alloc, __to_address_DictionaryEntry_vector_u16(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2cc0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_41a5(
    __alloc: *mut allocator_StateTransition,
    mut __first1: *const RegexpDFA_State_StateTransition,
    __last1: *const RegexpDFA_State_StateTransition,
    mut __first2: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f11e);
    __make_exception_guard_b9ac(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8258::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_StateTransition::construct_StateTransition_1593(
            *__alloc,
            __to_address_StateTransition(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f11e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_State_0d71(
    __alloc: *mut __Cr_allocator_State_8f3d0,
    mut __first1: *const RegexpDFA_State,
    __last1: *const RegexpDFA_State,
    mut __first2: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b7d2);
    __make_exception_guard_cb58(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_State_State_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_State::construct_State_State_ref_0(*__alloc, __to_address_State(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b7d2::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8f0f(
    __alloc: *mut allocator_ASTNode,
    mut __first1: *const ASTNode,
    __last1: *const ASTNode,
    mut __first2: *mut ASTNode,
) -> *mut ASTNode {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_370f);
    __make_exception_guard_1bb5(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_ASTNode::construct_ASTNode_ASTNode_ref_0(
            *__alloc,
            __to_address_ASTNode(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_370f::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c217(
    __alloc: *mut allocator_IRObject,
    mut __first1: *const IRObject,
    __last1: *const IRObject,
    mut __first2: *mut IRObject,
) -> *mut IRObject {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f9c2);
    __make_exception_guard_1c3e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_IRObject::__Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_09b2e(*__alloc, __to_address_IRObject(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f9c2::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_9639(
    __alloc: *mut allocator_i32,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_19c7);
    __make_exception_guard_70df(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_13617(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_i32(__first2);
        let p_3 = raw_hash_set_FlatHashSetPolicy_u32_iterator::op_deref(&raw const __first1);
        allocator_traits_allocator_i32::__Cr_construct_i32_u32_ref_0_allocator_i32_ref_i32_ptr_u32_ref_361_b2c97(
            *__alloc, a_2, *p_3,
        );
        raw_hash_set_FlatHashSetPolicy_u32_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_19c7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_e6b1(
    __alloc: *mut allocator_i32,
    mut __first1: SparseBitVector_Iterator_,
    __last1: SparseBitVector_Iterator_,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_19c7);
    __make_exception_guard_70df(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1.op_ne(__last1) {
        allocator_traits_allocator_i32::construct_i32_i32_0(*__alloc, __to_address_i32(__first2), __first1.op_deref());
        SparseBitVector_Iterator_::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_19c7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e5fd(
    __alloc: *mut allocator_list_CopyableAny,
    mut __first1: *const list_CopyableAny,
    __last1: *const list_CopyableAny,
    mut __first2: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_9e48);
    __make_exception_guard_4664(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4c28::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_list_CopyableAny::construct_list_CopyableAny_6ecf(
            *__alloc,
            __to_address_list_CopyableAny(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_9e48::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7e59(
    __alloc: *mut allocator_list_ElementOfImplCorpusType,
    mut __first1: *const list_ElementOfImplCorpusType,
    __last1: *const list_ElementOfImplCorpusType,
    mut __first2: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_33b9);
    __make_exception_guard_57c6(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_83f7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ae3e::construct_e448(*__alloc, __to_address_list_ElementOfImplCorpusType(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_33b9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_34b3(
    __alloc: *mut allocator_list_i32,
    mut __first1: *const list_i32,
    __last1: *const list_i32,
    mut __first2: *mut list_i32,
) -> *mut list_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_9e78);
    __make_exception_guard_c4a8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_list_i32::construct_list_i32_list_i32_ref_0(
            *__alloc,
            __to_address_list_i32(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_9e78::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e077(
    __alloc: *mut allocator_list_tuple_i8,
    mut __first1: *const list_tuple_i8,
    __last1: *const list_tuple_i8,
    mut __first2: *mut list_tuple_i8,
) -> *mut list_tuple_i8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0b01);
    __make_exception_guard_0a78(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ae96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_list_tuple_i8::construct_list_tuple_i8_28f2(
            *__alloc,
            __to_address_list_tuple_i8(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0b01::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_db9e(
    __alloc: *mut allocator_5308,
    mut __first1: *const list_db77,
    __last1: *const list_db77,
    mut __first2: *mut list_db77,
) -> *mut list_db77 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b929);
    __make_exception_guard_da1b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_719b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_03e2::construct_fca0(*__alloc, __to_address_f766(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b929::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6b9e(
    __alloc: *mut allocator_8761,
    mut __first1: *const list_tuple_ElementOfImplCorpusType_u8,
    __last1: *const list_tuple_ElementOfImplCorpusType_u8,
    mut __first2: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6c67);
    __make_exception_guard_50f7(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_57ae::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_8be0::construct_5d61(*__alloc, __to_address_46df(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6c67::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b28e(
    __alloc: *mut allocator_1143,
    mut __first1: *const list_6dd3,
    __last1: *const list_6dd3,
    mut __first2: *mut list_6dd3,
) -> *mut list_6dd3 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_84bd);
    __make_exception_guard_fbb4(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ab69::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f6d8::construct_71f6(*__alloc, __to_address_b075(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_84bd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7c3a(
    __alloc: *mut allocator_list_tuple_string_CopyableAny,
    mut __first1: *const list_tuple_string_CopyableAny,
    __last1: *const list_tuple_string_CopyableAny,
    mut __first2: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_be10);
    __make_exception_guard_75eb(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b2e8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f3f2::construct_b2ec(*__alloc, __to_address_list_tuple_string_CopyableAny(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_be10::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b1d4(
    __alloc: *mut allocator_a590,
    mut __first1: *const list_ff33,
    __last1: *const list_ff33,
    mut __first2: *mut list_ff33,
) -> *mut list_ff33 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_13be);
    __make_exception_guard_c252(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8cfe::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_6c13::construct_3eb2(*__alloc, __to_address_1e71(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_13be::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5695(
    __alloc: *mut allocator_cf61,
    mut __first1: *const list_98dd,
    __last1: *const list_98dd,
    mut __first2: *mut list_98dd,
) -> *mut list_98dd {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f21d);
    __make_exception_guard_2f26(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a6d2::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_6738::construct_9279(*__alloc, __to_address_82d3(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f21d::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_690f(
    __alloc: *mut allocator_8216,
    mut __first1: *const list_c7b7,
    __last1: *const list_c7b7,
    mut __first2: *mut list_c7b7,
) -> *mut list_c7b7 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_72d3);
    __make_exception_guard_5c6c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0863::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_d844::construct_f593(*__alloc, __to_address_cc72(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_72d3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fe58(
    __alloc: *mut allocator_eac5,
    mut __first1: *const list_c801,
    __last1: *const list_c801,
    mut __first2: *mut list_c801,
) -> *mut list_c801 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a5e5);
    __make_exception_guard_c227(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b661::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_010a::construct_95e7(*__alloc, __to_address_1841(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a5e5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_657b(
    __alloc: *mut allocator_b34d,
    mut __first1: *const list_tuple_u8_ElementOfImplCorpusType,
    __last1: *const list_tuple_u8_ElementOfImplCorpusType,
    mut __first2: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0113);
    __make_exception_guard_cdb1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_eb5d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_093e::construct_63df(*__alloc, __to_address_8c6b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0113::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ec9b(
    __alloc: *mut allocator_d288,
    mut __first1: *const list_24c3,
    __last1: *const list_24c3,
    mut __first2: *mut list_24c3,
) -> *mut list_24c3 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_34f5);
    __make_exception_guard_84ef(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_bc38::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7a50::construct_cb08(*__alloc, __to_address_da29(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_34f5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f782(
    __alloc: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
    mut __first1: *const pair_const_i8_ptr_const_i8_ptr,
    __last1: *const pair_const_i8_ptr_const_i8_ptr,
    mut __first2: *mut pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_9bdb);
    __make_exception_guard_9a16(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9f2a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_3b17::construct_51c7(
            *__alloc,
            __to_address_pair_const_i8_ptr_const_i8_ptr(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_9bdb::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5f5e(
    __alloc: *mut allocator_pair_const_UseCounterFeature_i32,
    mut __first1: *const pair_const_UseCounterFeature_i32,
    __last1: *const pair_const_UseCounterFeature_i32,
    mut __first2: *mut pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e8eb);
    __make_exception_guard_ed08(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_cda7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_4953::construct_ee3e(
            *__alloc,
            __to_address_pair_const_UseCounterFeature_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e8eb::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0a57(
    __alloc: *mut allocator_pair_f64_usize,
    mut __first1: *const pair_f64_usize,
    __last1: *const pair_f64_usize,
    mut __first2: *mut pair_f64_usize,
) -> *mut pair_f64_usize {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6fe8);
    __make_exception_guard_9566(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a0bb::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_f64_usize::construct_pair_f64_usize_82e3(
            *__alloc,
            __to_address_pair_f64_usize(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6fe8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8a79(
    __alloc: *mut allocator_pair_string_usize,
    mut __first1: *const pair_string_usize,
    __last1: *const pair_string_usize,
    mut __first2: *mut pair_string_usize,
) -> *mut pair_string_usize {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_fe1c);
    __make_exception_guard_beae(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8c5e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_usize::construct_2f93(
            *__alloc,
            __to_address_pair_string_usize(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_fe1c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c69d(
    __alloc: *mut allocator_pair_string_ByteSize,
    mut __first1: *const pair_string_ByteSize,
    __last1: *const pair_string_ByteSize,
    mut __first2: *mut pair_string_ByteSize,
) -> *mut pair_string_ByteSize {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ca4b);
    __make_exception_guard_a795(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8853::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_ByteSize::construct_c342(
            *__alloc,
            __to_address_pair_string_ByteSize(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ca4b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c35e(
    __alloc: *mut allocator_pair_vector_i32_vector_i32,
    mut __first1: *const pair_vector_i32_vector_i32,
    __last1: *const pair_vector_i32_vector_i32,
    mut __first2: *mut pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f888);
    __make_exception_guard_d391(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7005::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_4dcf::construct_c6c1(*__alloc, __to_address_pair_vector_i32_vector_i32(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f888::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2599(
    __alloc: *mut allocator_faa9,
    mut __first1: *const pair_3bd7,
    __last1: *const pair_3bd7,
    mut __first2: *mut pair_3bd7,
) -> *mut pair_3bd7 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_60b3);
    __make_exception_guard_43de(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e991::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_8c8a::construct_1e9c(*__alloc, __to_address_643e(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_60b3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_107f(
    __alloc: *mut allocator_string_view,
    mut __first1: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    __last1: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    mut __first2: *mut string_view,
) -> *mut string_view {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_80e0);
    __make_exception_guard_77f0(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_23b1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_string_view::construct_string_view_raw_view_ref_0(
            *__alloc,
            __to_address_string_view(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_80e0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d57a(
    __alloc: *mut allocator_tuple_bool,
    mut __first1: *const tuple_bool,
    __last1: *const tuple_bool,
    mut __first2: *mut tuple_bool,
) -> *mut tuple_bool {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6343);
    __make_exception_guard_eff8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3036::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_bool::construct_tuple_bool_tuple_bool_ref_0(
            *__alloc,
            __to_address_tuple_bool(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6343::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ae5d(
    __alloc: *mut allocator_tuple_i8,
    mut __first1: *const tuple_i8,
    __last1: *const tuple_i8,
    mut __first2: *mut tuple_i8,
) -> *mut tuple_i8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f075);
    __make_exception_guard_1877(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_tuple_i8_tuple_i8_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_i8::construct_tuple_i8_tuple_i8_ref_0(
            *__alloc,
            __to_address_tuple_i8(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f075::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ae55(
    __alloc: *mut allocator_tuple_const_i8_ptr_i32,
    mut __first1: *const tuple_const_i8_ptr_i32,
    __last1: *const tuple_const_i8_ptr_i32,
    mut __first2: *mut tuple_const_i8_ptr_i32,
) -> *mut tuple_const_i8_ptr_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_692d);
    __make_exception_guard_723c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1f30::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_const_i8_ptr_i32::construct_ed3f(
            *__alloc,
            __to_address_tuple_const_i8_ptr_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_692d::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8d87(
    __alloc: *mut allocator_tuple_f64,
    mut __first1: *const tuple_f64,
    __last1: *const tuple_f64,
    mut __first2: *mut tuple_f64,
) -> *mut tuple_f64 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_03ea);
    __make_exception_guard_0f72(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_89f9::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_f64::construct_tuple_f64_tuple_f64_ref_0(
            *__alloc,
            __to_address_tuple_f64(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_03ea::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f522(
    __alloc: *mut allocator_df65,
    mut __first1: *const tuple_CopyableAny_7dda,
    __last1: *const tuple_CopyableAny_7dda,
    mut __first2: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e884);
    __make_exception_guard_5447(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_89c1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f9ec::construct_fd2b(*__alloc, __to_address_4b13(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e884::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4e7c(
    __alloc: *mut allocator_0c54,
    mut __first1: *const tuple_CopyableAny_aefe,
    __last1: *const tuple_CopyableAny_aefe,
    mut __first2: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0ecb);
    __make_exception_guard_0d17(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_f755::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_c6ee::construct_06de(*__alloc, __to_address_87f1(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0ecb::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fe52(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    mut __first1: *const tuple_CopyableAny_CopyableAny,
    __last1: *const tuple_CopyableAny_CopyableAny,
    mut __first2: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_27e3);
    __make_exception_guard_8798(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_620e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_c2ef::construct_d7bd(*__alloc, __to_address_tuple_CopyableAny_CopyableAny(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_27e3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7dac(
    __alloc: *mut allocator_tuple_CopyableAny,
    mut __first1: *const tuple_CopyableAny,
    __last1: *const tuple_CopyableAny,
    mut __first2: *mut tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1be5);
    __make_exception_guard_3301(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c61f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_CopyableAny::construct_76cd(
            *__alloc,
            __to_address_tuple_CopyableAny(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1be5::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f283(
    __alloc: *mut allocator_a6e7,
    mut __first1: *const tuple_b38f,
    __last1: *const tuple_b38f,
    mut __first2: *mut tuple_b38f,
) -> *mut tuple_b38f {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4219);
    __make_exception_guard_47c0(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ce5a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7765::construct_716b(*__alloc, __to_address_928f(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4219::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4954(
    __alloc: *mut allocator_cd9a,
    mut __first1: *const tuple_1705,
    __last1: *const tuple_1705,
    mut __first2: *mut tuple_1705,
) -> *mut tuple_1705 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3b70);
    __make_exception_guard_94be(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7eda::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_a6b7::construct_dadf(*__alloc, __to_address_3b1b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3b70::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8c2c(
    __alloc: *mut allocator_d5ef,
    mut __first1: *const tuple_c20e,
    __last1: *const tuple_c20e,
    mut __first2: *mut tuple_c20e,
) -> *mut tuple_c20e {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_44ea);
    __make_exception_guard_cc6c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8b8b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_802f::construct_0676(*__alloc, __to_address_4a46(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_44ea::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76de(
    __alloc: *mut allocator_b739,
    mut __first1: *const tuple_5abf,
    __last1: *const tuple_5abf,
    mut __first2: *mut tuple_5abf,
) -> *mut tuple_5abf {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ac9a);
    __make_exception_guard_cc61(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_51b3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_4b9e::construct_351a(*__alloc, __to_address_d7e9(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ac9a::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9fe1(
    __alloc: *mut allocator_7c77,
    mut __first1: *const tuple_8723,
    __last1: *const tuple_8723,
    mut __first2: *mut tuple_8723,
) -> *mut tuple_8723 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_190e);
    __make_exception_guard_ad66(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5553::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_c2b1::construct_00d0(*__alloc, __to_address_a1f4(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_190e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f77f(
    __alloc: *mut allocator_2225,
    mut __first1: *const tuple_59c5,
    __last1: *const tuple_59c5,
    mut __first2: *mut tuple_59c5,
) -> *mut tuple_59c5 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_4bfd);
    __make_exception_guard_325b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0dd9::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_9f84::construct_140f(*__alloc, __to_address_7c26(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_4bfd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c8ba(
    __alloc: *mut allocator_2503,
    mut __first1: *const tuple_cefd,
    __last1: *const tuple_cefd,
    mut __first2: *mut tuple_cefd,
) -> *mut tuple_cefd {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_bf26);
    __make_exception_guard_5e17(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d467::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ecd2::construct_a095(*__alloc, __to_address_df81(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_bf26::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_57a7(
    __alloc: *mut allocator_36b4,
    mut __first1: *const tuple_225c,
    __last1: *const tuple_225c,
    mut __first2: *mut tuple_225c,
) -> *mut tuple_225c {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_8d8b);
    __make_exception_guard_b8bd(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_10f5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f7e8::construct_1e58(*__alloc, __to_address_f38d(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_8d8b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_64d8(
    __alloc: *mut allocator_7137,
    mut __first1: *const tuple_292b,
    __last1: *const tuple_292b,
    mut __first2: *mut tuple_292b,
) -> *mut tuple_292b {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1739);
    __make_exception_guard_fdcc(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_dc4d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_356e::construct_dbc5(*__alloc, __to_address_b568(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1739::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cc73(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType_u8,
    mut __first1: *const tuple_ElementOfImplCorpusType_u8,
    __last1: *const tuple_ElementOfImplCorpusType_u8,
    mut __first2: *mut tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_3964);
    __make_exception_guard_768a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1aa0::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_24e9::construct_a8fa(
            *__alloc,
            __to_address_tuple_ElementOfImplCorpusType_u8(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_3964::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_87b8(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType,
    mut __first1: *const tuple_ElementOfImplCorpusType,
    __last1: *const tuple_ElementOfImplCorpusType,
    mut __first2: *mut tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_5064);
    __make_exception_guard_061b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d0c0::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_c93b::construct_c72a(
            *__alloc,
            __to_address_tuple_ElementOfImplCorpusType(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_5064::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_eb59(
    __alloc: *mut allocator_dc00,
    mut __first1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __last1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    mut __first2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_7563);
    __make_exception_guard_2d57(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9776::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_1aef::construct_ba98(*__alloc, __to_address_1d37(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_7563::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9799(
    __alloc: *mut allocator_tuple_i32_i32_tuple_i32,
    mut __first1: *const tuple_i32_i32_tuple_i32,
    __last1: *const tuple_i32_i32_tuple_i32,
    mut __first2: *mut tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_09ac);
    __make_exception_guard_a383(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9365::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_c21a::construct_143e(*__alloc, __to_address_tuple_i32_i32_tuple_i32(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_09ac::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d296(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8_bool,
    mut __first1: *const tuple_i32_i32_vector_u8_bool,
    __last1: *const tuple_i32_i32_vector_u8_bool,
    mut __first2: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e7a9);
    __make_exception_guard_3ec1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9b48::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_fdee::construct_bdc1(*__alloc, __to_address_tuple_i32_i32_vector_u8_bool(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e7a9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_641d(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8,
    mut __first1: *const tuple_i32_i32_vector_u8,
    __last1: *const tuple_i32_i32_vector_u8,
    mut __first2: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_df5d);
    __make_exception_guard_24de(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_64bd::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7082::construct_8d88(*__alloc, __to_address_tuple_i32_i32_vector_u8(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_df5d::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d369(
    __alloc: *mut allocator_tuple_i32,
    mut __first1: *const tuple_i32,
    __last1: *const tuple_i32,
    mut __first2: *mut tuple_i32,
) -> *mut tuple_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_7968);
    __make_exception_guard_75a1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9e43::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_i32::construct_tuple_i32_tuple_i32_ref_0(
            *__alloc,
            __to_address_tuple_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_7968::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_75fc(
    __alloc: *mut allocator_tuple_array_i32_4,
    mut __first1: *const tuple_array_i32_4,
    __last1: *const tuple_array_i32_4,
    mut __first2: *mut tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2dc7);
    __make_exception_guard_4428(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7da3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_array_i32_4::construct_c2e2(
            *__alloc,
            __to_address_tuple_array_i32_4(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2dc7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c5d(
    __alloc: *mut allocator_tuple_list_CopyableAny,
    mut __first1: *const tuple_list_CopyableAny,
    __last1: *const tuple_list_CopyableAny,
    mut __first2: *mut tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b3c6);
    __make_exception_guard_1687(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7c13::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_list_CopyableAny::construct_1c55(
            *__alloc,
            __to_address_tuple_list_CopyableAny(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b3c6::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5879(
    __alloc: *mut allocator_tuple_list_i32_list_i32,
    mut __first1: *const tuple_list_i32_list_i32,
    __last1: *const tuple_list_i32_list_i32,
    mut __first2: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2756);
    __make_exception_guard_98fd(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2f12::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_2800::construct_5f79(*__alloc, __to_address_tuple_list_i32_list_i32(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2756::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ef55(
    __alloc: *mut allocator_d7fb,
    mut __first1: *const tuple_fff1,
    __last1: *const tuple_fff1,
    mut __first2: *mut tuple_fff1,
) -> *mut tuple_fff1 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_8e91);
    __make_exception_guard_d24a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8081::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_453f::construct_835a(*__alloc, __to_address_73c7(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_8e91::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d550(
    __alloc: *mut allocator_24fb,
    mut __first1: *const tuple_list_tuple_string_CopyableAny,
    __last1: *const tuple_list_tuple_string_CopyableAny,
    mut __first2: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_90d6);
    __make_exception_guard_3f9d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_13d7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_00ca::construct_7f51(*__alloc, __to_address_1d9b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_90d6::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76fe(
    __alloc: *mut allocator_dde4,
    mut __first1: *const tuple_4b37,
    __last1: *const tuple_4b37,
    mut __first2: *mut tuple_4b37,
) -> *mut tuple_4b37 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_fae8);
    __make_exception_guard_8c91(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b003::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_a4e9::construct_ee7e(*__alloc, __to_address_f526(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_fae8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_451f(
    __alloc: *mut allocator_07af,
    mut __first1: *const tuple_7018,
    __last1: *const tuple_7018,
    mut __first2: *mut tuple_7018,
) -> *mut tuple_7018 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_301c);
    __make_exception_guard_96bd(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9335::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7e6f::construct_600d(*__alloc, __to_address_9387(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_301c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6d0b(
    __alloc: *mut allocator_1f0c,
    mut __first1: *const tuple_a178,
    __last1: *const tuple_a178,
    mut __first2: *mut tuple_a178,
) -> *mut tuple_a178 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_c7cb);
    __make_exception_guard_b82d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2d4f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_b670::construct_cbbc(*__alloc, __to_address_dbbd(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_c7cb::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d2bc(
    __alloc: *mut allocator_4b70,
    mut __first1: *const tuple_5bd2,
    __last1: *const tuple_5bd2,
    mut __first2: *mut tuple_5bd2,
) -> *mut tuple_5bd2 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_9b6b);
    __make_exception_guard_686d(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_beaa::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_058e::construct_0339(*__alloc, __to_address_50c8(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_9b6b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_54d6(
    __alloc: *mut allocator_63d3,
    mut __first1: *const tuple_44cc,
    __last1: *const tuple_44cc,
    mut __first2: *mut tuple_44cc,
) -> *mut tuple_44cc {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_89ac);
    __make_exception_guard_e36c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e8bc::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ff4b::construct_0b1d(*__alloc, __to_address_de57(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_89ac::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cd3b(
    __alloc: *mut allocator_tuple_string_CopyableAny,
    mut __first1: *const tuple_string_CopyableAny,
    __last1: *const tuple_string_CopyableAny,
    mut __first2: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_56f3);
    __make_exception_guard_52cc(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4c2f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_8f5b::construct_b5f0(*__alloc, __to_address_tuple_string_CopyableAny(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_56f3::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_77f2(
    __alloc: *mut allocator_tuple_string_string,
    mut __first1: *const tuple_string_string,
    __last1: *const tuple_string_string,
    mut __first2: *mut tuple_string_string,
) -> *mut tuple_string_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_451c);
    __make_exception_guard_e536(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d8c1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_string_string::construct_cd9a(
            *__alloc,
            __to_address_tuple_string_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_451c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8e43(
    __alloc: *mut allocator_tuple_string,
    mut __first1: *const tuple_string,
    __last1: *const tuple_string,
    mut __first2: *mut tuple_string,
) -> *mut tuple_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_450e);
    __make_exception_guard_d9eb(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_906e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_string::construct_tuple_string_tuple_string_ref_0(
            *__alloc,
            __to_address_tuple_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_450e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b4dc(
    __alloc: *mut allocator_2c53,
    mut __first1: *const tuple_8356,
    __last1: *const tuple_8356,
    mut __first2: *mut tuple_8356,
) -> *mut tuple_8356 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1873);
    __make_exception_guard_00ad(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1cd5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_d037::construct_1705(*__alloc, __to_address_15ea(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1873::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d041(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    mut __first1: *const tuple_tuple_CopyableAny,
    __last1: *const tuple_tuple_CopyableAny,
    mut __first2: *mut tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f5df);
    __make_exception_guard_2728(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1794::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f319::construct_2368(*__alloc, __to_address_tuple_tuple_CopyableAny(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f5df::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_05b2(
    __alloc: *mut allocator_419f,
    mut __first1: *const tuple_tuple_ElementOfImplCorpusType,
    __last1: *const tuple_tuple_ElementOfImplCorpusType,
    mut __first2: *mut tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1a9e);
    __make_exception_guard_78eb(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_f5ad::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_6c44::construct_6fb1(*__alloc, __to_address_a88f(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1a9e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ca9c(
    __alloc: *mut allocator_2ed2,
    mut __first1: *const tuple_59d1,
    __last1: *const tuple_59d1,
    mut __first2: *mut tuple_59d1,
) -> *mut tuple_59d1 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e5c2);
    __make_exception_guard_9a0b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8c1b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        __Cr_allocator_traits_f702_ff702::construct_e241(*__alloc, __to_address_25e9(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e5c2::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8dae(
    __alloc: *mut allocator_2980,
    mut __first1: *const tuple_07ea,
    __last1: *const tuple_07ea,
    mut __first2: *mut tuple_07ea,
) -> *mut tuple_07ea {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1fd0);
    __make_exception_guard_0a0c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d103::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_1ab5::construct_99d4(*__alloc, __to_address_9c7b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1fd0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_222e(
    __alloc: *mut allocator_356a,
    mut __first1: *const tuple_e895,
    __last1: *const tuple_e895,
    mut __first2: *mut tuple_e895,
) -> *mut tuple_e895 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6965);
    __make_exception_guard_a46b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_893e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7b2e::construct_4729(*__alloc, __to_address_45ff(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6965::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_29c3(
    __alloc: *mut allocator_72b9,
    mut __first1: *const tuple_7caf,
    __last1: *const tuple_7caf,
    mut __first2: *mut tuple_7caf,
) -> *mut tuple_7caf {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f57b);
    __make_exception_guard_19a0(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_63e7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_450d::construct_0b69(*__alloc, __to_address_7adf(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f57b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6c7e(
    __alloc: *mut allocator_11ad,
    mut __first1: *const tuple_8365,
    __last1: *const tuple_8365,
    mut __first2: *mut tuple_8365,
) -> *mut tuple_8365 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a6c4);
    __make_exception_guard_22c8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9321::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_89aa::construct_ff0b(*__alloc, __to_address_1c4f(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a6c4::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_783f(
    __alloc: *mut allocator_cdb2,
    mut __first1: *const tuple_d73d,
    __last1: *const tuple_d73d,
    mut __first2: *mut tuple_d73d,
) -> *mut tuple_d73d {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_f950);
    __make_exception_guard_02ef(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_00c8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_3276::construct_0e9b(*__alloc, __to_address_96c8(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_f950::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_98a3(
    __alloc: *mut allocator_d625,
    mut __first1: *const tuple_f893,
    __last1: *const tuple_f893,
    mut __first2: *mut tuple_f893,
) -> *mut tuple_f893 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_7ffa);
    __make_exception_guard_474c(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5cbb::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_74ff::construct_ae15(*__alloc, __to_address_ec60(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_7ffa::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0e33(
    __alloc: *mut allocator_tuple_variant_Flag_Flag,
    mut __first1: *const tuple_variant_Flag_Flag,
    __last1: *const tuple_variant_Flag_Flag,
    mut __first2: *mut tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1413);
    __make_exception_guard_a534(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_63d1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_b623::construct_d4bf(*__alloc, __to_address_tuple_variant_Flag_Flag(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1413::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c1e9(
    __alloc: *mut allocator_tuple_vector_i32_i32,
    mut __first1: *const tuple_vector_i32_i32,
    __last1: *const tuple_vector_i32_i32,
    mut __first2: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_fa26);
    __make_exception_guard_5144(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d6ec::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_vector_i32_i32::construct_7829(
            *__alloc,
            __to_address_tuple_vector_i32_i32(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_fa26::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8a81(
    __alloc: *mut allocator_tuple_u8_ElementOfImplCorpusType,
    mut __first1: *const tuple_u8_ElementOfImplCorpusType,
    __last1: *const tuple_u8_ElementOfImplCorpusType,
    mut __first2: *mut tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_c777);
    __make_exception_guard_f8dc(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_846c::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_40bb::construct_1711(
            *__alloc,
            __to_address_tuple_u8_ElementOfImplCorpusType(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_c777::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bab5(
    __alloc: *mut allocator_tuple_u32,
    mut __first1: *const tuple_u32,
    __last1: *const tuple_u32,
    mut __first2: *mut tuple_u32,
) -> *mut tuple_u32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_7cd8);
    __make_exception_guard_f3a8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0e1a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_u32::construct_tuple_u32_tuple_u32_ref_0(
            *__alloc,
            __to_address_tuple_u32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_7cd8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_67a5(
    __alloc: *mut allocator_32cd,
    mut __first1: *const variant_CopyableAny_dc04,
    __last1: *const variant_CopyableAny_dc04,
    mut __first2: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_845b);
    __make_exception_guard_df89(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c3e3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_fc9a::construct_fb1c(*__alloc, __to_address_4e9b(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_845b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3fbf(
    __alloc: *mut allocator_a290,
    mut __first1: *const variant_CopyableAny_f486,
    __last1: *const variant_CopyableAny_f486,
    mut __first2: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_808a);
    __make_exception_guard_8d3e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_68ab::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_b355::construct_abcb(*__alloc, __to_address_4ca7(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_808a::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e9e5(
    __alloc: *mut allocator_6ab5,
    mut __first1: *const variant_ede0,
    __last1: *const variant_ede0,
    mut __first2: *mut variant_ede0,
) -> *mut variant_ede0 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0d6c);
    __make_exception_guard_790e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ab7a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_871c::construct_9508(*__alloc, __to_address_9f50(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0d6c::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0f34(
    __alloc: *mut allocator_aca7,
    mut __first1: *const variant_d3fa,
    __last1: *const variant_d3fa,
    mut __first2: *mut variant_d3fa,
) -> *mut variant_d3fa {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0176);
    __make_exception_guard_46e4(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2329::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_7d3b::construct_7c17(*__alloc, __to_address_1a79(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0176::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3305(
    __alloc: *mut allocator_c0b9,
    mut __first1: *const variant_e1d0,
    __last1: *const variant_e1d0,
    mut __first2: *mut variant_e1d0,
) -> *mut variant_e1d0 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_281a);
    __make_exception_guard_d863(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4fa2::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ce48::construct_a138(*__alloc, __to_address_a8fa(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_281a::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_64ea(
    __alloc: *mut allocator_d56d,
    mut __first1: *const variant_09ab,
    __last1: *const variant_09ab,
    mut __first2: *mut variant_09ab,
) -> *mut variant_09ab {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2e54);
    __make_exception_guard_fd24(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5c43::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_9370::construct_3649(*__alloc, __to_address_f346(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2e54::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_18ae(
    __alloc: *mut allocator_856f,
    mut __first1: *const variant_00fe,
    __last1: *const variant_00fe,
    mut __first2: *mut variant_00fe,
) -> *mut variant_00fe {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ce6b);
    __make_exception_guard_e67f(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6314::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_6ccf::construct_f252(*__alloc, __to_address_9434(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ce6b::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_dde1(
    __alloc: *mut allocator_1975,
    mut __first1: *const variant_37e9,
    __last1: *const variant_37e9,
    mut __first2: *mut variant_37e9,
) -> *mut variant_37e9 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b3f8);
    __make_exception_guard_daff(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d947::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_4df1::construct_6910(*__alloc, __to_address_2ca4(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b3f8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7fff(
    __alloc: *mut allocator_f876,
    mut __first1: *const variant_1f78,
    __last1: *const variant_1f78,
    mut __first2: *mut variant_1f78,
) -> *mut variant_1f78 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a7f8);
    __make_exception_guard_3678(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8d33::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_a7eb::construct_4077(*__alloc, __to_address_b1c4(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a7f8::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_762d(
    __alloc: *mut allocator_vector_Edge,
    mut __first1: *const vector_Edge,
    __last1: *const vector_Edge,
    mut __first2: *mut vector_Edge,
) -> *mut vector_Edge {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_893d);
    __make_exception_guard_d095(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8f5f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_Edge::construct_vector_Edge_vector_Edge_ref_0(
            *__alloc,
            __to_address_vector_Edge(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_893d::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_65c1(
    __alloc: *mut allocator_vector_i32,
    mut __first1: *const vector_i32,
    __last1: *const vector_i32,
    mut __first2: *mut vector_i32,
) -> *mut vector_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_e289);
    __make_exception_guard_9962(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_35db::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_i32::construct_vector_i32_vector_i32_ref_0(
            *__alloc,
            __to_address_vector_i32(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_e289::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_14e9(
    __alloc: *mut allocator_vector_string,
    mut __first1: *const vector_string,
    __last1: *const vector_string,
    mut __first2: *mut vector_string,
) -> *mut vector_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_afbd);
    __make_exception_guard_6748(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1653::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_string::construct_vector_string_8655(
            *__alloc,
            __to_address_vector_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_afbd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_00a2(
    __alloc: *mut allocator_Matcher_Node_ptr,
    mut __first1: *const Matcher_Node_ptr,
    __last1: *const Matcher_Node_ptr,
    mut __first2: *mut Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_d830);
    __make_exception_guard_ac04(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_770f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_cd36(
            *__alloc,
            __to_address_Matcher_Node_ptr(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_d830::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_6667(
    __alloc: *mut allocator_u8,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_df64);
    __make_exception_guard_6ef1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_ed889(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_u8(__first2);
        let p_3 = raw_hash_set_FlatHashSetPolicy_u8_iterator::op_deref(&raw const __first1);
        allocator_traits_allocator_u8::__Cr_construct_u8_u8_ref_0_allocator_u8_ref_u8_ptr_u8_ref_361_eea32(
            *__alloc, a_2, *p_3,
        );
        raw_hash_set_FlatHashSetPolicy_u8_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_df64::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u32_23db(
    __alloc: *mut allocator_u32,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    mut __first2: *mut u32,
) -> *mut u32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0267);
    __make_exception_guard_e52b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u32_u32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_13617(&raw const __first1, &raw const __last1) {
        let a_2 = __to_address_u32(__first2);
        let p_3 = raw_hash_set_FlatHashSetPolicy_u32_iterator::op_deref(&raw const __first1);
        allocator_traits_allocator_u32::__Cr_construct_u32_u32_ref_0_allocator_u32_ref_u32_ptr_u32_ref_361_1d6b8(
            *__alloc, a_2, *p_3,
        );
        raw_hash_set_FlatHashSetPolicy_u32_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0267::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_27ae(
    __alloc: *mut __Cr_allocator_u16_52d2b,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_51c1);
    __make_exception_guard_da67(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2b836(&raw const __first1, &raw const __last1) {
        let a_2 = __Cr___to_address_u16_u16_ptr_141_82f08(__first2);
        let p_3 = raw_hash_set_FlatHashSetPolicy_u16_iterator::op_deref(&raw const __first1);
        __Cr_allocator_traits_allocator_u16_78224::construct_u16_u16_ref_0(*__alloc, a_2, *p_3);
        raw_hash_set_FlatHashSetPolicy_u16_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_51c1::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_54f0(
    __alloc: *mut allocator_TestCaseData,
    mut __first1: *const TestCaseData,
    __last1: *const TestCaseData,
    mut __first2: *mut TestCaseData,
) -> *mut TestCaseData {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_ef10);
    __make_exception_guard_b43a(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3c96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_TestCaseData::construct_TestCaseData_TestCaseData_ref_0(
            *__alloc,
            __to_address_TestCaseData(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_ef10::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d9e5(
    __alloc: *mut allocator_BreakPoint,
    mut __first1: *const BreakHandler_BreakPoint,
    __last1: *const BreakHandler_BreakPoint,
    mut __first2: *mut BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_5b7d);
    __make_exception_guard_96fa(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9195::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_BreakPoint::construct_BreakPoint_BreakPoint_ref_0(
            *__alloc,
            __to_address_BreakPoint(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_5b7d::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4f42(
    __alloc: *mut allocator_BreakpointValues,
    mut __first1: *const CollectValuesBreakHandler_BreakpointValues,
    __last1: *const CollectValuesBreakHandler_BreakpointValues,
    mut __first2: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_53ad);
    __make_exception_guard_8014(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_cf76::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_BreakpointValues::construct_BreakpointValues_dde4(
            *__alloc,
            __to_address_BreakpointValues(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_53ad::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_844f(
    __alloc: *mut allocator_DebugSideTableEntry,
    mut __first1: *const DebugSideTableEntry,
    __last1: *const DebugSideTableEntry,
    mut __first2: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_37a4);
    __make_exception_guard_99c7(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5eb5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_DebugSideTableEntry::construct_e883(
            *__alloc,
            __to_address_DebugSideTableEntry(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_37a4::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6b04(
    __alloc: *mut allocator_RecursionGroup,
    mut __first1: *const RecursionGroup,
    __last1: *const RecursionGroup,
    mut __first2: *mut RecursionGroup,
) -> *mut RecursionGroup {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_0320);
    __make_exception_guard_0dc1(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8061::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_RecursionGroup::construct_RecursionGroup_7f18(
            *__alloc,
            __to_address_RecursionGroup(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_0320::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_be26(
    __alloc: *mut allocator_SubType,
    mut __first1: *const SubType,
    __last1: *const SubType,
    mut __first2: *mut SubType,
) -> *mut SubType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_a175);
    __make_exception_guard_95a8(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_SubType::construct_SubType_SubType_ref_0(
            *__alloc,
            __to_address_SubType(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_a175::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1356(
    p1: allocator_GenerationLimit,
    __first1: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last1: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __first2: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    copy_a7e4(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0cbe(
    p1: allocator_LastEdgeAndCounter,
    __first1: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last1: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __first2: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    copy_0862(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_725d(
    p1: allocator_OldLimit,
    __first1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __first2: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    copy_const_OldLimit_ptr_OldLimit_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_21c9(
    p1: allocator_YoungLimit,
    __first1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __first2: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    copy_bd1e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_allocator_i8_const_i8_i8_0_allocator_i8_ref_i8_ptr_i8_ptr_i8_ptr_355_e505b(
    p1: allocator_i8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
) -> *mut i8 {
    copy_const_i8_ptr_i8_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_152f(
    p1: allocator_CustomSpaceIndex,
    __first1: *const CustomSpaceIndex,
    __last1: *const CustomSpaceIndex,
    __first2: *mut CustomSpaceIndex,
) -> *mut CustomSpaceIndex {
    copy_5de9(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_f64_f64_f64_0(
    p1: allocator_f64,
    __first1: *mut f64,
    __last1: *mut f64,
    __first2: *mut f64,
) -> *mut f64 {
    copy_f64_ptr_f64_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9e38(
    p1: allocator_ElementOfImplCorpusType,
    __first1: *const ElementOfImplCorpusType,
    __last1: *const ElementOfImplCorpusType,
    __first2: *mut ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    copy_036d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Edge_const_Edge_Edge_0(
    p1: allocator_Edge,
    __first1: *const RegexpDFA_Edge,
    __last1: *const RegexpDFA_Edge,
    __first2: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    copy_const_Edge_ptr_Edge_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Edge_Edge_Edge_0(
    p1: allocator_Edge,
    __first1: *mut RegexpDFA_Edge,
    __last1: *mut RegexpDFA_Edge,
    __first2: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    copy_Edge_ptr_Edge_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_i32_i32_0(
    p1: allocator_i32,
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
) -> *mut i32 {
    copy_i32_ptr_i32_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i16_const_i16_i16_0(
    p1: allocator_i16,
    __first1: *const i16,
    __last1: *const i16,
    __first2: *mut i16,
) -> *mut i16 {
    copy_const_i16_ptr_i16_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_copy_impl_allocator_i8_const_i8_i8_0_allocator_i8_ref_i8_ptr_i8_ptr_i8_ptr_355_aa1ac(
    p1: crate::test_::unittests::copies::lib::__memory::allocator::allocator_i8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
) -> *mut i8 {
    crate::test_::unittests::copies::lib::__algorithm::copy::copy_const_i8_ptr_i8_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_db4c(
    p1: allocator_array_f64_8,
    __first1: *const array_f64_8,
    __last1: *const array_f64_8,
    __first2: *mut array_f64_8,
) -> *mut array_f64_8 {
    copy_e535(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_04f5(
    p1: allocator_array_f32_16,
    __first1: *const array_f32_16,
    __last1: *const array_f32_16,
    __first2: *mut array_f32_16,
) -> *mut array_f32_16 {
    copy_561e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3576(
    p1: allocator_array_f32_8,
    __first1: *const array_f32_8,
    __last1: *const array_f32_8,
    __first2: *mut array_f32_8,
) -> *mut array_f32_8 {
    copy_3f23(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5b73(
    p1: allocator_array_i32_4,
    __first1: *const array_i32_4,
    __last1: *const array_i32_4,
    __first2: *mut array_i32_4,
) -> *mut array_i32_4 {
    copy_85ce(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_967f(
    p1: allocator_array_i16_16,
    __first1: *const array_i16_16,
    __last1: *const array_i16_16,
    __first2: *mut array_i16_16,
) -> *mut array_i16_16 {
    copy_ea83(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8b97(
    p1: allocator_array_i8_32,
    __first1: *const array_i8_32,
    __last1: *const array_i8_32,
    __first2: *mut array_i8_32,
) -> *mut array_i8_32 {
    copy_2e1d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_eb62(
    p1: allocator_array_u8_16,
    __first1: *const array_u8_16,
    __last1: *const array_u8_16,
    __first2: *mut array_u8_16,
) -> *mut array_u8_16 {
    copy_2f0d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_be84(
    p1: allocator_array_u8_32,
    __first1: *const array_u8_32,
    __last1: *const array_u8_32,
    __first2: *mut array_u8_32,
) -> *mut array_u8_32 {
    copy_9d8a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d189(
    p1: allocator_array_usize_12,
    __first1: *const array_usize_12,
    __last1: *const array_usize_12,
    __first2: *mut array_usize_12,
) -> *mut array_usize_12 {
    copy_af47(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b723(
    p1: allocator_array_usize_4,
    __first1: *const array_usize_4,
    __last1: *const array_usize_4,
    __first2: *mut array_usize_4,
) -> *mut array_usize_4 {
    copy_0487(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fd8c(
    p1: allocator_array_usize_8,
    __first1: *const array_usize_8,
    __last1: *const array_usize_8,
    __first2: *mut array_usize_8,
) -> *mut array_usize_8 {
    copy_bf8e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7d61(
    p1: allocator_array_u16_16,
    __first1: *const array_u16_16,
    __last1: *const array_u16_16,
    __first2: *mut array_u16_16,
) -> *mut array_u16_16 {
    copy_a825(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6e56(
    p1: allocator_8ccc,
    __first1: *const variant_i8_ElementOfImplCorpusType,
    __last1: *const variant_i8_ElementOfImplCorpusType,
    __first2: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    copy_8ec7(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bd43(
    p1: allocator_39d9,
    __first1: *const variant_ElementOfImplCorpusType_i32,
    __last1: *const variant_ElementOfImplCorpusType_i32,
    __first2: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    copy_22ea(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_21ed(
    p1: allocator_e7a9,
    __first1: *const variant_ElementOfImplCorpusType_u32,
    __last1: *const variant_ElementOfImplCorpusType_u32,
    __first2: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    copy_6bbf(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8c59(
    p1: allocator_variant_Flag_Flag,
    __first1: *const variant_Flag_Flag,
    __last1: *const variant_Flag_Flag,
    __first2: *mut variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    copy_30a4(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5375(
    p1: allocator_DefaultExportKind,
    __first1: *const DefaultExportKind,
    __last1: *const DefaultExportKind,
    __first2: *mut DefaultExportKind,
) -> *mut DefaultExportKind {
    copy_75f0(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5627(
    p1: allocator_DriverActionKind,
    __first1: *const DriverActionKind,
    __last1: *const DriverActionKind,
    __first2: *mut DriverActionKind,
) -> *mut DriverActionKind {
    copy_17bc(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fdcb(
    p1: allocator_EdgeKind,
    __first1: *const EdgeKind,
    __last1: *const EdgeKind,
    __first2: *mut EdgeKind,
) -> *mut EdgeKind {
    copy_const_EdgeKind_ptr_EdgeKind_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_OpKind_c0c6(
    p1: allocator_OpKind,
    __first1: *const OpKind,
    __last1: *const OpKind,
    __first2: *mut OpKind,
) -> *mut OpKind {
    copy_const_OpKind_ptr_OpKind_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a15d(
    p1: allocator_SyntheticModuleKind,
    __first1: *const SyntheticModuleKind,
    __last1: *const SyntheticModuleKind,
    __first2: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    copy_f76d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3856(
    p1: allocator_ThenSettleKind,
    __first1: *const ThenSettleKind,
    __last1: *const ThenSettleKind,
    __first2: *mut ThenSettleKind,
) -> *mut ThenSettleKind {
    copy_da7f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_78c1(
    p1: allocator_WrapperKind,
    __first1: *const WrapperKind,
    __last1: *const WrapperKind,
    __first2: *mut WrapperKind,
) -> *mut WrapperKind {
    copy_ed5b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_14d0(
    p1: allocator_Local_String_,
    __first1: *const Local_String_,
    __last1: *const Local_String_,
    __first2: *mut Local_String_,
) -> *mut Local_String_ {
    copy_084a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b6cf(
    p1: allocator_MemoryRange,
    __first1: *mut MemoryRange,
    __last1: *mut MemoryRange,
    __first2: *mut MemoryRange,
) -> *mut MemoryRange {
    copy_MemoryRange_ptr_MemoryRange_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Chunk_4914(
    p1: __Cr_allocator_Chunk_3b87f,
    __first1: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last1: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __first2: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    copy_const_Chunk_ptr_Chunk_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0a53(
    p1: allocator_SharedFlag,
    __first1: *const SharedFlag,
    __last1: *const SharedFlag,
    __first2: *mut SharedFlag,
) -> *mut SharedFlag {
    copy_5eda(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c578(
    p1: allocator_ScopeType,
    __first1: *const ScopeIterator_ScopeType,
    __last1: *const ScopeIterator_ScopeType,
    __first2: *mut ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    copy_5296(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0982(
    p1: allocator_ObjectRequest,
    __first1: *const InnerPointerResolutionTest_ObjectRequest,
    __last1: *const InnerPointerResolutionTest_ObjectRequest,
    __first2: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    copy_db8a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a55b(
    p1: allocator_SnapshotScopeId,
    __first1: *const SnapshotScopeId,
    __last1: *const SnapshotScopeId,
    __first2: *mut SnapshotScopeId,
) -> *mut SnapshotScopeId {
    copy_3b06(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fc31(
    p1: allocator_FlagAndName,
    __first1: *const FlagAndName,
    __last1: *const FlagAndName,
    __first2: *mut FlagAndName,
) -> *mut FlagAndName {
    copy_c4c5(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_07cb(
    p1: allocator_Handle_FixedArray,
    __first1: *mut Handle_FixedArray,
    __last1: *mut Handle_FixedArray,
    __first2: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    copy_3207(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_03a0(
    p1: allocator_Handle_JSArray,
    __first1: *const Handle_JSArray,
    __last1: *const Handle_JSArray,
    __first2: *mut Handle_JSArray,
) -> *mut Handle_JSArray {
    copy_d396(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b25a(
    p1: allocator_HeapEntry_ptr,
    __first1: *const *mut HeapEntry,
    __last1: *const *mut HeapEntry,
    __first2: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    copy_9e33(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_080d(
    p1: allocator_MachineType,
    __first1: *const MachineType,
    __last1: *const MachineType,
    __first2: *mut MachineType,
) -> *mut MachineType {
    copy_f6dd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b198(
    p1: allocator_MicrotaskQueueTestConfig,
    __first1: *const MicrotaskQueueTestConfig,
    __last1: *const MicrotaskQueueTestConfig,
    __first2: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    copy_ecca(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ce94(
    p1: allocator_NumberFormatSpan,
    __first1: *const NumberFormatSpan,
    __last1: *const NumberFormatSpan,
    __first2: *mut NumberFormatSpan,
) -> *mut NumberFormatSpan {
    copy_ff1a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c152(
    p1: allocator_FunctionId,
    __first1: *const Runtime_FunctionId,
    __last1: *const Runtime_FunctionId,
    __first2: *mut Runtime_FunctionId,
) -> *mut Runtime_FunctionId {
    copy_a8cb(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_13c4(
    p1: allocator_Tagged_Object,
    __first1: *const Tagged_Object,
    __last1: *const Tagged_Object,
    __first2: *mut Tagged_Object,
) -> *mut Tagged_Object {
    copy_0e5f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_850b(
    p1: allocator_ParameterType,
    __first1: *const ParameterType,
    __last1: *const ParameterType,
    __first2: *mut ParameterType,
) -> *mut ParameterType {
    copy_4229(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4a78(
    p1: allocator_AllocatedOperand,
    __first1: *const AllocatedOperand,
    __last1: *const AllocatedOperand,
    __first2: *mut AllocatedOperand,
) -> *mut AllocatedOperand {
    copy_baad(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f7c3(
    p1: allocator_ConstantOperand,
    __first1: *const ConstantOperand,
    __last1: *const ConstantOperand,
    __first2: *mut ConstantOperand,
) -> *mut ConstantOperand {
    copy_ee3e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c3eb(
    p1: allocator_ElementAccess,
    __first1: *const ElementAccess,
    __last1: *const ElementAccess,
    __first2: *mut ElementAccess,
) -> *mut ElementAccess {
    copy_00bf(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6b34(
    p1: allocator_InstructionOperand,
    __first1: *const InstructionOperand,
    __last1: *const InstructionOperand,
    __first2: *mut InstructionOperand,
) -> *mut InstructionOperand {
    copy_1334(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b481(
    p1: allocator_WriteBarrierKind,
    __first1: *const WriteBarrierKind,
    __last1: *const WriteBarrierKind,
    __first2: *mut WriteBarrierKind,
) -> *mut WriteBarrierKind {
    copy_d5fa(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6365(
    p1: __Cr_allocator_SharedOperator_e1a16,
    __first1: *const SharedOperator,
    __last1: *const SharedOperator,
    __first2: *mut SharedOperator,
) -> *mut SharedOperator {
    copy_d5f8(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_024b(
    p1: __Cr_allocator_SharedOperator_da978,
    __first1: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last1: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __first2: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    copy_df02(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5202(
    p1: allocator_PureOperator,
    __first1: *const PureOperator,
    __last1: *const PureOperator,
    __first2: *mut PureOperator,
) -> *mut PureOperator {
    copy_6d6f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5895(
    p1: allocator_BinaryOperation,
    __first1: *const BinaryOperation,
    __last1: *const BinaryOperation,
    __first2: *mut BinaryOperation,
) -> *mut BinaryOperation {
    copy_50ae(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d9e5_allocator_LoadWithToInt64Extension_ref(
    p1: allocator_LoadWithToInt64Extension,
    __first1: *const LoadWithToInt64Extension,
    __last1: *const LoadWithToInt64Extension,
    __first2: *mut LoadWithToInt64Extension,
) -> *mut LoadWithToInt64Extension {
    copy_d11c(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_86b1(
    p1: allocator_MachInst2,
    __first1: *const MachInst2,
    __last1: *const MachInst2,
    __first2: *mut MachInst2,
) -> *mut MachInst2 {
    copy_f605(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e7a5(
    p1: allocator_MemoryAccess,
    __first1: *const MemoryAccess,
    __last1: *const MemoryAccess,
    __first2: *mut MemoryAccess,
) -> *mut MemoryAccess {
    copy_4a83(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_71a1(
    p1: allocator_AddOrSub128,
    __first1: *const AddOrSub128,
    __last1: *const AddOrSub128,
    __first2: *mut AddOrSub128,
) -> *mut AddOrSub128 {
    copy_b54a(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b10e(
    p1: allocator_ArchShuffle,
    __first1: *const ArchShuffle,
    __last1: *const ArchShuffle,
    __first2: *mut ArchShuffle,
) -> *mut ArchShuffle {
    copy_1e45(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_43cb(
    p1: allocator_BoundedLoop,
    __first1: *const BoundedLoop,
    __last1: *const BoundedLoop,
    __first2: *mut BoundedLoop,
) -> *mut BoundedLoop {
    copy_364d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e80c(
    p1: allocator_BoundedPartialLoop,
    __first1: *const BoundedPartialLoop,
    __last1: *const BoundedPartialLoop,
    __first2: *mut BoundedPartialLoop,
) -> *mut BoundedPartialLoop {
    copy_56be(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_05bb(
    p1: allocator_Float32Type,
    __first1: *const Float32Type,
    __last1: *const Float32Type,
    __first2: *mut Float32Type,
) -> *mut Float32Type {
    copy_dfd7(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_28f4(
    p1: allocator_Float64Type,
    __first1: *const Float64Type,
    __last1: *const Float64Type,
    __first2: *mut Float64Type,
) -> *mut Float64Type {
    copy_5c25(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2602(
    p1: allocator_OverflowBinopOp,
    __first1: *const OverflowBinopOp,
    __last1: *const OverflowBinopOp,
    __first2: *mut OverflowBinopOp,
) -> *mut OverflowBinopOp {
    copy_91b5(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4066(
    p1: allocator_ShuffleWithZeroInput,
    __first1: *const ShuffleWithZeroInput,
    __last1: *const ShuffleWithZeroInput,
    __first2: *mut ShuffleWithZeroInput,
) -> *mut ShuffleWithZeroInput {
    copy_81a8(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5e35(
    p1: allocator_SwizzleConstants,
    __first1: *const SwizzleConstants,
    __last1: *const SwizzleConstants,
    __first2: *mut SwizzleConstants,
) -> *mut SwizzleConstants {
    copy_d6ea(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ee34(
    p1: allocator_Word32Type,
    __first1: *const Word32Type,
    __last1: *const Word32Type,
    __first2: *mut Word32Type,
) -> *mut Word32Type {
    copy_4d46(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b47e(
    p1: allocator_Word64Type,
    __first1: *const Word64Type,
    __last1: *const Word64Type,
    __first2: *mut Word64Type,
) -> *mut Word64Type {
    copy_2e30(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Flag_const_Flag_Flag_0(
    p1: allocator_Flag,
    __first1: *const Flag,
    __last1: *const Flag,
    __first2: *mut Flag,
) -> *mut Flag {
    copy_const_Flag_ptr_Flag_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cba4(
    p1: allocator_Node_ptr,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    copy_const_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9f2e(
    p1: allocator_Symbol_ptr,
    __first1: *const *mut Symbol,
    __last1: *const *mut Symbol,
    __first2: *mut *mut Symbol,
) -> *mut *mut Symbol {
    copy_5c0c(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2494(
    p1: allocator_AddressType,
    __first1: *const AddressType,
    __last1: *const AddressType,
    __first2: *mut AddressType,
) -> *mut AddressType {
    copy_f802(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0f30(
    p1: allocator_CompileType,
    __first1: *const CompileType,
    __last1: *const CompileType,
    __first2: *mut CompileType,
) -> *mut CompileType {
    copy_5858(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Value_59dc(
    p1: __Cr_allocator_Value_dfcb7,
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    copy_const_Value_ptr_Value_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d4a5(
    p1: allocator_FuzzExtMulPairwiseTree,
    __first1: *const FuzzExtMulPairwiseTree,
    __last1: *const FuzzExtMulPairwiseTree,
    __first2: *mut FuzzExtMulPairwiseTree,
) -> *mut FuzzExtMulPairwiseTree {
    copy_8e86(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4691(
    p1: allocator_GenericKind,
    __first1: *const GenericKind,
    __last1: *const GenericKind,
    __first2: *mut GenericKind,
) -> *mut GenericKind {
    copy_d3b4(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ff87(
    p1: allocator_GenericKind,
    __first1: *mut GenericKind,
    __last1: *mut GenericKind,
    __first2: *mut GenericKind,
) -> *mut GenericKind {
    copy_GenericKind_ptr_GenericKind_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_67a9(
    p1: allocator_Nullability,
    __first1: *const Nullability,
    __last1: *const Nullability,
    __first2: *mut Nullability,
) -> *mut Nullability {
    copy_8db2(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_38b8(
    p1: allocator_TrapHandlerStyle,
    __first1: *const TrapHandlerStyle,
    __last1: *const TrapHandlerStyle,
    __first2: *mut TrapHandlerStyle,
) -> *mut TrapHandlerStyle {
    copy_ab4d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_31c8(
    p1: allocator_WasmCodeRange,
    __first1: *const WasmCodeRange,
    __last1: *const WasmCodeRange,
    __first2: *mut WasmCodeRange,
) -> *mut WasmCodeRange {
    copy_761b(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a935(
    p1: allocator_WasmOpcode,
    __first1: *const WasmOpcode,
    __last1: *const WasmOpcode,
    __first2: *mut WasmOpcode,
) -> *mut WasmOpcode {
    copy_a5af(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3c55(
    p1: allocator_WasmOpcode,
    __first1: *mut WasmOpcode,
    __last1: *mut WasmOpcode,
    __first2: *mut WasmOpcode,
) -> *mut WasmOpcode {
    copy_WasmOpcode_ptr_WasmOpcode_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1203(
    p1: allocator_WasmValue,
    __first1: *const WasmValue,
    __last1: *const WasmValue,
    __first2: *mut WasmValue,
) -> *mut WasmValue {
    copy_3843(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8561(
    p1: allocator_WasmValue,
    __first1: *mut WasmValue,
    __last1: *mut WasmValue,
    __first2: *mut WasmValue,
) -> *mut WasmValue {
    copy_WasmValue_ptr_WasmValue_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b8a4(
    p1: allocator_FieldType,
    __first1: *const FieldType,
    __last1: *const FieldType,
    __first2: *mut FieldType,
) -> *mut FieldType {
    copy_e1bf(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c2aa(
    p1: allocator_ValType,
    __first1: *const ValType,
    __last1: *const ValType,
    __first2: *mut ValType,
) -> *mut ValType {
    copy_const_ValType_ptr_ValType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4c60(
    p1: allocator_void_ptr,
    __first1: *const *mut rt::c_void,
    __last1: *const *mut rt::c_void,
    __first2: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    copy_const_void_ptr_ptr_void_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c720(
    __alloc: allocator_GenerationLimit,
    __first1: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last1: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __first2: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    let unwrapped_range = __unwrap_range_0aac(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1356(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_95a2(__first2),
    );
    __rewrap_iter_392b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Value_a8a2(
    __alloc: *mut __Cr_allocator_Value_56af6,
    __first1: *const Value,
    __last1: *const Value,
    __first2: *mut Value,
) -> *mut Value {
    let unwrapped_range =
        __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_61723(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Value_839c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Value_ptr_1916(__first2),
    );
    __rewrap_iter_Value_ptr_2eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c9e8(
    __alloc: allocator_LastEdgeAndCounter,
    __first1: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last1: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __first2: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    let unwrapped_range = __unwrap_range_79e9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0cbe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e63e(__first2),
    );
    __rewrap_iter_39d7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c751(
    __alloc: allocator_OldLimit,
    __first1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __first2: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    let unwrapped_range = __unwrap_range_ba74(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_725d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_OldLimit_ptr_40e1(__first2),
    );
    __rewrap_iter_OldLimit_ptr_dee3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_10cf(
    __alloc: *mut __Cr_allocator_TestCase_f53b5,
    __first1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __unwrap_range_563f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a9f9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TestCase_ptr_98f5(__first2),
    );
    __rewrap_iter_TestCase_ptr_6a94(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2378(
    __alloc: *mut __Cr_allocator_TestCase_db987,
    __first1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __unwrap_range_2dfa(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_96c8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TestCase_ptr_0268(__first2),
    );
    __rewrap_iter_TestCase_ptr_80ff(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_dea6(
    __alloc: *mut __Cr_allocator_TestCase_207b2,
    __first1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __unwrap_range_037a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_226e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TestCase_ptr_ced1(__first2),
    );
    __rewrap_iter_TestCase_ptr_6ab0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_67f7(
    __alloc: *mut __Cr_allocator_TestCase_d66e8,
    __first1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __unwrap_range_28f7(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f5f3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TestCase_ptr_6da7(__first2),
    );
    __rewrap_iter_TestCase_ptr_0607(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1b9a(
    __alloc: allocator_YoungLimit,
    __first1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __first2: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    let unwrapped_range = __unwrap_range_56ff(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_21c9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_YoungLimit_ptr_ff69(__first2),
    );
    __rewrap_iter_YoungLimit_ptr_fc89(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i8_570f(
    __alloc: *mut allocator_i8,
    __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __first2: *mut i8,
) -> *mut i8 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_f03a5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i8_9c60(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i8_ptr_c87f(__first2),
    );
    __rewrap_iter_i8_ptr_i8_ptr_65e7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i8_48ff(
    __alloc: allocator_i8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
) -> *mut i8 {
    let unwrapped_range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_allocator_i8_const_i8_i8_0_allocator_i8_ref_i8_ptr_i8_ptr_i8_ptr_355_e505b(__alloc, unwrapped_range.first, unwrapped_range.second, __unwrap_iter_i8_ptr_c87f(__first2));
    __rewrap_iter_i8_ptr_i8_ptr_65e7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8458(
    __alloc: allocator_CustomSpaceIndex,
    __first1: *const CustomSpaceIndex,
    __last1: *const CustomSpaceIndex,
    __first2: *mut CustomSpaceIndex,
) -> *mut CustomSpaceIndex {
    let unwrapped_range = __unwrap_range_d018(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_152f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_007b(__first2),
    );
    __rewrap_iter_4cb5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_f64_d3fb(
    __alloc: allocator_f64,
    __first1: __wrap_iter_f64_ptr,
    __last1: __wrap_iter_f64_ptr,
    __first2: *mut f64,
) -> *mut f64 {
    let unwrapped_range = __unwrap_range_cf4d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_f64_f64_f64_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f64_ptr_78d3(__first2),
    );
    __rewrap_iter_f64_ptr_f64_ptr_3aa2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_13f2(
    __alloc: *mut allocator_CopyableAny,
    __first1: *const CopyableAny,
    __last1: *const CopyableAny,
    __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let unwrapped_range = __unwrap_range_5556(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0db0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_CopyableAny_ptr_24dd(__first2),
    );
    __rewrap_iter_CopyableAny_ptr_3754(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9e25(
    __alloc: *mut allocator_CopyableAny,
    __first1: __wrap_iter_const_CopyableAny_ptr,
    __last1: __wrap_iter_const_CopyableAny_ptr,
    __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let unwrapped_range = __unwrap_range_5654(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0db0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_CopyableAny_ptr_24dd(__first2),
    );
    __rewrap_iter_CopyableAny_ptr_3754(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d5bf(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: raw_hash_set_2a54_iterator,
    __last1: raw_hash_set_2a54_iterator,
    __first2: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_e098d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4128(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0edc(__first2),
    );
    __rewrap_iter_453a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_25bf(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: *const DictionaryEntry_string,
    __last1: *const DictionaryEntry_string,
    __first2: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    let unwrapped_range = __unwrap_range_d72c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d13e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0edc(__first2),
    );
    __rewrap_iter_453a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8949(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last1: __wrap_iter_const_DictionaryEntry_string_ptr,
    __first2: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    let unwrapped_range = __unwrap_range_3f64(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d13e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0edc(__first2),
    );
    __rewrap_iter_453a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a86a(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    __first1: raw_hash_set_9456_iterator,
    __last1: raw_hash_set_9456_iterator,
    __first2: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_7daea(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9987(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5b6a(__first2),
    );
    __rewrap_iter_658a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f0fa(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    __first1: *const DictionaryEntry_vector_i32,
    __last1: *const DictionaryEntry_vector_i32,
    __first2: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    let unwrapped_range = __unwrap_range_c360(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b67c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5b6a(__first2),
    );
    __rewrap_iter_658a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_25f6(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    __first1: __wrap_iter_761e,
    __last1: __wrap_iter_761e,
    __first2: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    let unwrapped_range = __unwrap_range_d019(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b67c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5b6a(__first2),
    );
    __rewrap_iter_658a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_514b(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    __first1: raw_hash_set_939e_iterator,
    __last1: raw_hash_set_939e_iterator,
    __first2: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_72a3e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bdd1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d943(__first2),
    );
    __rewrap_iter_a727(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4466(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    __first1: *const DictionaryEntry_vector_u8,
    __last1: *const DictionaryEntry_vector_u8,
    __first2: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    let unwrapped_range = __unwrap_range_34d2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0bf1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d943(__first2),
    );
    __rewrap_iter_a727(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3e96(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    __first1: __wrap_iter_37a1,
    __last1: __wrap_iter_37a1,
    __first2: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    let unwrapped_range = __unwrap_range_4bd4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0bf1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d943(__first2),
    );
    __rewrap_iter_a727(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c0b6(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    __first1: raw_hash_set_ea0c_iterator,
    __last1: raw_hash_set_ea0c_iterator,
    __first2: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_858f9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6eea(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_98bc(__first2),
    );
    __rewrap_iter_40ef(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1868(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    __first1: *const DictionaryEntry_vector_u16,
    __last1: *const DictionaryEntry_vector_u16,
    __first2: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    let unwrapped_range = __unwrap_range_94a7(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_78cb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_98bc(__first2),
    );
    __rewrap_iter_40ef(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0996(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    __first1: __wrap_iter_85cb,
    __last1: __wrap_iter_85cb,
    __first2: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    let unwrapped_range = __unwrap_range_1146(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_78cb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_98bc(__first2),
    );
    __rewrap_iter_40ef(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9727(
    __alloc: allocator_ElementOfImplCorpusType,
    __first1: *const ElementOfImplCorpusType,
    __last1: *const ElementOfImplCorpusType,
    __first2: *mut ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_7a42(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9e38(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1833(__first2),
    );
    __rewrap_iter_c33d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Edge_4fa6(
    __alloc: allocator_Edge,
    __first1: *const RegexpDFA_Edge,
    __last1: *const RegexpDFA_Edge,
    __first2: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    let unwrapped_range = __unwrap_range_const_Edge_ptr_const_Edge_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Edge_const_Edge_Edge_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Edge_ptr_98a1(__first2),
    );
    __rewrap_iter_Edge_ptr_0e66(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Edge_9565(
    __alloc: allocator_Edge,
    __first1: __wrap_iter_Edge_ptr,
    __last1: __wrap_iter_Edge_ptr,
    __first2: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    let unwrapped_range = __unwrap_range_222d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Edge_Edge_Edge_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Edge_ptr_98a1(__first2),
    );
    __rewrap_iter_Edge_ptr_0e66(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c043(
    __alloc: *mut allocator_StateTransition,
    __first1: *const RegexpDFA_State_StateTransition,
    __last1: *const RegexpDFA_State_StateTransition,
    __first2: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    let unwrapped_range = __unwrap_range_a270(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_41a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7a7b(__first2),
    );
    __rewrap_iter_7e07(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_State_e853(
    __alloc: *mut __Cr_allocator_State_8f3d0,
    __first1: *const RegexpDFA_State,
    __last1: *const RegexpDFA_State,
    __first2: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    let unwrapped_range = __unwrap_range_const_State_ptr_const_State_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_State_0d71(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_State_ptr_f28d(__first2),
    );
    __rewrap_iter_State_ptr_61f9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8f49(
    __alloc: *mut allocator_ASTNode,
    __first1: *const ASTNode,
    __last1: *const ASTNode,
    __first2: *mut ASTNode,
) -> *mut ASTNode {
    let unwrapped_range = __unwrap_range_a6c6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8f0f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ASTNode_ptr_cce2(__first2),
    );
    __rewrap_iter_ASTNode_ptr_f805(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ee90(
    __alloc: *mut allocator_IRObject,
    __first1: *const IRObject,
    __last1: *const IRObject,
    __first2: *mut IRObject,
) -> *mut IRObject {
    let unwrapped_range = __unwrap_range_0f78(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c217(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_IRObject_ptr_8ccc(__first2),
    );
    __rewrap_iter_IRObject_ptr_21c3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_852a(
    __alloc: *mut allocator_i32,
    __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_79dd5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_9639(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_2d2f(
    __alloc: allocator_i32,
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __unwrap_range_i32_ptr_i32_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_i32_i32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_b58b(
    __alloc: allocator_i32,
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __unwrap_range_8b04(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_const_i32_i32_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_9b69(
    __alloc: *mut allocator_i32,
    __first1: SparseBitVector_Iterator_,
    __last1: SparseBitVector_Iterator_,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __unwrap_range_Iterator__Iterator_(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_e6b1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i32_ptr_75bc(__first2),
    );
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i16_3a6b(
    __alloc: allocator_i16,
    __first1: *const i16,
    __last1: *const i16,
    __first2: *mut i16,
) -> *mut i16 {
    let unwrapped_range = __unwrap_range_const_i16_ptr_const_i16_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i16_const_i16_i16_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i16_ptr_66f4(__first2),
    );
    __rewrap_iter_i16_ptr_i16_ptr_016d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i16_329a(
    __alloc: allocator_i16,
    __first1: __wrap_iter_const_i16_ptr,
    __last1: __wrap_iter_const_i16_ptr,
    __first2: *mut i16,
) -> *mut i16 {
    let unwrapped_range = __unwrap_range_ef47(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i16_const_i16_i16_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_i16_ptr_66f4(__first2),
    );
    __rewrap_iter_i16_ptr_i16_ptr_016d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i8_8f64(
    __alloc: crate::test_::unittests::copies::lib::__memory::allocator::allocator_i8,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
) -> *mut i8 {
    let unwrapped_range = __unwrap_range_const_i8_ptr_const_i8_ptr(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_allocator_i8_const_i8_i8_0_allocator_i8_ref_i8_ptr_i8_ptr_i8_ptr_355_aa1ac(__alloc, unwrapped_range.first, unwrapped_range.second, __unwrap_iter_i8_ptr_a6e6(__first2));
    __rewrap_iter_i8_ptr_i8_ptr_c1d5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5db1(
    __alloc: allocator_array_f64_8,
    __first1: *const array_f64_8,
    __last1: *const array_f64_8,
    __first2: *mut array_f64_8,
) -> *mut array_f64_8 {
    let unwrapped_range = __unwrap_range_fc50(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_db4c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_f64_8_ptr_8d67(__first2),
    );
    __rewrap_iter_array_f64_8_ptr_2c3e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f89f(
    __alloc: allocator_array_f32_16,
    __first1: *const array_f32_16,
    __last1: *const array_f32_16,
    __first2: *mut array_f32_16,
) -> *mut array_f32_16 {
    let unwrapped_range = __unwrap_range_0aa5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_04f5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_f32_16_ptr_5009(__first2),
    );
    __rewrap_iter_array_f32_16_ptr_a19e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9162(
    __alloc: allocator_array_f32_8,
    __first1: *const array_f32_8,
    __last1: *const array_f32_8,
    __first2: *mut array_f32_8,
) -> *mut array_f32_8 {
    let unwrapped_range = __unwrap_range_be21(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3576(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_f32_8_ptr_11ce(__first2),
    );
    __rewrap_iter_array_f32_8_ptr_4117(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c8ec(
    __alloc: allocator_array_i32_4,
    __first1: *const array_i32_4,
    __last1: *const array_i32_4,
    __first2: *mut array_i32_4,
) -> *mut array_i32_4 {
    let unwrapped_range = __unwrap_range_90be(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5b73(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_i32_4_ptr_2c51(__first2),
    );
    __rewrap_iter_array_i32_4_ptr_0c6b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_38c7(
    __alloc: allocator_array_i16_16,
    __first1: *const array_i16_16,
    __last1: *const array_i16_16,
    __first2: *mut array_i16_16,
) -> *mut array_i16_16 {
    let unwrapped_range = __unwrap_range_1786(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_967f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_i16_16_ptr_3a1b(__first2),
    );
    __rewrap_iter_array_i16_16_ptr_c31f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_34d5(
    __alloc: allocator_array_i8_32,
    __first1: *const array_i8_32,
    __last1: *const array_i8_32,
    __first2: *mut array_i8_32,
) -> *mut array_i8_32 {
    let unwrapped_range = __unwrap_range_57f6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8b97(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_i8_32_ptr_694e(__first2),
    );
    __rewrap_iter_array_i8_32_ptr_1d7a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_28e8(
    __alloc: allocator_array_u8_16,
    __first1: *const array_u8_16,
    __last1: *const array_u8_16,
    __first2: *mut array_u8_16,
) -> *mut array_u8_16 {
    let unwrapped_range = __unwrap_range_495b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_eb62(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_u8_16_ptr_27f5(__first2),
    );
    __rewrap_iter_array_u8_16_ptr_0b82(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fdc8(
    __alloc: allocator_array_u8_32,
    __first1: *const array_u8_32,
    __last1: *const array_u8_32,
    __first2: *mut array_u8_32,
) -> *mut array_u8_32 {
    let unwrapped_range = __unwrap_range_2607(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_be84(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_u8_32_ptr_89e3(__first2),
    );
    __rewrap_iter_array_u8_32_ptr_37b7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f3a8(
    __alloc: allocator_array_usize_12,
    __first1: *const array_usize_12,
    __last1: *const array_usize_12,
    __first2: *mut array_usize_12,
) -> *mut array_usize_12 {
    let unwrapped_range = __unwrap_range_c549(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d189(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_de05(__first2),
    );
    __rewrap_iter_4083(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d1b9(
    __alloc: allocator_array_usize_4,
    __first1: *const array_usize_4,
    __last1: *const array_usize_4,
    __first2: *mut array_usize_4,
) -> *mut array_usize_4 {
    let unwrapped_range = __unwrap_range_adb6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b723(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_8c88(__first2),
    );
    __rewrap_iter_06ae(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b635(
    __alloc: allocator_array_usize_8,
    __first1: *const array_usize_8,
    __last1: *const array_usize_8,
    __first2: *mut array_usize_8,
) -> *mut array_usize_8 {
    let unwrapped_range = __unwrap_range_e3d5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fd8c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_549f(__first2),
    );
    __rewrap_iter_5a7b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_13fe(
    __alloc: allocator_array_u16_16,
    __first1: *const array_u16_16,
    __last1: *const array_u16_16,
    __first2: *mut array_u16_16,
) -> *mut array_u16_16 {
    let unwrapped_range = __unwrap_range_2a62(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7d61(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_array_u16_16_ptr_9104(__first2),
    );
    __rewrap_iter_array_u16_16_ptr_70a1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_path_3898(
    __alloc: *mut allocator_path,
    __first1: __wrap_iter_const_path_ptr,
    __last1: __wrap_iter_const_path_ptr,
    __first2: *mut path,
) -> *mut path {
    let unwrapped_range = __unwrap_range_3a91(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_path_cdf6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_path_ptr_c2e7(__first2),
    );
    __rewrap_iter_path_ptr_4917(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0126(
    __alloc: *mut allocator_list_CopyableAny,
    __first1: *const list_CopyableAny,
    __last1: *const list_CopyableAny,
    __first2: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    let unwrapped_range = __unwrap_range_070e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e5fd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2df8(__first2),
    );
    __rewrap_iter_e983(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d8a9(
    __alloc: *mut allocator_list_ElementOfImplCorpusType,
    __first1: *const list_ElementOfImplCorpusType,
    __last1: *const list_ElementOfImplCorpusType,
    __first2: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_5553(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7e59(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7174(__first2),
    );
    __rewrap_iter_888f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1697(
    __alloc: *mut allocator_list_i32,
    __first1: *const list_i32,
    __last1: *const list_i32,
    __first2: *mut list_i32,
) -> *mut list_i32 {
    let unwrapped_range = __unwrap_range_048a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_34b3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_list_i32_ptr_ddc6(__first2),
    );
    __rewrap_iter_list_i32_ptr_c30b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fb23(
    __alloc: *mut allocator_list_tuple_i8,
    __first1: *const list_tuple_i8,
    __last1: *const list_tuple_i8,
    __first2: *mut list_tuple_i8,
) -> *mut list_tuple_i8 {
    let unwrapped_range = __unwrap_range_a8b6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e077(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_cb0e(__first2),
    );
    __rewrap_iter_5180(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_31b7(
    __alloc: *mut allocator_5308,
    __first1: *const list_db77,
    __last1: *const list_db77,
    __first2: *mut list_db77,
) -> *mut list_db77 {
    let unwrapped_range = __unwrap_range_5098(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_db9e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a4cb(__first2),
    );
    __rewrap_iter_587f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6195(
    __alloc: *mut allocator_8761,
    __first1: *const list_tuple_ElementOfImplCorpusType_u8,
    __last1: *const list_tuple_ElementOfImplCorpusType_u8,
    __first2: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    let unwrapped_range = __unwrap_range_0a7d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6b9e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_c336(__first2),
    );
    __rewrap_iter_7dd9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ebc5(
    __alloc: *mut allocator_1143,
    __first1: *const list_6dd3,
    __last1: *const list_6dd3,
    __first2: *mut list_6dd3,
) -> *mut list_6dd3 {
    let unwrapped_range = __unwrap_range_931e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b28e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2cad(__first2),
    );
    __rewrap_iter_66c6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6537(
    __alloc: *mut allocator_list_tuple_string_CopyableAny,
    __first1: *const list_tuple_string_CopyableAny,
    __last1: *const list_tuple_string_CopyableAny,
    __first2: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    let unwrapped_range = __unwrap_range_60cf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7c3a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f4ee(__first2),
    );
    __rewrap_iter_e0bd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_af2b(
    __alloc: *mut allocator_a590,
    __first1: *const list_ff33,
    __last1: *const list_ff33,
    __first2: *mut list_ff33,
) -> *mut list_ff33 {
    let unwrapped_range = __unwrap_range_6b14(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b1d4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2e4a(__first2),
    );
    __rewrap_iter_c05d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1108(
    __alloc: *mut allocator_cf61,
    __first1: *const list_98dd,
    __last1: *const list_98dd,
    __first2: *mut list_98dd,
) -> *mut list_98dd {
    let unwrapped_range = __unwrap_range_d386(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5695(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_801a(__first2),
    );
    __rewrap_iter_85af(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f081(
    __alloc: *mut allocator_8216,
    __first1: *const list_c7b7,
    __last1: *const list_c7b7,
    __first2: *mut list_c7b7,
) -> *mut list_c7b7 {
    let unwrapped_range = __unwrap_range_4910(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_690f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d49c(__first2),
    );
    __rewrap_iter_e5bd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7c4d(
    __alloc: *mut allocator_eac5,
    __first1: *const list_c801,
    __last1: *const list_c801,
    __first2: *mut list_c801,
) -> *mut list_c801 {
    let unwrapped_range = __unwrap_range_bad4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fe58(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_544f(__first2),
    );
    __rewrap_iter_d684(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cab1(
    __alloc: *mut allocator_b34d,
    __first1: *const list_tuple_u8_ElementOfImplCorpusType,
    __last1: *const list_tuple_u8_ElementOfImplCorpusType,
    __first2: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_c998(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_657b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_cf92(__first2),
    );
    __rewrap_iter_de68(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8d8e(
    __alloc: *mut allocator_d288,
    __first1: *const list_24c3,
    __last1: *const list_24c3,
    __first2: *mut list_24c3,
) -> *mut list_24c3 {
    let unwrapped_range = __unwrap_range_5982(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ec9b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ad65(__first2),
    );
    __rewrap_iter_ca4c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e6fa(
    __alloc: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
    __first1: *const pair_const_i8_ptr_const_i8_ptr,
    __last1: *const pair_const_i8_ptr_const_i8_ptr,
    __first2: *mut pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    let unwrapped_range = __unwrap_range_298a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f782(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_c81c(__first2),
    );
    __rewrap_iter_455a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7e13(
    __alloc: *mut allocator_pair_const_UseCounterFeature_i32,
    __first1: *const pair_const_UseCounterFeature_i32,
    __last1: *const pair_const_UseCounterFeature_i32,
    __first2: *mut pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    let unwrapped_range = __unwrap_range_7f2e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5f5e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_aa1d(__first2),
    );
    __rewrap_iter_31fc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4d89(
    __alloc: *mut allocator_pair_f64_usize,
    __first1: *const pair_f64_usize,
    __last1: *const pair_f64_usize,
    __first2: *mut pair_f64_usize,
) -> *mut pair_f64_usize {
    let unwrapped_range = __unwrap_range_f5c6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0a57(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5289(__first2),
    );
    __rewrap_iter_6e50(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ba18(
    __alloc: *mut allocator_pair_string_usize,
    __first1: *const pair_string_usize,
    __last1: *const pair_string_usize,
    __first2: *mut pair_string_usize,
) -> *mut pair_string_usize {
    let unwrapped_range = __unwrap_range_1410(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8a79(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_c670(__first2),
    );
    __rewrap_iter_c389(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f1a2(
    __alloc: *mut allocator_pair_string_ByteSize,
    __first1: *const pair_string_ByteSize,
    __last1: *const pair_string_ByteSize,
    __first2: *mut pair_string_ByteSize,
) -> *mut pair_string_ByteSize {
    let unwrapped_range = __unwrap_range_8f92(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c69d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6a81(__first2),
    );
    __rewrap_iter_b884(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c2d9(
    __alloc: *mut allocator_pair_vector_i32_vector_i32,
    __first1: *const pair_vector_i32_vector_i32,
    __last1: *const pair_vector_i32_vector_i32,
    __first2: *mut pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    let unwrapped_range = __unwrap_range_cef3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c35e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4fe8(__first2),
    );
    __rewrap_iter_ed81(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c5ff(
    __alloc: *mut allocator_faa9,
    __first1: *const pair_3bd7,
    __last1: *const pair_3bd7,
    __first2: *mut pair_3bd7,
) -> *mut pair_3bd7 {
    let unwrapped_range = __unwrap_range_a7d1(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2599(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d5bb(__first2),
    );
    __rewrap_iter_d5a6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6166(
    __alloc: *mut allocator_string_view,
    __first1: __wrap_iter_raw_view_ptr,
    __last1: __wrap_iter_raw_view_ptr,
    __first2: *mut string_view,
) -> *mut string_view {
    let unwrapped_range = __unwrap_range_74e2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_107f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_view_ptr_1136(__first2),
    );
    __rewrap_iter_string_view_ptr_4283(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cfb5(
    __alloc: *mut allocator_tuple_bool,
    __first1: *const tuple_bool,
    __last1: *const tuple_bool,
    __first2: *mut tuple_bool,
) -> *mut tuple_bool {
    let unwrapped_range = __unwrap_range_6624(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d57a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_bool_ptr_1871(__first2),
    );
    __rewrap_iter_tuple_bool_ptr_14ea(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1a91(
    __alloc: *mut allocator_tuple_i8,
    __first1: *const tuple_i8,
    __last1: *const tuple_i8,
    __first2: *mut tuple_i8,
) -> *mut tuple_i8 {
    let unwrapped_range = __unwrap_range_23d4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ae5d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_i8_ptr_8ac4(__first2),
    );
    __rewrap_iter_tuple_i8_ptr_b24d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3741(
    __alloc: *mut allocator_tuple_const_i8_ptr_i32,
    __first1: *const tuple_const_i8_ptr_i32,
    __last1: *const tuple_const_i8_ptr_i32,
    __first2: *mut tuple_const_i8_ptr_i32,
) -> *mut tuple_const_i8_ptr_i32 {
    let unwrapped_range = __unwrap_range_5fed(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ae55(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0843(__first2),
    );
    __rewrap_iter_b631(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_60cb(
    __alloc: *mut allocator_tuple_f64,
    __first1: *const tuple_f64,
    __last1: *const tuple_f64,
    __first2: *mut tuple_f64,
) -> *mut tuple_f64 {
    let unwrapped_range = __unwrap_range_a65c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8d87(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_f64_ptr_942f(__first2),
    );
    __rewrap_iter_tuple_f64_ptr_63f3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2d7d(
    __alloc: *mut allocator_df65,
    __first1: *const tuple_CopyableAny_7dda,
    __last1: *const tuple_CopyableAny_7dda,
    __first2: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    let unwrapped_range = __unwrap_range_8ed3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f522(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0815(__first2),
    );
    __rewrap_iter_f093(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ea13(
    __alloc: *mut allocator_0c54,
    __first1: *const tuple_CopyableAny_aefe,
    __last1: *const tuple_CopyableAny_aefe,
    __first2: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    let unwrapped_range = __unwrap_range_f322(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4e7c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_15ff(__first2),
    );
    __rewrap_iter_6735(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7539(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    __first1: *const tuple_CopyableAny_CopyableAny,
    __last1: *const tuple_CopyableAny_CopyableAny,
    __first2: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    let unwrapped_range = __unwrap_range_6ea9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fe52(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6c20(__first2),
    );
    __rewrap_iter_623f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0c96(
    __alloc: *mut allocator_tuple_CopyableAny,
    __first1: *const tuple_CopyableAny,
    __last1: *const tuple_CopyableAny,
    __first2: *mut tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    let unwrapped_range = __unwrap_range_9f7c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7dac(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_aabd(__first2),
    );
    __rewrap_iter_d5b0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0d76(
    __alloc: *mut allocator_a6e7,
    __first1: *const tuple_b38f,
    __last1: *const tuple_b38f,
    __first2: *mut tuple_b38f,
) -> *mut tuple_b38f {
    let unwrapped_range = __unwrap_range_db5b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f283(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a028(__first2),
    );
    __rewrap_iter_ce71(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ced1(
    __alloc: *mut allocator_cd9a,
    __first1: *const tuple_1705,
    __last1: *const tuple_1705,
    __first2: *mut tuple_1705,
) -> *mut tuple_1705 {
    let unwrapped_range = __unwrap_range_290b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4954(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a763(__first2),
    );
    __rewrap_iter_3fdf(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f124(
    __alloc: *mut allocator_d5ef,
    __first1: *const tuple_c20e,
    __last1: *const tuple_c20e,
    __first2: *mut tuple_c20e,
) -> *mut tuple_c20e {
    let unwrapped_range = __unwrap_range_299d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8c2c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_8dea(__first2),
    );
    __rewrap_iter_900d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2759(
    __alloc: *mut allocator_b739,
    __first1: *const tuple_5abf,
    __last1: *const tuple_5abf,
    __first2: *mut tuple_5abf,
) -> *mut tuple_5abf {
    let unwrapped_range = __unwrap_range_a421(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_76de(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9245(__first2),
    );
    __rewrap_iter_3978(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_da44(
    __alloc: *mut allocator_7c77,
    __first1: *const tuple_8723,
    __last1: *const tuple_8723,
    __first2: *mut tuple_8723,
) -> *mut tuple_8723 {
    let unwrapped_range = __unwrap_range_7985(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9fe1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_72f0(__first2),
    );
    __rewrap_iter_bce6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9ab6(
    __alloc: *mut allocator_2225,
    __first1: *const tuple_59c5,
    __last1: *const tuple_59c5,
    __first2: *mut tuple_59c5,
) -> *mut tuple_59c5 {
    let unwrapped_range = __unwrap_range_30a7(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f77f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0a44(__first2),
    );
    __rewrap_iter_dfcf(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_aeb2(
    __alloc: *mut allocator_2503,
    __first1: *const tuple_cefd,
    __last1: *const tuple_cefd,
    __first2: *mut tuple_cefd,
) -> *mut tuple_cefd {
    let unwrapped_range = __unwrap_range_0aa6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c8ba(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6b79(__first2),
    );
    __rewrap_iter_b9dd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_18a3(
    __alloc: *mut allocator_36b4,
    __first1: *const tuple_225c,
    __last1: *const tuple_225c,
    __first2: *mut tuple_225c,
) -> *mut tuple_225c {
    let unwrapped_range = __unwrap_range_c6cf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_57a7(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f43a(__first2),
    );
    __rewrap_iter_5ad9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5222(
    __alloc: *mut allocator_7137,
    __first1: *const tuple_292b,
    __last1: *const tuple_292b,
    __first2: *mut tuple_292b,
) -> *mut tuple_292b {
    let unwrapped_range = __unwrap_range_0c2d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_64d8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7fb3(__first2),
    );
    __rewrap_iter_8144(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_06bd(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType_u8,
    __first1: *const tuple_ElementOfImplCorpusType_u8,
    __last1: *const tuple_ElementOfImplCorpusType_u8,
    __first2: *mut tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    let unwrapped_range = __unwrap_range_1249(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cc73(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_b176(__first2),
    );
    __rewrap_iter_c043(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_03b7(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType,
    __first1: *const tuple_ElementOfImplCorpusType,
    __last1: *const tuple_ElementOfImplCorpusType,
    __first2: *mut tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_3263(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_87b8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_84ef(__first2),
    );
    __rewrap_iter_25db(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_160f(
    __alloc: *mut allocator_dc00,
    __first1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __last1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __first2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let unwrapped_range = __unwrap_range_af6e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_eb59(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_108d(__first2),
    );
    __rewrap_iter_5102(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_72f9(
    __alloc: *mut allocator_tuple_i32_i32_tuple_i32,
    __first1: *const tuple_i32_i32_tuple_i32,
    __last1: *const tuple_i32_i32_tuple_i32,
    __first2: *mut tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    let unwrapped_range = __unwrap_range_cae4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9799(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_07fd(__first2),
    );
    __rewrap_iter_feb1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fbb3(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8_bool,
    __first1: *const tuple_i32_i32_vector_u8_bool,
    __last1: *const tuple_i32_i32_vector_u8_bool,
    __first2: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let unwrapped_range = __unwrap_range_5db9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d296(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ec1f(__first2),
    );
    __rewrap_iter_c4ef(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_53ec(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8,
    __first1: *const tuple_i32_i32_vector_u8,
    __last1: *const tuple_i32_i32_vector_u8,
    __first2: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    let unwrapped_range = __unwrap_range_f8b3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_641d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f297(__first2),
    );
    __rewrap_iter_d260(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f2aa(
    __alloc: *mut allocator_tuple_i32,
    __first1: *const tuple_i32,
    __last1: *const tuple_i32,
    __first2: *mut tuple_i32,
) -> *mut tuple_i32 {
    let unwrapped_range = __unwrap_range_29e6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d369(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_i32_ptr_4e5e(__first2),
    );
    __rewrap_iter_tuple_i32_ptr_ef92(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_dc88(
    __alloc: *mut allocator_tuple_array_i32_4,
    __first1: *const tuple_array_i32_4,
    __last1: *const tuple_array_i32_4,
    __first2: *mut tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    let unwrapped_range = __unwrap_range_642d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_75fc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1454(__first2),
    );
    __rewrap_iter_02d4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c818(
    __alloc: *mut allocator_tuple_list_CopyableAny,
    __first1: *const tuple_list_CopyableAny,
    __last1: *const tuple_list_CopyableAny,
    __first2: *mut tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    let unwrapped_range = __unwrap_range_9f8a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c5d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2c8b(__first2),
    );
    __rewrap_iter_7f97(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6d2c(
    __alloc: *mut allocator_tuple_list_i32_list_i32,
    __first1: *const tuple_list_i32_list_i32,
    __last1: *const tuple_list_i32_list_i32,
    __first2: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    let unwrapped_range = __unwrap_range_9c33(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5879(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3baf(__first2),
    );
    __rewrap_iter_5503(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7670(
    __alloc: *mut allocator_d7fb,
    __first1: *const tuple_fff1,
    __last1: *const tuple_fff1,
    __first2: *mut tuple_fff1,
) -> *mut tuple_fff1 {
    let unwrapped_range = __unwrap_range_b29c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ef55(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0126(__first2),
    );
    __rewrap_iter_4181(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b663(
    __alloc: *mut allocator_24fb,
    __first1: *const tuple_list_tuple_string_CopyableAny,
    __last1: *const tuple_list_tuple_string_CopyableAny,
    __first2: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    let unwrapped_range = __unwrap_range_9d94(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d550(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0718(__first2),
    );
    __rewrap_iter_153d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6b51(
    __alloc: *mut allocator_dde4,
    __first1: *const tuple_4b37,
    __last1: *const tuple_4b37,
    __first2: *mut tuple_4b37,
) -> *mut tuple_4b37 {
    let unwrapped_range = __unwrap_range_f067(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_76fe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a07f(__first2),
    );
    __rewrap_iter_3698(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3124(
    __alloc: *mut allocator_07af,
    __first1: *const tuple_7018,
    __last1: *const tuple_7018,
    __first2: *mut tuple_7018,
) -> *mut tuple_7018 {
    let unwrapped_range = __unwrap_range_bc16(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_451f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a963(__first2),
    );
    __rewrap_iter_e1da(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a114(
    __alloc: *mut allocator_1f0c,
    __first1: *const tuple_a178,
    __last1: *const tuple_a178,
    __first2: *mut tuple_a178,
) -> *mut tuple_a178 {
    let unwrapped_range = __unwrap_range_4d1a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6d0b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e15e(__first2),
    );
    __rewrap_iter_4541(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9420(
    __alloc: *mut allocator_4b70,
    __first1: *const tuple_5bd2,
    __last1: *const tuple_5bd2,
    __first2: *mut tuple_5bd2,
) -> *mut tuple_5bd2 {
    let unwrapped_range = __unwrap_range_6504(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d2bc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_863b(__first2),
    );
    __rewrap_iter_14f3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_824a(
    __alloc: *mut allocator_63d3,
    __first1: *const tuple_44cc,
    __last1: *const tuple_44cc,
    __first2: *mut tuple_44cc,
) -> *mut tuple_44cc {
    let unwrapped_range = __unwrap_range_df66(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_54d6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_84ad(__first2),
    );
    __rewrap_iter_9ef7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0b99(
    __alloc: *mut allocator_tuple_string_CopyableAny,
    __first1: *const tuple_string_CopyableAny,
    __last1: *const tuple_string_CopyableAny,
    __first2: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    let unwrapped_range = __unwrap_range_3af6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cd3b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e958(__first2),
    );
    __rewrap_iter_dc7b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_012a(
    __alloc: *mut allocator_tuple_string_string,
    __first1: *const tuple_string_string,
    __last1: *const tuple_string_string,
    __first2: *mut tuple_string_string,
) -> *mut tuple_string_string {
    let unwrapped_range = __unwrap_range_a27b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_77f2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3e90(__first2),
    );
    __rewrap_iter_8872(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ed09(
    __alloc: *mut allocator_tuple_string,
    __first1: *const tuple_string,
    __last1: *const tuple_string,
    __first2: *mut tuple_string,
) -> *mut tuple_string {
    let unwrapped_range = __unwrap_range_6b14_tuple_string_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8e43(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_string_ptr_913f(__first2),
    );
    __rewrap_iter_tuple_string_ptr_837f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2036(
    __alloc: *mut allocator_2c53,
    __first1: *const tuple_8356,
    __last1: *const tuple_8356,
    __first2: *mut tuple_8356,
) -> *mut tuple_8356 {
    let unwrapped_range = __unwrap_range_d0fd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b4dc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_a871(__first2),
    );
    __rewrap_iter_7016(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6b53(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    __first1: *const tuple_tuple_CopyableAny,
    __last1: *const tuple_tuple_CopyableAny,
    __first2: *mut tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    let unwrapped_range = __unwrap_range_fd96(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d041(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1c46(__first2),
    );
    __rewrap_iter_f410(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a5be(
    __alloc: *mut allocator_419f,
    __first1: *const tuple_tuple_ElementOfImplCorpusType,
    __last1: *const tuple_tuple_ElementOfImplCorpusType,
    __first2: *mut tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_96e3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_05b2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_56c7(__first2),
    );
    __rewrap_iter_61f9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7c42(
    __alloc: *mut allocator_2ed2,
    __first1: *const tuple_59d1,
    __last1: *const tuple_59d1,
    __first2: *mut tuple_59d1,
) -> *mut tuple_59d1 {
    let unwrapped_range = __unwrap_range_0186(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ca9c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1774(__first2),
    );
    __rewrap_iter_07d2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d262(
    __alloc: *mut allocator_2980,
    __first1: *const tuple_07ea,
    __last1: *const tuple_07ea,
    __first2: *mut tuple_07ea,
) -> *mut tuple_07ea {
    let unwrapped_range = __unwrap_range_7795(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8dae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_823b(__first2),
    );
    __rewrap_iter_4266(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6baf(
    __alloc: *mut allocator_356a,
    __first1: *const tuple_e895,
    __last1: *const tuple_e895,
    __first2: *mut tuple_e895,
) -> *mut tuple_e895 {
    let unwrapped_range = __unwrap_range_c509(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_222e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ea0d(__first2),
    );
    __rewrap_iter_8b2d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c670(
    __alloc: *mut allocator_72b9,
    __first1: *const tuple_7caf,
    __last1: *const tuple_7caf,
    __first2: *mut tuple_7caf,
) -> *mut tuple_7caf {
    let unwrapped_range = __unwrap_range_faf6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_29c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_87de(__first2),
    );
    __rewrap_iter_71d9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_524a(
    __alloc: *mut allocator_11ad,
    __first1: *const tuple_8365,
    __last1: *const tuple_8365,
    __first2: *mut tuple_8365,
) -> *mut tuple_8365 {
    let unwrapped_range = __unwrap_range_272d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6c7e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4394(__first2),
    );
    __rewrap_iter_0fb2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8843(
    __alloc: *mut allocator_cdb2,
    __first1: *const tuple_d73d,
    __last1: *const tuple_d73d,
    __first2: *mut tuple_d73d,
) -> *mut tuple_d73d {
    let unwrapped_range = __unwrap_range_ce4c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_783f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6bfa(__first2),
    );
    __rewrap_iter_6e65(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_712c(
    __alloc: *mut allocator_d625,
    __first1: *const tuple_f893,
    __last1: *const tuple_f893,
    __first2: *mut tuple_f893,
) -> *mut tuple_f893 {
    let unwrapped_range = __unwrap_range_2405(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_98a3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_2a70(__first2),
    );
    __rewrap_iter_016d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5fa6(
    __alloc: *mut allocator_tuple_variant_Flag_Flag,
    __first1: *const tuple_variant_Flag_Flag,
    __last1: *const tuple_variant_Flag_Flag,
    __first2: *mut tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    let unwrapped_range = __unwrap_range_ed12(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0e33(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ccf8(__first2),
    );
    __rewrap_iter_bf95(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6433(
    __alloc: *mut allocator_tuple_vector_i32_i32,
    __first1: *const tuple_vector_i32_i32,
    __last1: *const tuple_vector_i32_i32,
    __first2: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    let unwrapped_range = __unwrap_range_127b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c1e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_bafe(__first2),
    );
    __rewrap_iter_56da(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ad67(
    __alloc: *mut allocator_tuple_u8_ElementOfImplCorpusType,
    __first1: *const tuple_u8_ElementOfImplCorpusType,
    __last1: *const tuple_u8_ElementOfImplCorpusType,
    __first2: *mut tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_6a0b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8a81(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_24d5(__first2),
    );
    __rewrap_iter_dc8a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9622(
    __alloc: *mut allocator_tuple_u32,
    __first1: *const tuple_u32,
    __last1: *const tuple_u32,
    __first2: *mut tuple_u32,
) -> *mut tuple_u32 {
    let unwrapped_range = __unwrap_range_725b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bab5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_tuple_u32_ptr_1733(__first2),
    );
    __rewrap_iter_tuple_u32_ptr_4f31(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d861(
    __alloc: allocator_8ccc,
    __first1: *const variant_i8_ElementOfImplCorpusType,
    __last1: *const variant_i8_ElementOfImplCorpusType,
    __first2: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    let unwrapped_range = __unwrap_range_b0bf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6e56(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e4f7(__first2),
    );
    __rewrap_iter_d4bd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bf0f(
    __alloc: *mut allocator_32cd,
    __first1: *const variant_CopyableAny_dc04,
    __last1: *const variant_CopyableAny_dc04,
    __first2: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    let unwrapped_range = __unwrap_range_6baf(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_67a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_52f7(__first2),
    );
    __rewrap_iter_118f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5425(
    __alloc: *mut allocator_a290,
    __first1: *const variant_CopyableAny_f486,
    __last1: *const variant_CopyableAny_f486,
    __first2: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    let unwrapped_range = __unwrap_range_3709(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3fbf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5164(__first2),
    );
    __rewrap_iter_d2a5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a0d6(
    __alloc: *mut allocator_6ab5,
    __first1: *const variant_ede0,
    __last1: *const variant_ede0,
    __first2: *mut variant_ede0,
) -> *mut variant_ede0 {
    let unwrapped_range = __unwrap_range_646b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e9e5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d647(__first2),
    );
    __rewrap_iter_ba91(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cd96(
    __alloc: allocator_39d9,
    __first1: *const variant_ElementOfImplCorpusType_i32,
    __last1: *const variant_ElementOfImplCorpusType_i32,
    __first2: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    let unwrapped_range = __unwrap_range_0433(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bd43(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_38dd(__first2),
    );
    __rewrap_iter_abd9(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0e16(
    __alloc: *mut allocator_aca7,
    __first1: *const variant_d3fa,
    __last1: *const variant_d3fa,
    __first2: *mut variant_d3fa,
) -> *mut variant_d3fa {
    let unwrapped_range = __unwrap_range_d6fd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0f34(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3258(__first2),
    );
    __rewrap_iter_a942(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_48ec(
    __alloc: *mut allocator_c0b9,
    __first1: *const variant_e1d0,
    __last1: *const variant_e1d0,
    __first2: *mut variant_e1d0,
) -> *mut variant_e1d0 {
    let unwrapped_range = __unwrap_range_167f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3305(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f3f9(__first2),
    );
    __rewrap_iter_9748(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b3fa(
    __alloc: allocator_e7a9,
    __first1: *const variant_ElementOfImplCorpusType_u32,
    __last1: *const variant_ElementOfImplCorpusType_u32,
    __first2: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    let unwrapped_range = __unwrap_range_b203(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_21ed(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_dd7e(__first2),
    );
    __rewrap_iter_daa8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_34ec(
    __alloc: *mut allocator_d56d,
    __first1: *const variant_09ab,
    __last1: *const variant_09ab,
    __first2: *mut variant_09ab,
) -> *mut variant_09ab {
    let unwrapped_range = __unwrap_range_95f3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_64ea(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ee3b(__first2),
    );
    __rewrap_iter_bbb0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2b64(
    __alloc: *mut allocator_856f,
    __first1: *const variant_00fe,
    __last1: *const variant_00fe,
    __first2: *mut variant_00fe,
) -> *mut variant_00fe {
    let unwrapped_range = __unwrap_range_a49d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_18ae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5c9e(__first2),
    );
    __rewrap_iter_7f18(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6923(
    __alloc: *mut allocator_1975,
    __first1: *const variant_37e9,
    __last1: *const variant_37e9,
    __first2: *mut variant_37e9,
) -> *mut variant_37e9 {
    let unwrapped_range = __unwrap_range_c56b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_dde1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_14ff(__first2),
    );
    __rewrap_iter_091d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_27a1(
    __alloc: *mut allocator_f876,
    __first1: *const variant_1f78,
    __last1: *const variant_1f78,
    __first2: *mut variant_1f78,
) -> *mut variant_1f78 {
    let unwrapped_range = __unwrap_range_8940(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7fff(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6ee0(__first2),
    );
    __rewrap_iter_b52c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_17ee(
    __alloc: allocator_variant_Flag_Flag,
    __first1: *const variant_Flag_Flag,
    __last1: *const variant_Flag_Flag,
    __first2: *mut variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    let unwrapped_range = __unwrap_range_c093(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8c59(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4dc1(__first2),
    );
    __rewrap_iter_346d(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cf7a(
    __alloc: *mut allocator_vector_Edge,
    __first1: *const vector_Edge,
    __last1: *const vector_Edge,
    __first2: *mut vector_Edge,
) -> *mut vector_Edge {
    let unwrapped_range = __unwrap_range_ce76(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_762d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_vector_Edge_ptr_6932(__first2),
    );
    __rewrap_iter_vector_Edge_ptr_b079(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2e4e(
    __alloc: *mut allocator_vector_i32,
    __first1: *const vector_i32,
    __last1: *const vector_i32,
    __first2: *mut vector_i32,
) -> *mut vector_i32 {
    let unwrapped_range = __unwrap_range_58f0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_65c1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_vector_i32_ptr_f0ee(__first2),
    );
    __rewrap_iter_vector_i32_ptr_c0a2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e004(
    __alloc: *mut allocator_vector_string,
    __first1: *const vector_string,
    __last1: *const vector_string,
    __first2: *mut vector_string,
) -> *mut vector_string {
    let unwrapped_range = __unwrap_range_853d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_14e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9dff(__first2),
    );
    __rewrap_iter_f9a8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4f41(
    __alloc: *mut allocator_Matcher_Node_ptr,
    __first1: *const Matcher_Node_ptr,
    __last1: *const Matcher_Node_ptr,
    __first2: *mut Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    let unwrapped_range = __unwrap_range_310e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_00a2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_78c0(__first2),
    );
    __rewrap_iter_5638(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_4c50(
    __alloc: *mut allocator_u8,
    __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_f03a5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_6667(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u8_ptr_6b9a(__first2),
    );
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u32_2262(
    __alloc: *mut allocator_u32,
    __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __first2: *mut u32,
) -> *mut u32 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_79dd5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u32_23db(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u32_ptr_9efb(__first2),
    );
    __rewrap_iter_u32_ptr_u32_ptr_7e41(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_c2f3(
    __alloc: *mut __Cr_allocator_u16_52d2b,
    __first1: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_iterator_iterator_iterator_iterator_35_834a9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_27ae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_u16_ptr_e878(__first2),
    );
    __rewrap_iter_u16_ptr_u16_ptr_246f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_c8a6(
    __alloc: __Cr_allocator_u16_52d2b,
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __unwrap_range_f78f(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_allocator_u16_const_u16_u16_0_allocator_u16_ref_u16_ptr_u16_ptr_u16_ptr_355_a72e2(__alloc, unwrapped_range.first, unwrapped_range.second, __unwrap_iter_u16_ptr_e878(__first2));
    __rewrap_iter_u16_ptr_u16_ptr_246f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9079(
    __alloc: allocator_DefaultExportKind,
    __first1: *const DefaultExportKind,
    __last1: *const DefaultExportKind,
    __first2: *mut DefaultExportKind,
) -> *mut DefaultExportKind {
    let unwrapped_range = __unwrap_range_41f0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5375(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f9b0(__first2),
    );
    __rewrap_iter_9fa6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4980(
    __alloc: allocator_DriverActionKind,
    __first1: *const DriverActionKind,
    __last1: *const DriverActionKind,
    __first2: *mut DriverActionKind,
) -> *mut DriverActionKind {
    let unwrapped_range = __unwrap_range_0078(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5627(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_90e9(__first2),
    );
    __rewrap_iter_8683(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9173(
    __alloc: allocator_EdgeKind,
    __first1: *const EdgeKind,
    __last1: *const EdgeKind,
    __first2: *mut EdgeKind,
) -> *mut EdgeKind {
    let unwrapped_range = __unwrap_range_cfba(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fdcb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_EdgeKind_ptr_426c(__first2),
    );
    __rewrap_iter_EdgeKind_ptr_fb9a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_OpKind_e84a(
    __alloc: allocator_OpKind,
    __first1: *const OpKind,
    __last1: *const OpKind,
    __first2: *mut OpKind,
) -> *mut OpKind {
    let unwrapped_range = __unwrap_range_const_OpKind_ptr_7301(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_OpKind_c0c6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_OpKind_ptr_afb2(__first2),
    );
    __rewrap_iter_OpKind_ptr_c687(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_22a7(
    __alloc: allocator_SyntheticModuleKind,
    __first1: *const SyntheticModuleKind,
    __last1: *const SyntheticModuleKind,
    __first2: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    let unwrapped_range = __unwrap_range_99e6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a15d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_588a(__first2),
    );
    __rewrap_iter_bd70(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3eda(
    __alloc: allocator_ThenSettleKind,
    __first1: *const ThenSettleKind,
    __last1: *const ThenSettleKind,
    __first2: *mut ThenSettleKind,
) -> *mut ThenSettleKind {
    let unwrapped_range = __unwrap_range_9082(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3856(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6ac6(__first2),
    );
    __rewrap_iter_f8f0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b6a5(
    __alloc: allocator_WrapperKind,
    __first1: *const WrapperKind,
    __last1: *const WrapperKind,
    __first2: *mut WrapperKind,
) -> *mut WrapperKind {
    let unwrapped_range = __unwrap_range_2072(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_78c1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WrapperKind_ptr_b051(__first2),
    );
    __rewrap_iter_WrapperKind_ptr_fe3a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cd37(
    __alloc: allocator_Local_String_,
    __first1: *const Local_String_,
    __last1: *const Local_String_,
    __first2: *mut Local_String_,
) -> *mut Local_String_ {
    let unwrapped_range = __unwrap_range_fe4a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_14d0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_28a8(__first2),
    );
    __rewrap_iter_40fe(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fc41(
    __alloc: allocator_MemoryRange,
    __first1: *mut MemoryRange,
    __last1: *mut MemoryRange,
    __first2: *mut MemoryRange,
) -> *mut MemoryRange {
    let unwrapped_range = __unwrap_range_MemoryRange_ptr_MemoryRange_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b6cf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_MemoryRange_ptr_d051(__first2),
    );
    __rewrap_iter_MemoryRange_ptr_12e0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Chunk_2f48(
    __alloc: __Cr_allocator_Chunk_3b87f,
    __first1: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last1: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __first2: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    let unwrapped_range = __unwrap_range_const_Chunk_ptr_const_Chunk_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Chunk_4914(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Chunk_ptr_bddd(__first2),
    );
    __rewrap_iter_Chunk_ptr_b211(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bd22(
    __alloc: allocator_SharedFlag,
    __first1: *const SharedFlag,
    __last1: *const SharedFlag,
    __first2: *mut SharedFlag,
) -> *mut SharedFlag {
    let unwrapped_range = __unwrap_range_d16f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0a53(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_SharedFlag_ptr_c27e(__first2),
    );
    __rewrap_iter_SharedFlag_ptr_03f8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c835(
    __alloc: allocator_SharedFlag,
    __first1: __wrap_iter_const_SharedFlag_ptr,
    __last1: __wrap_iter_const_SharedFlag_ptr,
    __first2: *mut SharedFlag,
) -> *mut SharedFlag {
    let unwrapped_range = __unwrap_range_d3a8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0a53(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_SharedFlag_ptr_c27e(__first2),
    );
    __rewrap_iter_SharedFlag_ptr_03f8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_dc03(
    __alloc: allocator_ScopeType,
    __first1: *const ScopeIterator_ScopeType,
    __last1: *const ScopeIterator_ScopeType,
    __first2: *mut ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    let unwrapped_range = __unwrap_range_6b31(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c578(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ScopeType_ptr_ba88(__first2),
    );
    __rewrap_iter_ScopeType_ptr_92eb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_85db(
    __alloc: allocator_ObjectRequest,
    __first1: *const InnerPointerResolutionTest_ObjectRequest,
    __last1: *const InnerPointerResolutionTest_ObjectRequest,
    __first2: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    let unwrapped_range = __unwrap_range_0a89(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0982(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3bf5(__first2),
    );
    __rewrap_iter_13ee(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_94f7(
    __alloc: allocator_SnapshotScopeId,
    __first1: *const SnapshotScopeId,
    __last1: *const SnapshotScopeId,
    __first2: *mut SnapshotScopeId,
) -> *mut SnapshotScopeId {
    let unwrapped_range = __unwrap_range_75e3(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a55b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0344(__first2),
    );
    __rewrap_iter_1fca(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2e17(
    __alloc: allocator_FlagAndName,
    __first1: *const FlagAndName,
    __last1: *const FlagAndName,
    __first2: *mut FlagAndName,
) -> *mut FlagAndName {
    let unwrapped_range = __unwrap_range_f017(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fc31(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FlagAndName_ptr_d42a(__first2),
    );
    __rewrap_iter_FlagAndName_ptr_cf7f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_aa0e(
    __alloc: allocator_FlagAndName,
    __first1: __wrap_iter_const_FlagAndName_ptr,
    __last1: __wrap_iter_const_FlagAndName_ptr,
    __first2: *mut FlagAndName,
) -> *mut FlagAndName {
    let unwrapped_range = __unwrap_range_de7e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fc31(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FlagAndName_ptr_d42a(__first2),
    );
    __rewrap_iter_FlagAndName_ptr_cf7f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a55a(
    __alloc: allocator_Handle_FixedArray,
    __first1: __wrap_iter_Handle_FixedArray_ptr,
    __last1: __wrap_iter_Handle_FixedArray_ptr,
    __first2: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    let unwrapped_range = __unwrap_range_9e83(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_07cb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_36f0(__first2),
    );
    __rewrap_iter_e4e6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ee36(
    __alloc: allocator_Handle_JSArray,
    __first1: *const Handle_JSArray,
    __last1: *const Handle_JSArray,
    __first2: *mut Handle_JSArray,
) -> *mut Handle_JSArray {
    let unwrapped_range = __unwrap_range_a604(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_03a0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_492b(__first2),
    );
    __rewrap_iter_7e8c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_16ea(
    __alloc: allocator_HeapEntry_ptr,
    __first1: *const *mut HeapEntry,
    __last1: *const *mut HeapEntry,
    __first2: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    let unwrapped_range = __unwrap_range_d3fb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b25a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4575(__first2),
    );
    __rewrap_iter_f94b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_cd33(
    __alloc: allocator_MachineType,
    __first1: *const MachineType,
    __last1: *const MachineType,
    __first2: *mut MachineType,
) -> *mut MachineType {
    let unwrapped_range = __unwrap_range_fdd1(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_080d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_MachineType_ptr_5dda(__first2),
    );
    __rewrap_iter_MachineType_ptr_e2f1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2a3d(
    __alloc: allocator_MachineType,
    __first1: __wrap_iter_const_MachineType_ptr,
    __last1: __wrap_iter_const_MachineType_ptr,
    __first2: *mut MachineType,
) -> *mut MachineType {
    let unwrapped_range = __unwrap_range_630e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_080d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_MachineType_ptr_5dda(__first2),
    );
    __rewrap_iter_MachineType_ptr_e2f1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4403(
    __alloc: allocator_MicrotaskQueueTestConfig,
    __first1: *const MicrotaskQueueTestConfig,
    __last1: *const MicrotaskQueueTestConfig,
    __first2: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    let unwrapped_range = __unwrap_range_0af6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b198(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5e68(__first2),
    );
    __rewrap_iter_d9d1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4c6c(
    __alloc: allocator_MicrotaskQueueTestConfig,
    __first1: __wrap_iter_36f7,
    __last1: __wrap_iter_36f7,
    __first2: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    let unwrapped_range = __unwrap_range_2054(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b198(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5e68(__first2),
    );
    __rewrap_iter_d9d1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c763(
    __alloc: allocator_NumberFormatSpan,
    __first1: *const NumberFormatSpan,
    __last1: *const NumberFormatSpan,
    __first2: *mut NumberFormatSpan,
) -> *mut NumberFormatSpan {
    let unwrapped_range = __unwrap_range_4dbd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ce94(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_bb98(__first2),
    );
    __rewrap_iter_93fe(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_546e(
    __alloc: allocator_FunctionId,
    __first1: *const Runtime_FunctionId,
    __last1: *const Runtime_FunctionId,
    __first2: *mut Runtime_FunctionId,
) -> *mut Runtime_FunctionId {
    let unwrapped_range = __unwrap_range_03aa(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c152(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FunctionId_ptr_362c(__first2),
    );
    __rewrap_iter_FunctionId_ptr_9942(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d596(
    __alloc: allocator_FunctionId,
    __first1: __wrap_iter_const_FunctionId_ptr,
    __last1: __wrap_iter_const_FunctionId_ptr,
    __first2: *mut Runtime_FunctionId,
) -> *mut Runtime_FunctionId {
    let unwrapped_range = __unwrap_range_13cc(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c152(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FunctionId_ptr_362c(__first2),
    );
    __rewrap_iter_FunctionId_ptr_9942(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_aa2a(
    __alloc: allocator_Tagged_Object,
    __first1: *const Tagged_Object,
    __last1: *const Tagged_Object,
    __first2: *mut Tagged_Object,
) -> *mut Tagged_Object {
    let unwrapped_range = __unwrap_range_4ec2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_13c4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4d5e(__first2),
    );
    __rewrap_iter_5bf6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9ae0(
    __alloc: allocator_ParameterType,
    __first1: *const ParameterType,
    __last1: *const ParameterType,
    __first2: *mut ParameterType,
) -> *mut ParameterType {
    let unwrapped_range = __unwrap_range_2cba(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_850b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7b84(__first2),
    );
    __rewrap_iter_77f7(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_160a(
    __alloc: allocator_AllocatedOperand,
    __first1: *const AllocatedOperand,
    __last1: *const AllocatedOperand,
    __first2: *mut AllocatedOperand,
) -> *mut AllocatedOperand {
    let unwrapped_range = __unwrap_range_eebd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4a78(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_be63(__first2),
    );
    __rewrap_iter_a0e1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_78f9(
    __alloc: allocator_ConstantOperand,
    __first1: *const ConstantOperand,
    __last1: *const ConstantOperand,
    __first2: *mut ConstantOperand,
) -> *mut ConstantOperand {
    let unwrapped_range = __unwrap_range_88dd(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f7c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_32b4(__first2),
    );
    __rewrap_iter_7446(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_088d(
    __alloc: allocator_ElementAccess,
    __first1: *const ElementAccess,
    __last1: *const ElementAccess,
    __first2: *mut ElementAccess,
) -> *mut ElementAccess {
    let unwrapped_range = __unwrap_range_afb6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c3eb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4d10(__first2),
    );
    __rewrap_iter_a3aa(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_569b(
    __alloc: allocator_InstructionOperand,
    __first1: *const InstructionOperand,
    __last1: *const InstructionOperand,
    __first2: *mut InstructionOperand,
) -> *mut InstructionOperand {
    let unwrapped_range = __unwrap_range_0b89(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6b34(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_cdf1(__first2),
    );
    __rewrap_iter_243f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_84a7(
    __alloc: allocator_WriteBarrierKind,
    __first1: *const WriteBarrierKind,
    __last1: *const WriteBarrierKind,
    __first2: *mut WriteBarrierKind,
) -> *mut WriteBarrierKind {
    let unwrapped_range = __unwrap_range_de55(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b481(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6ae7(__first2),
    );
    __rewrap_iter_3e77(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4f1c(
    __alloc: allocator_WriteBarrierKind,
    __first1: __wrap_iter_const_WriteBarrierKind_ptr,
    __last1: __wrap_iter_const_WriteBarrierKind_ptr,
    __first2: *mut WriteBarrierKind,
) -> *mut WriteBarrierKind {
    let unwrapped_range = __unwrap_range_d0b8(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b481(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6ae7(__first2),
    );
    __rewrap_iter_3e77(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ba78_allocator_SharedOperator_ref(
    __alloc: __Cr_allocator_SharedOperator_e1a16,
    __first1: *const SharedOperator,
    __last1: *const SharedOperator,
    __first2: *mut SharedOperator,
) -> *mut SharedOperator {
    let unwrapped_range = __unwrap_range_fdc0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6365(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_cae6(__first2),
    );
    __rewrap_iter_31fb(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6fe5(
    __alloc: __Cr_allocator_SharedOperator_da978,
    __first1: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last1: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __first2: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    let unwrapped_range = __unwrap_range_c925(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_024b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_49f4(__first2),
    );
    __rewrap_iter_3af8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d722(
    __alloc: allocator_PureOperator,
    __first1: *const PureOperator,
    __last1: *const PureOperator,
    __first2: *mut PureOperator,
) -> *mut PureOperator {
    let unwrapped_range = __unwrap_range_473b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5202(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_PureOperator_ptr_0603(__first2),
    );
    __rewrap_iter_PureOperator_ptr_934e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_baac(
    __alloc: allocator_BinaryOperation,
    __first1: *const BinaryOperation,
    __last1: *const BinaryOperation,
    __first2: *mut BinaryOperation,
) -> *mut BinaryOperation {
    let unwrapped_range = __unwrap_range_0e01(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5895(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f30e(__first2),
    );
    __rewrap_iter_1c22(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ee55(
    __alloc: allocator_LoadWithToInt64Extension,
    __first1: *const LoadWithToInt64Extension,
    __last1: *const LoadWithToInt64Extension,
    __first2: *mut LoadWithToInt64Extension,
) -> *mut LoadWithToInt64Extension {
    let unwrapped_range = __unwrap_range_767a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d9e5_allocator_LoadWithToInt64Extension_ref(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4172(__first2),
    );
    __rewrap_iter_9251(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9332(
    __alloc: allocator_MachInst2,
    __first1: *const MachInst2,
    __last1: *const MachInst2,
    __first2: *mut MachInst2,
) -> *mut MachInst2 {
    let unwrapped_range = __unwrap_range_4457(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_86b1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_MachInst2_ptr_24b6(__first2),
    );
    __rewrap_iter_MachInst2_ptr_be73(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_618e(
    __alloc: allocator_MemoryAccess,
    __first1: *const MemoryAccess,
    __last1: *const MemoryAccess,
    __first2: *mut MemoryAccess,
) -> *mut MemoryAccess {
    let unwrapped_range = __unwrap_range_6773(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e7a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_MemoryAccess_ptr_0531(__first2),
    );
    __rewrap_iter_MemoryAccess_ptr_47ab(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_34e1(
    __alloc: allocator_AddOrSub128,
    __first1: *const AddOrSub128,
    __last1: *const AddOrSub128,
    __first2: *mut AddOrSub128,
) -> *mut AddOrSub128 {
    let unwrapped_range = __unwrap_range_839b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_71a1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_AddOrSub128_ptr_f2dd(__first2),
    );
    __rewrap_iter_AddOrSub128_ptr_29cf(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1fd7(
    __alloc: allocator_ArchShuffle,
    __first1: *const ArchShuffle,
    __last1: *const ArchShuffle,
    __first2: *mut ArchShuffle,
) -> *mut ArchShuffle {
    let unwrapped_range = __unwrap_range_e627(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b10e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ArchShuffle_ptr_9fcd(__first2),
    );
    __rewrap_iter_ArchShuffle_ptr_c797(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d764(
    __alloc: allocator_BoundedLoop,
    __first1: *const BoundedLoop,
    __last1: *const BoundedLoop,
    __first2: *mut BoundedLoop,
) -> *mut BoundedLoop {
    let unwrapped_range = __unwrap_range_ba6b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_43cb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_BoundedLoop_ptr_1c70(__first2),
    );
    __rewrap_iter_BoundedLoop_ptr_69d1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b759(
    __alloc: allocator_BoundedPartialLoop,
    __first1: *const BoundedPartialLoop,
    __last1: *const BoundedPartialLoop,
    __first2: *mut BoundedPartialLoop,
) -> *mut BoundedPartialLoop {
    let unwrapped_range = __unwrap_range_17e2(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e80c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4f5b(__first2),
    );
    __rewrap_iter_8bb8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_00fe(
    __alloc: allocator_Float32Type,
    __first1: *const Float32Type,
    __last1: *const Float32Type,
    __first2: *mut Float32Type,
) -> *mut Float32Type {
    let unwrapped_range = __unwrap_range_aeb4(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_05bb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Float32Type_ptr_5678(__first2),
    );
    __rewrap_iter_Float32Type_ptr_6dfc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c8e7(
    __alloc: allocator_Float64Type,
    __first1: *const Float64Type,
    __last1: *const Float64Type,
    __first2: *mut Float64Type,
) -> *mut Float64Type {
    let unwrapped_range = __unwrap_range_d472(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_28f4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Float64Type_ptr_0330(__first2),
    );
    __rewrap_iter_Float64Type_ptr_d54c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1b02(
    __alloc: allocator_OverflowBinopOp,
    __first1: *const OverflowBinopOp,
    __last1: *const OverflowBinopOp,
    __first2: *mut OverflowBinopOp,
) -> *mut OverflowBinopOp {
    let unwrapped_range = __unwrap_range_9b10(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2602(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e9b2(__first2),
    );
    __rewrap_iter_7e90(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a218(
    __alloc: allocator_ShuffleWithZeroInput,
    __first1: *const ShuffleWithZeroInput,
    __last1: *const ShuffleWithZeroInput,
    __first2: *mut ShuffleWithZeroInput,
) -> *mut ShuffleWithZeroInput {
    let unwrapped_range = __unwrap_range_5c2e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4066(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_3e3f(__first2),
    );
    __rewrap_iter_09fa(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_024a(
    __alloc: allocator_SwizzleConstants,
    __first1: *const SwizzleConstants,
    __last1: *const SwizzleConstants,
    __first2: *mut SwizzleConstants,
) -> *mut SwizzleConstants {
    let unwrapped_range = __unwrap_range_656d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5e35(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_36b0(__first2),
    );
    __rewrap_iter_210f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ba78(
    __alloc: allocator_Word32Type,
    __first1: *const Word32Type,
    __last1: *const Word32Type,
    __first2: *mut Word32Type,
) -> *mut Word32Type {
    let unwrapped_range = __unwrap_range_f595(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ee34(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Word32Type_ptr_b654(__first2),
    );
    __rewrap_iter_Word32Type_ptr_6ab3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c68d(
    __alloc: allocator_Word64Type,
    __first1: *const Word64Type,
    __last1: *const Word64Type,
    __first2: *mut Word64Type,
) -> *mut Word64Type {
    let unwrapped_range = __unwrap_range_be84(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b47e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Word64Type_ptr_df55(__first2),
    );
    __rewrap_iter_Word64Type_ptr_fe9e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3564(
    __alloc: *mut allocator_TestCaseData,
    __first1: *const TestCaseData,
    __last1: *const TestCaseData,
    __first2: *mut TestCaseData,
) -> *mut TestCaseData {
    let unwrapped_range = __unwrap_range_f688(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_54f0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TestCaseData_ptr_3b40(__first2),
    );
    __rewrap_iter_TestCaseData_ptr_3c51(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Flag_6f69(
    __alloc: allocator_Flag,
    __first1: *const Flag,
    __last1: *const Flag,
    __first2: *mut Flag,
) -> *mut Flag {
    let unwrapped_range = __unwrap_range_const_Flag_ptr_const_Flag_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Flag_const_Flag_Flag_0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Flag_ptr_3d36(__first2),
    );
    __rewrap_iter_Flag_ptr_0e89(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1539(
    __alloc: allocator_Node_ptr,
    __first1: *const *mut Node,
    __last1: *const *mut Node,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __unwrap_range_be3a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cba4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_b02b(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_0c71(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e282(
    __alloc: allocator_Symbol_ptr,
    __first1: *const *mut Symbol,
    __last1: *const *mut Symbol,
    __first2: *mut *mut Symbol,
) -> *mut *mut Symbol {
    let unwrapped_range = __unwrap_range_5023(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9f2e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Symbol_ptr_ptr_8a96(__first2),
    );
    __rewrap_iter_Symbol_ptr_ptr_3717(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0a47(
    __alloc: *mut allocator_BreakPoint,
    __first1: *const BreakHandler_BreakPoint,
    __last1: *const BreakHandler_BreakPoint,
    __first2: *mut BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    let unwrapped_range = __unwrap_range_6589(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d9e5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_BreakPoint_ptr_ae0a(__first2),
    );
    __rewrap_iter_BreakPoint_ptr_e8d1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1cf1(
    __alloc: *mut allocator_BreakpointValues,
    __first1: *const CollectValuesBreakHandler_BreakpointValues,
    __last1: *const CollectValuesBreakHandler_BreakpointValues,
    __first2: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    let unwrapped_range = __unwrap_range_6101(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4f42(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5225(__first2),
    );
    __rewrap_iter_d622(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f9c5(
    __alloc: *mut allocator_DebugSideTableEntry,
    __first1: *const DebugSideTableEntry,
    __last1: *const DebugSideTableEntry,
    __first2: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    let unwrapped_range = __unwrap_range_218c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_844f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_306b(__first2),
    );
    __rewrap_iter_d2b6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ffef(
    __alloc: allocator_AddressType,
    __first1: *const AddressType,
    __last1: *const AddressType,
    __first2: *mut AddressType,
) -> *mut AddressType {
    let unwrapped_range = __unwrap_range_2fda(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2494(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_AddressType_ptr_a6d4(__first2),
    );
    __rewrap_iter_AddressType_ptr_5162(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c6e6(
    __alloc: allocator_AddressType,
    __first1: __wrap_iter_const_AddressType_ptr,
    __last1: __wrap_iter_const_AddressType_ptr,
    __first2: *mut AddressType,
) -> *mut AddressType {
    let unwrapped_range = __unwrap_range_8f45(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2494(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_AddressType_ptr_a6d4(__first2),
    );
    __rewrap_iter_AddressType_ptr_5162(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6a1b(
    __alloc: allocator_CompileType,
    __first1: *const CompileType,
    __last1: *const CompileType,
    __first2: *mut CompileType,
) -> *mut CompileType {
    let unwrapped_range = __unwrap_range_2ced(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0f30(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_CompileType_ptr_1694(__first2),
    );
    __rewrap_iter_CompileType_ptr_d9c1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a6c5(
    __alloc: allocator_CompileType,
    __first1: __wrap_iter_const_CompileType_ptr,
    __last1: __wrap_iter_const_CompileType_ptr,
    __first2: *mut CompileType,
) -> *mut CompileType {
    let unwrapped_range = __unwrap_range_3eb0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0f30(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_CompileType_ptr_1694(__first2),
    );
    __rewrap_iter_CompileType_ptr_d9c1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Value_770d(
    __alloc: __Cr_allocator_Value_dfcb7,
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    let unwrapped_range =
        __Cr___unwrap_range_const_Value_ptr_const_Value_ptr_Value_ptr_Value_ptr_35_5cbc1(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Value_59dc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Value_ptr_a5dc(__first2),
    );
    __rewrap_iter_Value_ptr_1acc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fd7c(
    __alloc: allocator_FuzzExtMulPairwiseTree,
    __first1: *const FuzzExtMulPairwiseTree,
    __last1: *const FuzzExtMulPairwiseTree,
    __first2: *mut FuzzExtMulPairwiseTree,
) -> *mut FuzzExtMulPairwiseTree {
    let unwrapped_range = __unwrap_range_056e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d4a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_296b(__first2),
    );
    __rewrap_iter_5414(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f1f8(
    __alloc: allocator_GenericKind,
    __first1: *const GenericKind,
    __last1: *const GenericKind,
    __first2: *mut GenericKind,
) -> *mut GenericKind {
    let unwrapped_range = __unwrap_range_34ab(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4691(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_GenericKind_ptr_79cc(__first2),
    );
    __rewrap_iter_GenericKind_ptr_b41c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7b80(
    __alloc: allocator_GenericKind,
    __first1: __wrap_iter_GenericKind_ptr,
    __last1: __wrap_iter_GenericKind_ptr,
    __first2: *mut GenericKind,
) -> *mut GenericKind {
    let unwrapped_range = __unwrap_range_5e17(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ff87(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_GenericKind_ptr_79cc(__first2),
    );
    __rewrap_iter_GenericKind_ptr_b41c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0007(
    __alloc: allocator_Nullability,
    __first1: *const Nullability,
    __last1: *const Nullability,
    __first2: *mut Nullability,
) -> *mut Nullability {
    let unwrapped_range = __unwrap_range_8e4b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_67a9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Nullability_ptr_a5ff(__first2),
    );
    __rewrap_iter_Nullability_ptr_8a3a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bf09(
    __alloc: allocator_TrapHandlerStyle,
    __first1: *const TrapHandlerStyle,
    __last1: *const TrapHandlerStyle,
    __first2: *mut TrapHandlerStyle,
) -> *mut TrapHandlerStyle {
    let unwrapped_range = __unwrap_range_fac5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_38b8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7f6f(__first2),
    );
    __rewrap_iter_4e11(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a2ba(
    __alloc: allocator_TrapHandlerStyle,
    __first1: __wrap_iter_const_TrapHandlerStyle_ptr,
    __last1: __wrap_iter_const_TrapHandlerStyle_ptr,
    __first2: *mut TrapHandlerStyle,
) -> *mut TrapHandlerStyle {
    let unwrapped_range = __unwrap_range_ce4d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_38b8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7f6f(__first2),
    );
    __rewrap_iter_4e11(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bc92(
    __alloc: allocator_ValueType,
    __first1: __wrap_iter_const_ValueType_ptr,
    __last1: __wrap_iter_const_ValueType_ptr,
    __first2: *mut ValueType,
) -> *mut ValueType {
    let unwrapped_range = __unwrap_range_8464(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a7a0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ValueType_ptr_e31a(__first2),
    );
    __rewrap_iter_ValueType_ptr_fa87(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d18d(
    __alloc: allocator_WasmCodeRange,
    __first1: *const WasmCodeRange,
    __last1: *const WasmCodeRange,
    __first2: *mut WasmCodeRange,
) -> *mut WasmCodeRange {
    let unwrapped_range = __unwrap_range_e8b5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_31c8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_eb1e(__first2),
    );
    __rewrap_iter_2ae8(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0880(
    __alloc: allocator_WasmOpcode,
    __first1: *const WasmOpcode,
    __last1: *const WasmOpcode,
    __first2: *mut WasmOpcode,
) -> *mut WasmOpcode {
    let unwrapped_range = __unwrap_range_0ddb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a935(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmOpcode_ptr_c6f9(__first2),
    );
    __rewrap_iter_WasmOpcode_ptr_0b58(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_24a6(
    __alloc: allocator_WasmOpcode,
    __first1: __wrap_iter_WasmOpcode_ptr,
    __last1: __wrap_iter_WasmOpcode_ptr,
    __first2: *mut WasmOpcode,
) -> *mut WasmOpcode {
    let unwrapped_range = __unwrap_range_a05c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3c55(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmOpcode_ptr_c6f9(__first2),
    );
    __rewrap_iter_WasmOpcode_ptr_0b58(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8a3f(
    __alloc: allocator_WasmValue,
    __first1: *const WasmValue,
    __last1: *const WasmValue,
    __first2: *mut WasmValue,
) -> *mut WasmValue {
    let unwrapped_range = __unwrap_range_294a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1203(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmValue_ptr_04f5(__first2),
    );
    __rewrap_iter_WasmValue_ptr_55a0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5349(
    __alloc: allocator_WasmValue,
    __first1: __wrap_iter_WasmValue_ptr,
    __last1: __wrap_iter_WasmValue_ptr,
    __first2: *mut WasmValue,
) -> *mut WasmValue {
    let unwrapped_range = __unwrap_range_9583(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8561(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_WasmValue_ptr_04f5(__first2),
    );
    __rewrap_iter_WasmValue_ptr_55a0(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7ba6(
    __alloc: allocator_FieldType,
    __first1: *const FieldType,
    __last1: *const FieldType,
    __first2: *mut FieldType,
) -> *mut FieldType {
    let unwrapped_range = __unwrap_range_ddd9(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b8a4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FieldType_ptr_731e(__first2),
    );
    __rewrap_iter_FieldType_ptr_c8ce(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_25b8(
    __alloc: allocator_FieldType,
    __first1: __wrap_iter_const_FieldType_ptr,
    __last1: __wrap_iter_const_FieldType_ptr,
    __first2: *mut FieldType,
) -> *mut FieldType {
    let unwrapped_range = __unwrap_range_7283(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b8a4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_FieldType_ptr_731e(__first2),
    );
    __rewrap_iter_FieldType_ptr_c8ce(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3e8d(
    __alloc: *mut allocator_RecursionGroup,
    __first1: *const RecursionGroup,
    __last1: *const RecursionGroup,
    __first2: *mut RecursionGroup,
) -> *mut RecursionGroup {
    let unwrapped_range = __unwrap_range_5914(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6b04(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_d0eb(__first2),
    );
    __rewrap_iter_6c89(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e5c6(
    __alloc: *mut allocator_SubType,
    __first1: *const SubType,
    __last1: *const SubType,
    __first2: *mut SubType,
) -> *mut SubType {
    let unwrapped_range = __unwrap_range_c35b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_be26(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_SubType_ptr_b029(__first2),
    );
    __rewrap_iter_SubType_ptr_4b4b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f1ef(
    __alloc: allocator_ValType,
    __first1: *const ValType,
    __last1: *const ValType,
    __first2: *mut ValType,
) -> *mut ValType {
    let unwrapped_range = __unwrap_range_e15c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c2aa(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ValType_ptr_b4a4(__first2),
    );
    __rewrap_iter_ValType_ptr_adc3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_96c4(
    __alloc: allocator_ValType,
    __first1: __wrap_iter_const_ValType_ptr,
    __last1: __wrap_iter_const_ValType_ptr,
    __first2: *mut ValType,
) -> *mut ValType {
    let unwrapped_range = __unwrap_range_6f4f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c2aa(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_ValType_ptr_b4a4(__first2),
    );
    __rewrap_iter_ValType_ptr_adc3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4a12(
    __alloc: allocator_void_ptr,
    __first1: *const *mut rt::c_void,
    __last1: *const *mut rt::c_void,
    __first2: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    let unwrapped_range = __unwrap_range_245b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4c60(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_void_ptr_ptr_ae20(__first2),
    );
    __rewrap_iter_void_ptr_ptr_c3b9(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_ec599(
    __alloc: *mut __Cr_allocator_Chunk_773b5,
    __first: *mut ChunkSource_Chunk,
    __last: *mut ChunkSource_Chunk,
    __result: *mut ChunkSource_Chunk,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Chunk_Chunk_ptr_141_5e8f7(__result) as *mut rt::c_void,
        __Cr___to_address_Chunk_Chunk_ptr_141_5e8f7(__first) as *const rt::c_void,
        size_of::<ChunkSource_Chunk>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Value_Value_ptr_allocator_Value_ref_Value_ptr_Value_ptr_Value_p_c1aae(
    __alloc: *mut __Cr_allocator_Value_56af6,
    __first: *mut Value,
    __last: *mut Value,
    mut __result: *mut Value,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_643f);
        __make_exception_guard_4e0d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Value_3ba48::construct_Value_Value_0(
                *__alloc,
                __Cr___to_address_Value_Value_ptr_141_1c6d2(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_643f::__complete(&raw mut guard);
        __allocator_destroy_allocator_Value_b26d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7a1b(
    __alloc: *mut allocator_AnyInvocable_fn,
    __first: *mut absl_AnyInvocable_fn_1c00c,
    __last: *mut absl_AnyInvocable_fn_1c00c,
    mut __result: *mut absl_AnyInvocable_fn_1c00c,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_72ef);
        __make_exception_guard_fa0c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_69c6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_AnyInvocable_fn::construct_AnyInvocable_fn_a905(
                *__alloc,
                __to_address_AnyInvocable_fn(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_72ef::__complete(&raw mut guard);
        __allocator_destroy_fcda(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_70a1(
    __alloc: *mut allocator_const_string_ptr,
    __first: *mut *const string,
    __last: *mut *const string,
    __result: *mut *const string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_string_ptr(__result) as *mut rt::c_void,
        __to_address_const_string_ptr(__first) as *const rt::c_void,
        size_of::<*const string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6b7b(
    __alloc: *mut allocator_504b,
    __first: *mut *const MatcherDescriberInterface,
    __last: *mut *const MatcherDescriberInterface,
    __result: *mut *const MatcherDescriberInterface,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_d6fb(__result) as *mut rt::c_void,
        __to_address_d6fb(__first) as *const rt::c_void,
        size_of::<*const MatcherDescriberInterface>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e892(
    __alloc: *mut allocator_const_TestInfo_ptr,
    __first: *mut *const TestInfo,
    __last: *mut *const TestInfo,
    __result: *mut *const TestInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_TestInfo_ptr(__result) as *mut rt::c_void,
        __to_address_const_TestInfo_ptr(__first) as *const rt::c_void,
        size_of::<*const TestInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_717e(
    __alloc: *mut allocator_894b,
    __first: *mut *const SnapshotSourceScopeData,
    __last: *mut *const SnapshotSourceScopeData,
    __result: *mut *const SnapshotSourceScopeData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_6c81(__result) as *mut rt::c_void,
        __to_address_6c81(__first) as *const rt::c_void,
        size_of::<*const SnapshotSourceScopeData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0a60(
    __alloc: *mut allocator_const_HeapGraphEdge_ptr,
    __first: *mut *const HeapGraphEdge,
    __last: *mut *const HeapGraphEdge,
    __result: *mut *const HeapGraphEdge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_HeapGraphEdge_ptr(__result) as *mut rt::c_void,
        __to_address_const_HeapGraphEdge_ptr(__first) as *const rt::c_void,
        size_of::<*const HeapGraphEdge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_394e(
    __alloc: *mut allocator_const_Operator_ptr,
    __first: *mut *const Operator,
    __last: *mut *const Operator,
    __result: *mut *const Operator,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_Operator_ptr(__result) as *mut rt::c_void,
        __to_address_const_Operator_ptr(__first) as *const rt::c_void,
        size_of::<*const Operator>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4126(
    __alloc: *mut allocator_const_SubType_ptr,
    __first: *mut *const SubType,
    __last: *mut *const SubType,
    __result: *mut *const SubType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_SubType_ptr(__result) as *mut rt::c_void,
        __to_address_const_SubType_ptr(__first) as *const rt::c_void,
        size_of::<*const SubType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d0ab(
    __alloc: *mut allocator_const_void_ptr,
    __first: *mut *const rt::c_void,
    __last: *mut *const rt::c_void,
    __result: *mut *const rt::c_void,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_void_ptr_void_ptr_ptr_141_266e5(__result) as *mut rt::c_void,
        __Cr___to_address_const_void_ptr_void_ptr_ptr_141_266e5(__first) as *const rt::c_void,
        size_of::<*const rt::c_void>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Block_Block_ptr(
    __alloc: *mut allocator_Block,
    __first: *mut Block,
    __last: *mut Block,
    mut __result: *mut Block,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6b28);
        __make_exception_guard_731e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Block::construct_Block_Block_0(*__alloc, __to_address_Block(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6b28::__complete(&raw mut guard);
        __allocator_destroy_allocator_Block_a3e7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3411(
    __alloc: *mut allocator_Allocation,
    __first: *mut TestAllocationSampler_Allocation,
    __last: *mut TestAllocationSampler_Allocation,
    __result: *mut TestAllocationSampler_Allocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Allocation(__result) as *mut rt::c_void,
        __to_address_Allocation(__first) as *const rt::c_void,
        size_of::<TestAllocationSampler_Allocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e4a6(
    __alloc: *mut allocator_375c,
    __first: *mut BasicCrossThreadPersistent_GCed_69a7,
    __last: *mut BasicCrossThreadPersistent_GCed_69a7,
    mut __result: *mut BasicCrossThreadPersistent_GCed_69a7,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9b39);
        __make_exception_guard_44f9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7b51::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d598::construct_d289(*__alloc, __to_address_b720(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9b39::__complete(&raw mut guard);
        __allocator_destroy_d95d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_072f(
    __alloc: *mut allocator_3db1,
    __first: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __last: *mut BasicCrossThreadPersistent_GCed_e4e9,
    mut __result: *mut BasicCrossThreadPersistent_GCed_e4e9,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_bc31);
        __make_exception_guard_5130(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5f20::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_ec2e::construct_e732(*__alloc, __to_address_8bcf(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_bc31::__complete(&raw mut guard);
        __allocator_destroy_e7c2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fd6d(
    __alloc: *mut allocator_cf8a,
    __first: *mut BasicMember_GCed_50b4,
    __last: *mut BasicMember_GCed_50b4,
    mut __result: *mut BasicMember_GCed_50b4,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_cfef);
        __make_exception_guard_d340(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dbe7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_a6a0::construct_e523(*__alloc, __to_address_2495(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_cfef::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ba30(
    __alloc: *mut allocator_ce71,
    __first: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __last: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    mut __result: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0a6b);
        __make_exception_guard_9e6e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4cb2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_911e::construct_628d(*__alloc, __to_address_8f10(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0a6b::__complete(&raw mut guard);
        __allocator_destroy_0ee2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2057(
    __alloc: *mut allocator_75ea,
    __first: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __last: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    mut __result: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6d42);
        __make_exception_guard_c02b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1715::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_9ff2::construct_e9b2(*__alloc, __to_address_5dea(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6d42::__complete(&raw mut guard);
        __allocator_destroy_d32b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1759(
    __alloc: *mut allocator_8671,
    __first: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __last: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    mut __result: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ca45);
        __make_exception_guard_255b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ee22::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d8e0::construct_f9de(*__alloc, __to_address_8743(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ca45::__complete(&raw mut guard);
        __allocator_destroy_2a75(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6050(
    __alloc: *mut allocator_77ff,
    __first: *mut BasicPersistent_EphemeronKey_9f7d,
    __last: *mut BasicPersistent_EphemeronKey_9f7d,
    mut __result: *mut BasicPersistent_EphemeronKey_9f7d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2047);
        __make_exception_guard_958a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4f51::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d740::construct_c79f(*__alloc, __to_address_4859(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2047::__complete(&raw mut guard);
        __allocator_destroy_08f7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3da7(
    __alloc: *mut allocator_HeapObjectHeader_ptr,
    __first: *mut *mut HeapObjectHeader,
    __last: *mut *mut HeapObjectHeader,
    __result: *mut *mut HeapObjectHeader,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapObjectHeader_ptr(__result) as *mut rt::c_void,
        __to_address_HeapObjectHeader_ptr(__first) as *const rt::c_void,
        size_of::<*mut HeapObjectHeader>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2a24(
    __alloc: *mut allocator_CopyableAny,
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    mut __result: *mut CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ae02);
        __make_exception_guard_e337(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_812b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_CopyableAny::construct_CopyableAny_CopyableAny_0(
                *__alloc,
                __to_address_CopyableAny(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ae02::__complete(&raw mut guard);
        __allocator_destroy_2ae5(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d140(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
    mut __result: *mut DictionaryEntry_string,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3a3b);
        __make_exception_guard_d169(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DictionaryEntry_string::construct_f609(
                *__alloc,
                __to_address_DictionaryEntry_string(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3a3b::__complete(&raw mut guard);
        __allocator_destroy_402a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_be9d(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
    mut __result: *mut DictionaryEntry_vector_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4f26);
        __make_exception_guard_93f1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b6c8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_08d8::construct_9287(*__alloc, __to_address_DictionaryEntry_vector_i32(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4f26::__complete(&raw mut guard);
        __allocator_destroy_0fd2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5f7c(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
    mut __result: *mut DictionaryEntry_vector_u8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_93a5);
        __make_exception_guard_e744(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_3c3c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_a3f5::construct_bd93(*__alloc, __to_address_DictionaryEntry_vector_u8(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_93a5::__complete(&raw mut guard);
        __allocator_destroy_1e8f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a890(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
    mut __result: *mut DictionaryEntry_vector_u16,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2cc0);
        __make_exception_guard_1a9c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_22c7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f0ef::construct_2d7e(*__alloc, __to_address_DictionaryEntry_vector_u16(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2cc0::__complete(&raw mut guard);
        __allocator_destroy_e096(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_793f(
    __alloc: *mut allocator_ElementOfImplCorpusType,
    __first: *mut ElementOfImplCorpusType,
    __last: *mut ElementOfImplCorpusType,
    __result: *mut ElementOfImplCorpusType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ElementOfImplCorpusType(__result) as *mut rt::c_void,
        __to_address_ElementOfImplCorpusType(__first) as *const rt::c_void,
        size_of::<ElementOfImplCorpusType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cd25(
    __alloc: *mut allocator_FilePathAndData,
    __first: *mut FilePathAndData,
    __last: *mut FilePathAndData,
    mut __result: *mut FilePathAndData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a6a4);
        __make_exception_guard_1547(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_40e2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_FilePathAndData::construct_FilePathAndData_50db(
                *__alloc,
                __to_address_FilePathAndData(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a6a4::__complete(&raw mut guard);
        __allocator_destroy_826d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Input_Input_ptr(
    __alloc: *mut allocator_Input,
    __first: *mut FuzzTestFuzzerImpl_Input,
    __last: *mut FuzzTestFuzzerImpl_Input,
    mut __result: *mut FuzzTestFuzzerImpl_Input,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_64f9);
        __make_exception_guard_5da2(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Input::construct_Input_Input_0(*__alloc, __to_address_Input(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_64f9::__complete(&raw mut guard);
        __allocator_destroy_allocator_Input_6796(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Edge_Edge_ptr(
    __alloc: *mut allocator_Edge,
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Edge(__result) as *mut rt::c_void,
        __to_address_Edge(__first) as *const rt::c_void,
        size_of::<RegexpDFA_Edge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6843(
    __alloc: *mut allocator_StateTransition,
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    mut __result: *mut RegexpDFA_State_StateTransition,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f11e);
        __make_exception_guard_b9ac(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8258::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_StateTransition::construct_StateTransition_65ad(
                *__alloc,
                __to_address_StateTransition(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f11e::__complete(&raw mut guard);
        __allocator_destroy_f48b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_State_State_ptr(
    __alloc: *mut __Cr_allocator_State_8f3d0,
    __first: *mut RegexpDFA_State,
    __last: *mut RegexpDFA_State,
    mut __result: *mut RegexpDFA_State,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b7d2);
        __make_exception_guard_cb58(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_State_State_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_State::construct_State_State_0(*__alloc, __to_address_State(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b7d2::__complete(&raw mut guard);
        __allocator_destroy_allocator_State_0ee6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b726(
    __alloc: *mut allocator_ASTNode_ptr,
    __first: *mut *mut ASTNode,
    __last: *mut *mut ASTNode,
    __result: *mut *mut ASTNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ASTNode_ptr(__result) as *mut rt::c_void,
        __to_address_ASTNode_ptr(__first) as *const rt::c_void,
        size_of::<*mut ASTNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_ASTNode_ASTNode_ptr(
    __alloc: *mut allocator_ASTNode,
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    mut __result: *mut ASTNode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_370f);
        __make_exception_guard_1bb5(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ASTNode::construct_ASTNode_ASTNode_0(
                *__alloc,
                __to_address_ASTNode(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_370f::__complete(&raw mut guard);
        __allocator_destroy_4717(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_IRObject_IRObject_ptr(
    __alloc: *mut allocator_IRObject,
    __first: *mut IRObject,
    __last: *mut IRObject,
    mut __result: *mut IRObject,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f9c2);
        __make_exception_guard_1c3e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_IRObject::construct_IRObject_IRObject_0(
                *__alloc,
                __to_address_IRObject(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f9c2::__complete(&raw mut guard);
        __allocator_destroy_7b4e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Frame_Frame_ptr(
    __alloc: *mut allocator_Frame,
    __first: *mut Frame,
    __last: *mut Frame,
    mut __result: *mut Frame,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2b9c);
        __make_exception_guard_b3af(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Frame::construct_Frame_Frame_0(*__alloc, __to_address_Frame(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2b9c::__complete(&raw mut guard);
        __allocator_destroy_allocator_Frame_54a7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_afee(
    __alloc: *mut allocator_Prefilter_ptr,
    __first: *mut *mut Prefilter,
    __last: *mut *mut Prefilter,
    __result: *mut *mut Prefilter,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Prefilter_ptr(__result) as *mut rt::c_void,
        __to_address_Prefilter_ptr(__first) as *const rt::c_void,
        size_of::<*mut Prefilter>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator_Entry,
    __first: *mut PrefilterTree_Entry,
    __last: *mut PrefilterTree_Entry,
    mut __result: *mut PrefilterTree_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_5463);
        __make_exception_guard_d8db(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Entry::construct_Entry_Entry_0(
                *__alloc,
                __Cr___to_address_Entry_Entry_ptr_141_6be86(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_5463::__complete(&raw mut guard);
        __allocator_destroy_allocator_Entry_33f0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Inst_Inst_ptr(
    __alloc: *mut allocator_Inst,
    __first: *mut Prog_Inst,
    __last: *mut Prog_Inst,
    __result: *mut Prog_Inst,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Inst(__result) as *mut rt::c_void,
        __to_address_Inst(__first) as *const rt::c_void,
        size_of::<Prog_Inst>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_RE2_ptr_RE2_ptr_ptr(
    __alloc: *mut allocator_RE2_ptr,
    __first: *mut *mut RE2,
    __last: *mut *mut RE2,
    __result: *mut *mut RE2,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RE2_ptr(__result) as *mut rt::c_void,
        __to_address_RE2_ptr(__first) as *const rt::c_void,
        size_of::<*mut RE2>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_69d8(
    __alloc: *mut allocator_Regexp_ptr,
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __result: *mut *mut Regexp,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Regexp_ptr(__result) as *mut rt::c_void,
        __to_address_Regexp_ptr(__first) as *const rt::c_void,
        size_of::<*mut Regexp>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c798(
    __alloc: *mut allocator_RuneRange,
    __first: *mut RuneRange,
    __last: *mut RuneRange,
    __result: *mut RuneRange,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RuneRange(__result) as *mut rt::c_void,
        __to_address_RuneRange(__first) as *const rt::c_void,
        size_of::<RuneRange>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Splice_Splice_ptr(
    __alloc: *mut allocator_Splice,
    __first: *mut Splice,
    __last: *mut Splice,
    __result: *mut Splice,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Splice(__result) as *mut rt::c_void,
        __to_address_Splice(__first) as *const rt::c_void,
        size_of::<Splice>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_i16_i16_ptr(
    __alloc: *mut allocator_i16,
    __first: *mut i16,
    __last: *mut i16,
    __result: *mut i16,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_i16(__result) as *mut rt::c_void,
        __to_address_i16(__first) as *const rt::c_void,
        size_of::<i16>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2eb4(
    __alloc: *mut allocator_array_i32_4,
    __first: *mut array_i32_4,
    __last: *mut array_i32_4,
    __result: *mut array_i32_4,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_array_i32_4(__result) as *mut rt::c_void,
        __to_address_array_i32_4(__first) as *const rt::c_void,
        size_of::<array_i32_4>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_53b2(
    __alloc: *mut allocator_array_u8_16,
    __first: *mut array_u8_16,
    __last: *mut array_u8_16,
    __result: *mut array_u8_16,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_array_u8_16(__result) as *mut rt::c_void,
        __to_address_array_u8_16(__first) as *const rt::c_void,
        size_of::<array_u8_16>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ae26(
    __alloc: *mut allocator_list_CopyableAny,
    __first: *mut list_CopyableAny,
    __last: *mut list_CopyableAny,
    mut __result: *mut list_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9e48);
        __make_exception_guard_4664(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4c28::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_list_CopyableAny::construct_list_CopyableAny_d0b1(
                *__alloc,
                __to_address_list_CopyableAny(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9e48::__complete(&raw mut guard);
        __allocator_destroy_7f15(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dc7e(
    __alloc: *mut allocator_list_ElementOfImplCorpusType,
    __first: *mut list_ElementOfImplCorpusType,
    __last: *mut list_ElementOfImplCorpusType,
    mut __result: *mut list_ElementOfImplCorpusType,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_33b9);
        __make_exception_guard_57c6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_83f7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_ae3e::construct_f538(*__alloc, __to_address_list_ElementOfImplCorpusType(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_33b9::__complete(&raw mut guard);
        __allocator_destroy_756c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_list_i32_list_i32_ptr(
    __alloc: *mut allocator_list_i32,
    __first: *mut list_i32,
    __last: *mut list_i32,
    mut __result: *mut list_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9e78);
        __make_exception_guard_c4a8(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_list_i32::construct_list_i32_list_i32_0(
                *__alloc,
                __to_address_list_i32(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9e78::__complete(&raw mut guard);
        __allocator_destroy_de14(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2740(
    __alloc: *mut allocator_list_tuple_i8,
    __first: *mut list_tuple_i8,
    __last: *mut list_tuple_i8,
    mut __result: *mut list_tuple_i8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0b01);
        __make_exception_guard_0a78(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ae96::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_list_tuple_i8::construct_list_tuple_i8_list_tuple_i8_0(
                *__alloc,
                __to_address_list_tuple_i8(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0b01::__complete(&raw mut guard);
        __allocator_destroy_2c28(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a25b(
    __alloc: *mut allocator_5308,
    __first: *mut list_db77,
    __last: *mut list_db77,
    mut __result: *mut list_db77,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b929);
        __make_exception_guard_da1b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_719b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_03e2::construct_dda0(*__alloc, __to_address_f766(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b929::__complete(&raw mut guard);
        __allocator_destroy_4b9b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_05c6(
    __alloc: *mut allocator_8761,
    __first: *mut list_tuple_ElementOfImplCorpusType_u8,
    __last: *mut list_tuple_ElementOfImplCorpusType_u8,
    mut __result: *mut list_tuple_ElementOfImplCorpusType_u8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6c67);
        __make_exception_guard_50f7(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_57ae::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_8be0::construct_7226(*__alloc, __to_address_46df(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6c67::__complete(&raw mut guard);
        __allocator_destroy_162c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e208(
    __alloc: *mut allocator_1143,
    __first: *mut list_6dd3,
    __last: *mut list_6dd3,
    mut __result: *mut list_6dd3,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_84bd);
        __make_exception_guard_fbb4(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ab69::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f6d8::construct_9712(*__alloc, __to_address_b075(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_84bd::__complete(&raw mut guard);
        __allocator_destroy_6b44(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_85c4(
    __alloc: *mut allocator_list_tuple_string_CopyableAny,
    __first: *mut list_tuple_string_CopyableAny,
    __last: *mut list_tuple_string_CopyableAny,
    mut __result: *mut list_tuple_string_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_be10);
        __make_exception_guard_75eb(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b2e8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f3f2::construct_f772(*__alloc, __to_address_list_tuple_string_CopyableAny(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_be10::__complete(&raw mut guard);
        __allocator_destroy_d79f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4139(
    __alloc: *mut allocator_a590,
    __first: *mut list_ff33,
    __last: *mut list_ff33,
    mut __result: *mut list_ff33,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_13be);
        __make_exception_guard_c252(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8cfe::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_6c13::construct_a951(*__alloc, __to_address_1e71(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_13be::__complete(&raw mut guard);
        __allocator_destroy_9052(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_927f(
    __alloc: *mut allocator_cf61,
    __first: *mut list_98dd,
    __last: *mut list_98dd,
    mut __result: *mut list_98dd,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f21d);
        __make_exception_guard_2f26(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a6d2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_6738::construct_274f(*__alloc, __to_address_82d3(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f21d::__complete(&raw mut guard);
        __allocator_destroy_d584(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0d5b(
    __alloc: *mut allocator_8216,
    __first: *mut list_c7b7,
    __last: *mut list_c7b7,
    mut __result: *mut list_c7b7,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_72d3);
        __make_exception_guard_5c6c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0863::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d844::construct_89e1(*__alloc, __to_address_cc72(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_72d3::__complete(&raw mut guard);
        __allocator_destroy_b03f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d3a5(
    __alloc: *mut allocator_eac5,
    __first: *mut list_c801,
    __last: *mut list_c801,
    mut __result: *mut list_c801,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a5e5);
        __make_exception_guard_c227(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b661::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_010a::construct_7be4(*__alloc, __to_address_1841(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a5e5::__complete(&raw mut guard);
        __allocator_destroy_c0c8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a807(
    __alloc: *mut allocator_b34d,
    __first: *mut list_tuple_u8_ElementOfImplCorpusType,
    __last: *mut list_tuple_u8_ElementOfImplCorpusType,
    mut __result: *mut list_tuple_u8_ElementOfImplCorpusType,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0113);
        __make_exception_guard_cdb1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_eb5d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_093e::construct_4c23(*__alloc, __to_address_8c6b(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0113::__complete(&raw mut guard);
        __allocator_destroy_339e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c27c(
    __alloc: *mut allocator_d288,
    __first: *mut list_24c3,
    __last: *mut list_24c3,
    mut __result: *mut list_24c3,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_34f5);
        __make_exception_guard_84ef(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bc38::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_7a50::construct_2a61(*__alloc, __to_address_da29(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_34f5::__complete(&raw mut guard);
        __allocator_destroy_ed87(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f5ad(
    __alloc: *mut allocator_map_i32_i32,
    __first: *mut map_i32_i32,
    __last: *mut map_i32_i32,
    mut __result: *mut map_i32_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ea48);
        __make_exception_guard_2b35(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b95e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_map_i32_i32::construct_map_i32_i32_map_i32_i32_0(
                *__alloc,
                __to_address_map_i32_i32(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ea48::__complete(&raw mut guard);
        __allocator_destroy_6cbb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_82c8(
    __alloc: *mut allocator_optional_ASTNode,
    __first: *mut optional_ASTNode,
    __last: *mut optional_ASTNode,
    mut __result: *mut optional_ASTNode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7006);
        __make_exception_guard_3df6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a8a8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_optional_ASTNode::construct_optional_ASTNode_148b(
                *__alloc,
                __to_address_optional_ASTNode(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7006::__complete(&raw mut guard);
        __allocator_destroy_331a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_34f5(
    __alloc: *mut allocator_pair_HeapObjectHeader_ptr_bool,
    __first: *mut pair_HeapObjectHeader_ptr_bool,
    __last: *mut pair_HeapObjectHeader_ptr_bool,
    __result: *mut pair_HeapObjectHeader_ptr_bool,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_HeapObjectHeader_ptr_bool(__result) as *mut rt::c_void,
        __to_address_pair_HeapObjectHeader_ptr_bool(__first) as *const rt::c_void,
        size_of::<pair_HeapObjectHeader_ptr_bool>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9c56(
    __alloc: *mut allocator_pair_f64_usize,
    __first: *mut pair_f64_usize,
    __last: *mut pair_f64_usize,
    __result: *mut pair_f64_usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_f64_usize(__result) as *mut rt::c_void,
        __to_address_pair_f64_usize(__first) as *const rt::c_void,
        size_of::<pair_f64_usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d0d6(
    __alloc: *mut allocator_8197,
    __first: *mut pair_span_const_u8_9d38,
    __last: *mut pair_span_const_u8_9d38,
    __result: *mut pair_span_const_u8_9d38,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_c1ad(__result) as *mut rt::c_void,
        __to_address_c1ad(__first) as *const rt::c_void,
        size_of::<pair_span_const_u8_9d38>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_11a8(
    __alloc: *mut allocator_pair_string_Regexp_ptr,
    __first: *mut pair_string_Regexp_ptr,
    __last: *mut pair_string_Regexp_ptr,
    __result: *mut pair_string_Regexp_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_Regexp_ptr(__result) as *mut rt::c_void,
        __to_address_pair_string_Regexp_ptr(__first) as *const rt::c_void,
        size_of::<pair_string_Regexp_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_25aa(
    __alloc: *mut allocator_pair_u32_string,
    __first: *mut pair_u32_string,
    __last: *mut pair_u32_string,
    __result: *mut pair_u32_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_u32_string(__result) as *mut rt::c_void,
        __to_address_pair_u32_string(__first) as *const rt::c_void,
        size_of::<pair_u32_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_341e(
    __alloc: *mut allocator_pair_usize_i32,
    __first: *mut pair_usize_i32,
    __last: *mut pair_usize_i32,
    __result: *mut pair_usize_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_usize_i32(__result) as *mut rt::c_void,
        __to_address_pair_usize_i32(__first) as *const rt::c_void,
        size_of::<pair_usize_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_10f3(
    __alloc: *mut allocator_0420,
    __first: *mut pair_LocationOperand_LocationOperand,
    __last: *mut pair_LocationOperand_LocationOperand,
    __result: *mut pair_LocationOperand_LocationOperand,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_50bc(__result) as *mut rt::c_void,
        __to_address_50bc(__first) as *const rt::c_void,
        size_of::<pair_LocationOperand_LocationOperand>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_199c(
    __alloc: *mut allocator_pair_fn_const_void_ptr,
    __first: *mut pair_fn_const_void_ptr,
    __last: *mut pair_fn_const_void_ptr,
    __result: *mut pair_fn_const_void_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_fn_const_void_ptr(__result) as *mut rt::c_void,
        __to_address_pair_fn_const_void_ptr(__first) as *const rt::c_void,
        size_of::<pair_fn_const_void_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_afbe(
    __alloc: *mut allocator_shared_ptr_ExpectationBase,
    __first: *mut shared_ptr_ExpectationBase,
    __last: *mut shared_ptr_ExpectationBase,
    __result: *mut shared_ptr_ExpectationBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_shared_ptr_ExpectationBase(__result) as *mut rt::c_void,
        __to_address_shared_ptr_ExpectationBase(__first) as *const rt::c_void,
        size_of::<shared_ptr_ExpectationBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d57e(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_8ccd6,
    __first: *mut __Cr_shared_ptr_TestInfo_32115,
    __last: *mut __Cr_shared_ptr_TestInfo_32115,
    __result: *mut __Cr_shared_ptr_TestInfo_32115,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_dcb7d(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_dcb7d(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_32115>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2aa4(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_e90b8,
    __first: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __last: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __result: *mut __Cr_shared_ptr_TestInfo_48e9b,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95748(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95748(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_48e9b>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2d88(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_3478e,
    __first: *mut __Cr_shared_ptr_TestInfo_a4087,
    __last: *mut __Cr_shared_ptr_TestInfo_a4087,
    __result: *mut __Cr_shared_ptr_TestInfo_a4087,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4b4e5(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4b4e5(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_a4087>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0db6(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_4d600,
    __first: *mut __Cr_shared_ptr_TestInfo_ace03,
    __last: *mut __Cr_shared_ptr_TestInfo_ace03,
    __result: *mut __Cr_shared_ptr_TestInfo_ace03,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_143c4(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_143c4(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_ace03>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0811(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1705b,
    __first: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __last: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __result: *mut __Cr_shared_ptr_TestInfo_e1c50,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4d962(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4d962(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_e1c50>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_60bc(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1f10d,
    __first: *mut __Cr_shared_ptr_TestInfo_e090a,
    __last: *mut __Cr_shared_ptr_TestInfo_e090a,
    __result: *mut __Cr_shared_ptr_TestInfo_e090a,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3d480(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3d480(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_e090a>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d01d(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_41b81,
    __first: *mut __Cr_shared_ptr_TestInfo_70141,
    __last: *mut __Cr_shared_ptr_TestInfo_70141,
    __result: *mut __Cr_shared_ptr_TestInfo_70141,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95b9b(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_95b9b(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_70141>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_169a(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_a593d,
    __first: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __last: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __result: *mut __Cr_shared_ptr_TestInfo_d1edd,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9106f(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9106f(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_d1edd>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bb67(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_584f1,
    __first: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __last: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __result: *mut __Cr_shared_ptr_TestInfo_dd7a5,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_79371(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_79371(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_dd7a5>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b62b(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_6a51f,
    __first: *mut __Cr_shared_ptr_TestInfo_292c7,
    __last: *mut __Cr_shared_ptr_TestInfo_292c7,
    __result: *mut __Cr_shared_ptr_TestInfo_292c7,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_67bf3(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_67bf3(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_292c7>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_358e(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_cb8e5,
    __first: *mut __Cr_shared_ptr_TestInfo_b1149,
    __last: *mut __Cr_shared_ptr_TestInfo_b1149,
    __result: *mut __Cr_shared_ptr_TestInfo_b1149,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ebd21(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ebd21(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_b1149>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a7b5(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_57e34,
    __first: *mut __Cr_shared_ptr_TestInfo_58c94,
    __last: *mut __Cr_shared_ptr_TestInfo_58c94,
    __result: *mut __Cr_shared_ptr_TestInfo_58c94,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_bc7f6(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_bc7f6(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_58c94>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b61d(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_2511b,
    __first: *mut __Cr_shared_ptr_TestInfo_47978,
    __last: *mut __Cr_shared_ptr_TestInfo_47978,
    __result: *mut __Cr_shared_ptr_TestInfo_47978,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1d68b(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1d68b(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_47978>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2dea(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_9aaa4,
    __first: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __last: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __result: *mut __Cr_shared_ptr_TestInfo_a4fb9,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3c706(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_3c706(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_a4fb9>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7d50(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_094b5,
    __first: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __last: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __result: *mut __Cr_shared_ptr_TestInfo_8fbc1,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_671d1(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_671d1(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_8fbc1>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_103c(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_6ce2e,
    __first: *mut __Cr_shared_ptr_TestInfo_acf37,
    __last: *mut __Cr_shared_ptr_TestInfo_acf37,
    __result: *mut __Cr_shared_ptr_TestInfo_acf37,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_aea81(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_aea81(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_acf37>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4859(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_14141,
    __first: *mut __Cr_shared_ptr_TestInfo_e733f,
    __last: *mut __Cr_shared_ptr_TestInfo_e733f,
    __result: *mut __Cr_shared_ptr_TestInfo_e733f,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ea2c2(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ea2c2(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_e733f>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_595d(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_1d3bc,
    __first: *mut __Cr_shared_ptr_TestInfo_906d9,
    __last: *mut __Cr_shared_ptr_TestInfo_906d9,
    __result: *mut __Cr_shared_ptr_TestInfo_906d9,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1cc16(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1cc16(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_906d9>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e842(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_69515,
    __first: *mut __Cr_shared_ptr_TestInfo_36875,
    __last: *mut __Cr_shared_ptr_TestInfo_36875,
    __result: *mut __Cr_shared_ptr_TestInfo_36875,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a1af3(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a1af3(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_36875>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8691(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_77cfb,
    __first: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __last: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __result: *mut __Cr_shared_ptr_TestInfo_ac99e,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adf5b(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adf5b(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_ac99e>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_06db(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_ded6c,
    __first: *mut __Cr_shared_ptr_TestInfo_d00de,
    __last: *mut __Cr_shared_ptr_TestInfo_d00de,
    __result: *mut __Cr_shared_ptr_TestInfo_d00de,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_47e55(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_47e55(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_d00de>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7d3f(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_f08de,
    __first: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __last: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __result: *mut __Cr_shared_ptr_TestInfo_03b8b,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4bbed(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_4bbed(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_03b8b>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_81e5(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_03c28,
    __first: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __last: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __result: *mut __Cr_shared_ptr_TestInfo_f29e3,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9b9fc(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_9b9fc(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_f29e3>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_44d7(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_626b4,
    __first: *mut __Cr_shared_ptr_TestInfo_01db1,
    __last: *mut __Cr_shared_ptr_TestInfo_01db1,
    __result: *mut __Cr_shared_ptr_TestInfo_01db1,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_70b42(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_70b42(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_01db1>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d5a6(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_dd6b8,
    __first: *mut __Cr_shared_ptr_TestInfo_26190,
    __last: *mut __Cr_shared_ptr_TestInfo_26190,
    __result: *mut __Cr_shared_ptr_TestInfo_26190,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1116a(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_1116a(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_26190>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c9b2(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_c9bd9,
    __first: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __last: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __result: *mut __Cr_shared_ptr_TestInfo_99cfa,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_30e39(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_30e39(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_99cfa>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_35a7(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_01699,
    __first: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __last: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __result: *mut __Cr_shared_ptr_TestInfo_9a36f,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a6bdc(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_a6bdc(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_9a36f>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9f88(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_d9503,
    __first: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __last: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __result: *mut __Cr_shared_ptr_TestInfo_89a4d,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ccec4(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_ccec4(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_89a4d>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b1c(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_e0e62,
    __first: *mut __Cr_shared_ptr_TestInfo_22a01,
    __last: *mut __Cr_shared_ptr_TestInfo_22a01,
    __result: *mut __Cr_shared_ptr_TestInfo_22a01,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_160a2(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_160a2(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_22a01>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b402(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_fb6b8,
    __first: *mut __Cr_shared_ptr_TestInfo_b693c,
    __last: *mut __Cr_shared_ptr_TestInfo_b693c,
    __result: *mut __Cr_shared_ptr_TestInfo_b693c,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adb1a(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_adb1a(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_b693c>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_308a(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_5f218,
    __first: *mut __Cr_shared_ptr_TestInfo_42626,
    __last: *mut __Cr_shared_ptr_TestInfo_42626,
    __result: *mut __Cr_shared_ptr_TestInfo_42626,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_afcf9(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_afcf9(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_42626>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b284(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_0f17a,
    __first: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __last: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __result: *mut __Cr_shared_ptr_TestInfo_4a05c,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_10185(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_10185(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_4a05c>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_59ef(
    __alloc: *mut __Cr_allocator_shared_ptr_TestInfo_37044,
    __first: *mut __Cr_shared_ptr_TestInfo_012c5,
    __last: *mut __Cr_shared_ptr_TestInfo_012c5,
    __result: *mut __Cr_shared_ptr_TestInfo_012c5,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_41313(__result) as *mut rt::c_void,
        __Cr___to_address_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_141_41313(__first) as *const rt::c_void,
        size_of::<__Cr_shared_ptr_TestInfo_012c5>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c81a(
    __alloc: *mut allocator_tuple_bool,
    __first: *mut tuple_bool,
    __last: *mut tuple_bool,
    __result: *mut tuple_bool,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_bool(__result) as *mut rt::c_void,
        __to_address_tuple_bool(__first) as *const rt::c_void,
        size_of::<tuple_bool>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_tuple_i8_tuple_i8_ptr(
    __alloc: *mut allocator_tuple_i8,
    __first: *mut tuple_i8,
    __last: *mut tuple_i8,
    __result: *mut tuple_i8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_i8(__result) as *mut rt::c_void,
        __to_address_tuple_i8(__first) as *const rt::c_void,
        size_of::<tuple_i8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8841(
    __alloc: *mut allocator_tuple_f64,
    __first: *mut tuple_f64,
    __last: *mut tuple_f64,
    __result: *mut tuple_f64,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_f64(__result) as *mut rt::c_void,
        __to_address_tuple_f64(__first) as *const rt::c_void,
        size_of::<tuple_f64>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_add2(
    __alloc: *mut allocator_df65,
    __first: *mut tuple_CopyableAny_7dda,
    __last: *mut tuple_CopyableAny_7dda,
    mut __result: *mut tuple_CopyableAny_7dda,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e884);
        __make_exception_guard_5447(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_89c1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f9ec::construct_6e28(*__alloc, __to_address_4b13(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e884::__complete(&raw mut guard);
        __allocator_destroy_b602(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_22b7(
    __alloc: *mut allocator_0c54,
    __first: *mut tuple_CopyableAny_aefe,
    __last: *mut tuple_CopyableAny_aefe,
    mut __result: *mut tuple_CopyableAny_aefe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0ecb);
        __make_exception_guard_0d17(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f755::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_c6ee::construct_7fc9(*__alloc, __to_address_87f1(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0ecb::__complete(&raw mut guard);
        __allocator_destroy_c6fb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_91fc(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    __first: *mut tuple_CopyableAny_CopyableAny,
    __last: *mut tuple_CopyableAny_CopyableAny,
    mut __result: *mut tuple_CopyableAny_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_27e3);
        __make_exception_guard_8798(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_620e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_c2ef::construct_584c(*__alloc, __to_address_tuple_CopyableAny_CopyableAny(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_27e3::__complete(&raw mut guard);
        __allocator_destroy_8423(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3374(
    __alloc: *mut allocator_tuple_CopyableAny,
    __first: *mut tuple_CopyableAny,
    __last: *mut tuple_CopyableAny,
    mut __result: *mut tuple_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1be5);
        __make_exception_guard_3301(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c61f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_tuple_CopyableAny::construct_7c63(
                *__alloc,
                __to_address_tuple_CopyableAny(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1be5::__complete(&raw mut guard);
        __allocator_destroy_a406(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc2c(
    __alloc: *mut allocator_a6e7,
    __first: *mut tuple_b38f,
    __last: *mut tuple_b38f,
    mut __result: *mut tuple_b38f,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4219);
        __make_exception_guard_47c0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ce5a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_7765::construct_5d11(*__alloc, __to_address_928f(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4219::__complete(&raw mut guard);
        __allocator_destroy_e2c1(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0c79(
    __alloc: *mut allocator_cd9a,
    __first: *mut tuple_1705,
    __last: *mut tuple_1705,
    mut __result: *mut tuple_1705,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3b70);
        __make_exception_guard_94be(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7eda::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_a6b7::construct_ad11(*__alloc, __to_address_3b1b(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3b70::__complete(&raw mut guard);
        __allocator_destroy_6746(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_40e9(
    __alloc: *mut allocator_d5ef,
    __first: *mut tuple_c20e,
    __last: *mut tuple_c20e,
    mut __result: *mut tuple_c20e,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_44ea);
        __make_exception_guard_cc6c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8b8b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_802f::construct_b9fd(*__alloc, __to_address_4a46(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_44ea::__complete(&raw mut guard);
        __allocator_destroy_4c3a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dfaa(
    __alloc: *mut allocator_b739,
    __first: *mut tuple_5abf,
    __last: *mut tuple_5abf,
    mut __result: *mut tuple_5abf,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ac9a);
        __make_exception_guard_cc61(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_51b3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_4b9e::construct_d008(*__alloc, __to_address_d7e9(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ac9a::__complete(&raw mut guard);
        __allocator_destroy_a0b9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3a08(
    __alloc: *mut allocator_7c77,
    __first: *mut tuple_8723,
    __last: *mut tuple_8723,
    mut __result: *mut tuple_8723,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_190e);
        __make_exception_guard_ad66(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5553::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_c2b1::construct_02db(*__alloc, __to_address_a1f4(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_190e::__complete(&raw mut guard);
        __allocator_destroy_7d10(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e51a(
    __alloc: *mut allocator_2225,
    __first: *mut tuple_59c5,
    __last: *mut tuple_59c5,
    __result: *mut tuple_59c5,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7c26(__result) as *mut rt::c_void,
        __to_address_7c26(__first) as *const rt::c_void,
        size_of::<tuple_59c5>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a222(
    __alloc: *mut allocator_2503,
    __first: *mut tuple_cefd,
    __last: *mut tuple_cefd,
    __result: *mut tuple_cefd,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_df81(__result) as *mut rt::c_void,
        __to_address_df81(__first) as *const rt::c_void,
        size_of::<tuple_cefd>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c7f(
    __alloc: *mut allocator_36b4,
    __first: *mut tuple_225c,
    __last: *mut tuple_225c,
    __result: *mut tuple_225c,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f38d(__result) as *mut rt::c_void,
        __to_address_f38d(__first) as *const rt::c_void,
        size_of::<tuple_225c>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_273f(
    __alloc: *mut allocator_7137,
    __first: *mut tuple_292b,
    __last: *mut tuple_292b,
    mut __result: *mut tuple_292b,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1739);
        __make_exception_guard_fdcc(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dc4d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_356e::construct_9777(*__alloc, __to_address_b568(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1739::__complete(&raw mut guard);
        __allocator_destroy_9197(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9ec0(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType_u8,
    __first: *mut tuple_ElementOfImplCorpusType_u8,
    __last: *mut tuple_ElementOfImplCorpusType_u8,
    __result: *mut tuple_ElementOfImplCorpusType_u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_ElementOfImplCorpusType_u8(__result) as *mut rt::c_void,
        __to_address_tuple_ElementOfImplCorpusType_u8(__first) as *const rt::c_void,
        size_of::<tuple_ElementOfImplCorpusType_u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2095(
    __alloc: *mut allocator_tuple_ElementOfImplCorpusType,
    __first: *mut tuple_ElementOfImplCorpusType,
    __last: *mut tuple_ElementOfImplCorpusType,
    __result: *mut tuple_ElementOfImplCorpusType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_ElementOfImplCorpusType(__result) as *mut rt::c_void,
        __to_address_tuple_ElementOfImplCorpusType(__first) as *const rt::c_void,
        size_of::<tuple_ElementOfImplCorpusType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e529(
    __alloc: *mut allocator_dc00,
    __first: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    mut __result: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7563);
        __make_exception_guard_2d57(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9776::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_1aef::construct_ddfa(*__alloc, __to_address_1d37(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7563::__complete(&raw mut guard);
        __allocator_destroy_4752(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1abd(
    __alloc: *mut allocator_tuple_i32_i32_tuple_i32,
    __first: *mut tuple_i32_i32_tuple_i32,
    __last: *mut tuple_i32_i32_tuple_i32,
    __result: *mut tuple_i32_i32_tuple_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_i32_i32_tuple_i32(__result) as *mut rt::c_void,
        __to_address_tuple_i32_i32_tuple_i32(__first) as *const rt::c_void,
        size_of::<tuple_i32_i32_tuple_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4ebe(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8_bool,
    __first: *mut tuple_i32_i32_vector_u8_bool,
    __last: *mut tuple_i32_i32_vector_u8_bool,
    __result: *mut tuple_i32_i32_vector_u8_bool,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_i32_i32_vector_u8_bool(__result) as *mut rt::c_void,
        __to_address_tuple_i32_i32_vector_u8_bool(__first) as *const rt::c_void,
        size_of::<tuple_i32_i32_vector_u8_bool>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_318d(
    __alloc: *mut allocator_tuple_i32_i32_vector_u8,
    __first: *mut tuple_i32_i32_vector_u8,
    __last: *mut tuple_i32_i32_vector_u8,
    __result: *mut tuple_i32_i32_vector_u8,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_i32_i32_vector_u8(__result) as *mut rt::c_void,
        __to_address_tuple_i32_i32_vector_u8(__first) as *const rt::c_void,
        size_of::<tuple_i32_i32_vector_u8>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4d48(
    __alloc: *mut allocator_tuple_i32,
    __first: *mut tuple_i32,
    __last: *mut tuple_i32,
    __result: *mut tuple_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_i32(__result) as *mut rt::c_void,
        __to_address_tuple_i32(__first) as *const rt::c_void,
        size_of::<tuple_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d494(
    __alloc: *mut allocator_tuple_array_i32_4,
    __first: *mut tuple_array_i32_4,
    __last: *mut tuple_array_i32_4,
    __result: *mut tuple_array_i32_4,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_array_i32_4(__result) as *mut rt::c_void,
        __to_address_tuple_array_i32_4(__first) as *const rt::c_void,
        size_of::<tuple_array_i32_4>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ac21(
    __alloc: *mut allocator_tuple_list_CopyableAny,
    __first: *mut tuple_list_CopyableAny,
    __last: *mut tuple_list_CopyableAny,
    mut __result: *mut tuple_list_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b3c6);
        __make_exception_guard_1687(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7c13::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_tuple_list_CopyableAny::construct_b520(
                *__alloc,
                __to_address_tuple_list_CopyableAny(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b3c6::__complete(&raw mut guard);
        __allocator_destroy_fe3c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_89ee(
    __alloc: *mut allocator_tuple_list_i32_list_i32,
    __first: *mut tuple_list_i32_list_i32,
    __last: *mut tuple_list_i32_list_i32,
    mut __result: *mut tuple_list_i32_list_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2756);
        __make_exception_guard_98fd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2f12::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_2800::construct_9d9e(*__alloc, __to_address_tuple_list_i32_list_i32(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2756::__complete(&raw mut guard);
        __allocator_destroy_34ea(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3d6b(
    __alloc: *mut allocator_d7fb,
    __first: *mut tuple_fff1,
    __last: *mut tuple_fff1,
    mut __result: *mut tuple_fff1,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_8e91);
        __make_exception_guard_d24a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8081::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_453f::construct_7269(*__alloc, __to_address_73c7(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_8e91::__complete(&raw mut guard);
        __allocator_destroy_c5da(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7cf5(
    __alloc: *mut allocator_24fb,
    __first: *mut tuple_list_tuple_string_CopyableAny,
    __last: *mut tuple_list_tuple_string_CopyableAny,
    mut __result: *mut tuple_list_tuple_string_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_90d6);
        __make_exception_guard_3f9d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_13d7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_00ca::construct_96aa(*__alloc, __to_address_1d9b(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_90d6::__complete(&raw mut guard);
        __allocator_destroy_705c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c3d5(
    __alloc: *mut allocator_dde4,
    __first: *mut tuple_4b37,
    __last: *mut tuple_4b37,
    mut __result: *mut tuple_4b37,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fae8);
        __make_exception_guard_8c91(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b003::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_a4e9::construct_3a1b(*__alloc, __to_address_f526(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fae8::__complete(&raw mut guard);
        __allocator_destroy_0621(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_60ff(
    __alloc: *mut allocator_07af,
    __first: *mut tuple_7018,
    __last: *mut tuple_7018,
    mut __result: *mut tuple_7018,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_301c);
        __make_exception_guard_96bd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9335::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_7e6f::construct_2385(*__alloc, __to_address_9387(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_301c::__complete(&raw mut guard);
        __allocator_destroy_d11d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_02b9(
    __alloc: *mut allocator_1f0c,
    __first: *mut tuple_a178,
    __last: *mut tuple_a178,
    mut __result: *mut tuple_a178,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_c7cb);
        __make_exception_guard_b82d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2d4f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_b670::construct_8106(*__alloc, __to_address_dbbd(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_c7cb::__complete(&raw mut guard);
        __allocator_destroy_b563(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4245(
    __alloc: *mut allocator_4b70,
    __first: *mut tuple_5bd2,
    __last: *mut tuple_5bd2,
    mut __result: *mut tuple_5bd2,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9b6b);
        __make_exception_guard_686d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_beaa::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_058e::construct_0268(*__alloc, __to_address_50c8(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9b6b::__complete(&raw mut guard);
        __allocator_destroy_99fb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_32c2(
    __alloc: *mut allocator_63d3,
    __first: *mut tuple_44cc,
    __last: *mut tuple_44cc,
    mut __result: *mut tuple_44cc,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_89ac);
        __make_exception_guard_e36c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e8bc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_ff4b::construct_70b4(*__alloc, __to_address_de57(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_89ac::__complete(&raw mut guard);
        __allocator_destroy_afe2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e27d(
    __alloc: *mut allocator_tuple_string_CopyableAny,
    __first: *mut tuple_string_CopyableAny,
    __last: *mut tuple_string_CopyableAny,
    mut __result: *mut tuple_string_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_56f3);
        __make_exception_guard_52cc(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4c2f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_8f5b::construct_0b65(*__alloc, __to_address_tuple_string_CopyableAny(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_56f3::__complete(&raw mut guard);
        __allocator_destroy_56bc(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f8cc(
    __alloc: *mut allocator_tuple_string_string,
    __first: *mut tuple_string_string,
    __last: *mut tuple_string_string,
    __result: *mut tuple_string_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_string_string(__result) as *mut rt::c_void,
        __to_address_tuple_string_string(__first) as *const rt::c_void,
        size_of::<tuple_string_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_19a7(
    __alloc: *mut allocator_tuple_string,
    __first: *mut tuple_string,
    __last: *mut tuple_string,
    __result: *mut tuple_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_string(__result) as *mut rt::c_void,
        __to_address_tuple_string(__first) as *const rt::c_void,
        size_of::<tuple_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6d65(
    __alloc: *mut allocator_2c53,
    __first: *mut tuple_8356,
    __last: *mut tuple_8356,
    mut __result: *mut tuple_8356,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1873);
        __make_exception_guard_00ad(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1cd5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d037::construct_2bb8(*__alloc, __to_address_15ea(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1873::__complete(&raw mut guard);
        __allocator_destroy_ab88(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_15ad(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    __first: *mut tuple_tuple_CopyableAny,
    __last: *mut tuple_tuple_CopyableAny,
    mut __result: *mut tuple_tuple_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f5df);
        __make_exception_guard_2728(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1794::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f319::construct_717e(*__alloc, __to_address_tuple_tuple_CopyableAny(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f5df::__complete(&raw mut guard);
        __allocator_destroy_218d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ade3(
    __alloc: *mut allocator_419f,
    __first: *mut tuple_tuple_ElementOfImplCorpusType,
    __last: *mut tuple_tuple_ElementOfImplCorpusType,
    __result: *mut tuple_tuple_ElementOfImplCorpusType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_a88f(__result) as *mut rt::c_void,
        __to_address_a88f(__first) as *const rt::c_void,
        size_of::<tuple_tuple_ElementOfImplCorpusType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f4ed(
    __alloc: *mut allocator_2ed2,
    __first: *mut tuple_59d1,
    __last: *mut tuple_59d1,
    mut __result: *mut tuple_59d1,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e5c2);
        __make_exception_guard_9a0b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8c1b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_f702_ff702::construct_d6af(*__alloc, __to_address_25e9(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e5c2::__complete(&raw mut guard);
        __allocator_destroy_da52(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_228a(
    __alloc: *mut allocator_2980,
    __first: *mut tuple_07ea,
    __last: *mut tuple_07ea,
    __result: *mut tuple_07ea,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_9c7b(__result) as *mut rt::c_void,
        __to_address_9c7b(__first) as *const rt::c_void,
        size_of::<tuple_07ea>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_41be(
    __alloc: *mut allocator_356a,
    __first: *mut tuple_e895,
    __last: *mut tuple_e895,
    __result: *mut tuple_e895,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_45ff(__result) as *mut rt::c_void,
        __to_address_45ff(__first) as *const rt::c_void,
        size_of::<tuple_e895>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a0b1(
    __alloc: *mut allocator_72b9,
    __first: *mut tuple_7caf,
    __last: *mut tuple_7caf,
    __result: *mut tuple_7caf,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7adf(__result) as *mut rt::c_void,
        __to_address_7adf(__first) as *const rt::c_void,
        size_of::<tuple_7caf>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7ff9(
    __alloc: *mut allocator_11ad,
    __first: *mut tuple_8365,
    __last: *mut tuple_8365,
    __result: *mut tuple_8365,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_1c4f(__result) as *mut rt::c_void,
        __to_address_1c4f(__first) as *const rt::c_void,
        size_of::<tuple_8365>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ad02(
    __alloc: *mut allocator_cdb2,
    __first: *mut tuple_d73d,
    __last: *mut tuple_d73d,
    mut __result: *mut tuple_d73d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f950);
        __make_exception_guard_02ef(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_00c8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_3276::construct_fafb(*__alloc, __to_address_96c8(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f950::__complete(&raw mut guard);
        __allocator_destroy_c459(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5a79(
    __alloc: *mut allocator_d625,
    __first: *mut tuple_f893,
    __last: *mut tuple_f893,
    __result: *mut tuple_f893,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ec60(__result) as *mut rt::c_void,
        __to_address_ec60(__first) as *const rt::c_void,
        size_of::<tuple_f893>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6c18(
    __alloc: *mut allocator_tuple_variant_Flag_Flag,
    __first: *mut tuple_variant_Flag_Flag,
    __last: *mut tuple_variant_Flag_Flag,
    __result: *mut tuple_variant_Flag_Flag,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_variant_Flag_Flag(__result) as *mut rt::c_void,
        __to_address_tuple_variant_Flag_Flag(__first) as *const rt::c_void,
        size_of::<tuple_variant_Flag_Flag>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1806(
    __alloc: *mut allocator_tuple_vector_i32_i32,
    __first: *mut tuple_vector_i32_i32,
    __last: *mut tuple_vector_i32_i32,
    __result: *mut tuple_vector_i32_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_vector_i32_i32(__result) as *mut rt::c_void,
        __to_address_tuple_vector_i32_i32(__first) as *const rt::c_void,
        size_of::<tuple_vector_i32_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bf33(
    __alloc: *mut allocator_tuple_u8_ElementOfImplCorpusType,
    __first: *mut tuple_u8_ElementOfImplCorpusType,
    __last: *mut tuple_u8_ElementOfImplCorpusType,
    __result: *mut tuple_u8_ElementOfImplCorpusType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_u8_ElementOfImplCorpusType(__result) as *mut rt::c_void,
        __to_address_tuple_u8_ElementOfImplCorpusType(__first) as *const rt::c_void,
        size_of::<tuple_u8_ElementOfImplCorpusType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a64b(
    __alloc: *mut allocator_tuple_u32,
    __first: *mut tuple_u32,
    __last: *mut tuple_u32,
    __result: *mut tuple_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_tuple_u32(__result) as *mut rt::c_void,
        __to_address_tuple_u32(__first) as *const rt::c_void,
        size_of::<tuple_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bf9c(
    __alloc: *mut allocator_unique_ptr_CustomSpaceBase,
    __first: *mut unique_ptr_CustomSpaceBase,
    __last: *mut unique_ptr_CustomSpaceBase,
    __result: *mut unique_ptr_CustomSpaceBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CustomSpaceBase(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CustomSpaceBase(__first) as *const rt::c_void,
        size_of::<unique_ptr_CustomSpaceBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e6ef(
    __alloc: *mut allocator_unique_ptr_u8_array,
    __first: *mut unique_ptr_u8_array,
    __last: *mut unique_ptr_u8_array,
    __result: *mut unique_ptr_u8_array,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_u8_array(__result) as *mut rt::c_void,
        __to_address_unique_ptr_u8_array(__first) as *const rt::c_void,
        size_of::<unique_ptr_u8_array>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5b04(
    __alloc: *mut allocator_unique_ptr_u32,
    __first: *mut unique_ptr_u32,
    __last: *mut unique_ptr_u32,
    __result: *mut unique_ptr_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_u32(__result) as *mut rt::c_void,
        __to_address_unique_ptr_u32(__first) as *const rt::c_void,
        size_of::<unique_ptr_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1a80(
    __alloc: *mut allocator_unique_ptr_DeserializeThread,
    __first: *mut unique_ptr_DeserializeThread,
    __last: *mut unique_ptr_DeserializeThread,
    __result: *mut unique_ptr_DeserializeThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_DeserializeThread(__result) as *mut rt::c_void,
        __to_address_unique_ptr_DeserializeThread(__first) as *const rt::c_void,
        size_of::<unique_ptr_DeserializeThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_82e2(
    __alloc: *mut allocator_unique_ptr_MergeThread,
    __first: *mut unique_ptr_MergeThread,
    __last: *mut unique_ptr_MergeThread,
    __result: *mut unique_ptr_MergeThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_MergeThread(__result) as *mut rt::c_void,
        __to_address_unique_ptr_MergeThread(__first) as *const rt::c_void,
        size_of::<unique_ptr_MergeThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d2b8(
    __alloc: *mut allocator_unique_ptr_CachedData,
    __first: *mut unique_ptr_CachedData,
    __last: *mut unique_ptr_CachedData,
    __result: *mut unique_ptr_CachedData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CachedData(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CachedData(__first) as *const rt::c_void,
        size_of::<unique_ptr_CachedData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9380(
    __alloc: *mut allocator_unique_ptr_ConsumeCodeCacheTask,
    __first: *mut unique_ptr_ConsumeCodeCacheTask,
    __last: *mut unique_ptr_ConsumeCodeCacheTask,
    __result: *mut unique_ptr_ConsumeCodeCacheTask,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ConsumeCodeCacheTask(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ConsumeCodeCacheTask(__first) as *const rt::c_void,
        size_of::<unique_ptr_ConsumeCodeCacheTask>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d460(
    __alloc: *mut allocator_a669,
    __first: *mut unique_ptr_ConcurrentAllocationThread,
    __last: *mut unique_ptr_ConcurrentAllocationThread,
    __result: *mut unique_ptr_ConcurrentAllocationThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_e802(__result) as *mut rt::c_void,
        __to_address_e802(__first) as *const rt::c_void,
        size_of::<unique_ptr_ConcurrentAllocationThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4615(
    __alloc: *mut allocator_1dbf,
    __first: *mut unique_ptr_IdentityMapOnClientThread,
    __last: *mut unique_ptr_IdentityMapOnClientThread,
    __result: *mut unique_ptr_IdentityMapOnClientThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_a7d9(__result) as *mut rt::c_void,
        __to_address_a7d9(__first) as *const rt::c_void,
        size_of::<unique_ptr_IdentityMapOnClientThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c29b(
    __alloc: *mut allocator_unique_ptr_InfiniteLooperThread,
    __first: *mut unique_ptr_InfiniteLooperThread,
    __last: *mut unique_ptr_InfiniteLooperThread,
    __result: *mut unique_ptr_InfiniteLooperThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_InfiniteLooperThread(__result) as *mut rt::c_void,
        __to_address_unique_ptr_InfiniteLooperThread(__first) as *const rt::c_void,
        size_of::<unique_ptr_InfiniteLooperThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_014a(
    __alloc: *mut allocator_1c93,
    __first: *mut unique_ptr_9903,
    __last: *mut unique_ptr_9903,
    __result: *mut unique_ptr_9903,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_acab(__result) as *mut rt::c_void,
        __to_address_acab(__first) as *const rt::c_void,
        size_of::<unique_ptr_9903>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5ab9(
    __alloc: *mut allocator_bedc,
    __first: *mut unique_ptr_SharedFixedArrayAllocationThread,
    __last: *mut unique_ptr_SharedFixedArrayAllocationThread,
    __result: *mut unique_ptr_SharedFixedArrayAllocationThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_6719(__result) as *mut rt::c_void,
        __to_address_6719(__first) as *const rt::c_void,
        size_of::<unique_ptr_SharedFixedArrayAllocationThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8267(
    __alloc: *mut allocator_2981,
    __first: *mut unique_ptr_c5fa,
    __last: *mut unique_ptr_c5fa,
    __result: *mut unique_ptr_c5fa,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_e2ec(__result) as *mut rt::c_void,
        __to_address_e2ec(__first) as *const rt::c_void,
        size_of::<unique_ptr_c5fa>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7262(
    __alloc: *mut allocator_329d,
    __first: *mut unique_ptr_SharedMapSpaceAllocationThread,
    __last: *mut unique_ptr_SharedMapSpaceAllocationThread,
    __result: *mut unique_ptr_SharedMapSpaceAllocationThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_be0f(__result) as *mut rt::c_void,
        __to_address_be0f(__first) as *const rt::c_void,
        size_of::<unique_ptr_SharedMapSpaceAllocationThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3210(
    __alloc: *mut allocator_589b,
    __first: *mut unique_ptr_SharedOldSpaceAllocationThread,
    __last: *mut unique_ptr_SharedOldSpaceAllocationThread,
    __result: *mut unique_ptr_SharedOldSpaceAllocationThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f949(__result) as *mut rt::c_void,
        __to_address_f949(__first) as *const rt::c_void,
        size_of::<unique_ptr_SharedOldSpaceAllocationThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_13c9(
    __alloc: *mut allocator_d9a9,
    __first: *mut unique_ptr_6b6d,
    __last: *mut unique_ptr_6b6d,
    __result: *mut unique_ptr_6b6d,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_82ac(__result) as *mut rt::c_void,
        __to_address_82ac(__first) as *const rt::c_void,
        size_of::<unique_ptr_6b6d>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7329(
    __alloc: *mut allocator_e56d,
    __first: *mut unique_ptr_c1d7,
    __last: *mut unique_ptr_c1d7,
    __result: *mut unique_ptr_c1d7,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_51f9(__result) as *mut rt::c_void,
        __to_address_51f9(__first) as *const rt::c_void,
        size_of::<unique_ptr_c1d7>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1ace(
    __alloc: *mut allocator_ed8e,
    __first: *mut unique_ptr_b3bc,
    __last: *mut unique_ptr_b3bc,
    __result: *mut unique_ptr_b3bc,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_225d(__result) as *mut rt::c_void,
        __to_address_225d(__first) as *const rt::c_void,
        size_of::<unique_ptr_b3bc>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_90f0(
    __alloc: *mut allocator_c7f2,
    __first: *mut unique_ptr_IsolateAllocatingThread,
    __last: *mut unique_ptr_IsolateAllocatingThread,
    __result: *mut unique_ptr_IsolateAllocatingThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7c3e(__result) as *mut rt::c_void,
        __to_address_7c3e(__first) as *const rt::c_void,
        size_of::<unique_ptr_IsolateAllocatingThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2ac0(
    __alloc: *mut allocator_8ccc,
    __first: *mut variant_i8_ElementOfImplCorpusType,
    __last: *mut variant_i8_ElementOfImplCorpusType,
    __result: *mut variant_i8_ElementOfImplCorpusType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_eff7(__result) as *mut rt::c_void,
        __to_address_eff7(__first) as *const rt::c_void,
        size_of::<variant_i8_ElementOfImplCorpusType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c1d2(
    __alloc: *mut allocator_32cd,
    __first: *mut variant_CopyableAny_dc04,
    __last: *mut variant_CopyableAny_dc04,
    mut __result: *mut variant_CopyableAny_dc04,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_845b);
        __make_exception_guard_df89(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c3e3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_fc9a::construct_cfb8(*__alloc, __to_address_4e9b(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_845b::__complete(&raw mut guard);
        __allocator_destroy_dbab(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_03af(
    __alloc: *mut allocator_a290,
    __first: *mut variant_CopyableAny_f486,
    __last: *mut variant_CopyableAny_f486,
    mut __result: *mut variant_CopyableAny_f486,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_808a);
        __make_exception_guard_8d3e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_68ab::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_b355::construct_1d6a(*__alloc, __to_address_4ca7(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_808a::__complete(&raw mut guard);
        __allocator_destroy_8f32(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_105c(
    __alloc: *mut allocator_6ab5,
    __first: *mut variant_ede0,
    __last: *mut variant_ede0,
    __result: *mut variant_ede0,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_9f50(__result) as *mut rt::c_void,
        __to_address_9f50(__first) as *const rt::c_void,
        size_of::<variant_ede0>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2003(
    __alloc: *mut allocator_39d9,
    __first: *mut variant_ElementOfImplCorpusType_i32,
    __last: *mut variant_ElementOfImplCorpusType_i32,
    __result: *mut variant_ElementOfImplCorpusType_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_9af9(__result) as *mut rt::c_void,
        __to_address_9af9(__first) as *const rt::c_void,
        size_of::<variant_ElementOfImplCorpusType_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4eea(
    __alloc: *mut allocator_aca7,
    __first: *mut variant_d3fa,
    __last: *mut variant_d3fa,
    mut __result: *mut variant_d3fa,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0176);
        __make_exception_guard_46e4(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2329::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_7d3b::construct_d5f8(*__alloc, __to_address_1a79(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0176::__complete(&raw mut guard);
        __allocator_destroy_567b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0554(
    __alloc: *mut allocator_c0b9,
    __first: *mut variant_e1d0,
    __last: *mut variant_e1d0,
    mut __result: *mut variant_e1d0,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_281a);
        __make_exception_guard_d863(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4fa2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_ce48::construct_a3a2(*__alloc, __to_address_a8fa(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_281a::__complete(&raw mut guard);
        __allocator_destroy_c506(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d647(
    __alloc: *mut allocator_e7a9,
    __first: *mut variant_ElementOfImplCorpusType_u32,
    __last: *mut variant_ElementOfImplCorpusType_u32,
    __result: *mut variant_ElementOfImplCorpusType_u32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_7c9e(__result) as *mut rt::c_void,
        __to_address_7c9e(__first) as *const rt::c_void,
        size_of::<variant_ElementOfImplCorpusType_u32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0686(
    __alloc: *mut allocator_d56d,
    __first: *mut variant_09ab,
    __last: *mut variant_09ab,
    __result: *mut variant_09ab,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_f346(__result) as *mut rt::c_void,
        __to_address_f346(__first) as *const rt::c_void,
        size_of::<variant_09ab>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_97fb(
    __alloc: *mut allocator_856f,
    __first: *mut variant_00fe,
    __last: *mut variant_00fe,
    mut __result: *mut variant_00fe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ce6b);
        __make_exception_guard_e67f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6314::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_6ccf::construct_9bc9(*__alloc, __to_address_9434(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ce6b::__complete(&raw mut guard);
        __allocator_destroy_f6e9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e7d0(
    __alloc: *mut allocator_1975,
    __first: *mut variant_37e9,
    __last: *mut variant_37e9,
    mut __result: *mut variant_37e9,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b3f8);
        __make_exception_guard_daff(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d947::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_4df1::construct_fc2e(*__alloc, __to_address_2ca4(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b3f8::__complete(&raw mut guard);
        __allocator_destroy_952f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2447(
    __alloc: *mut allocator_f876,
    __first: *mut variant_1f78,
    __last: *mut variant_1f78,
    __result: *mut variant_1f78,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_b1c4(__result) as *mut rt::c_void,
        __to_address_b1c4(__first) as *const rt::c_void,
        size_of::<variant_1f78>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_24fa(
    __alloc: *mut allocator_variant_Flag_Flag,
    __first: *mut variant_Flag_Flag,
    __last: *mut variant_Flag_Flag,
    __result: *mut variant_Flag_Flag,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_variant_Flag_Flag(__result) as *mut rt::c_void,
        __to_address_variant_Flag_Flag(__first) as *const rt::c_void,
        size_of::<variant_Flag_Flag>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_488d(
    __alloc: *mut allocator_vector_Edge,
    __first: *mut vector_Edge,
    __last: *mut vector_Edge,
    __result: *mut vector_Edge,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Edge(__result) as *mut rt::c_void,
        __to_address_vector_Edge(__first) as *const rt::c_void,
        size_of::<vector_Edge>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_af3a(
    __alloc: *mut allocator_vector_u16,
    __first: *mut __Cr_vector_u16_afb8d,
    __last: *mut __Cr_vector_u16_afb8d,
    __result: *mut __Cr_vector_u16_afb8d,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_u16(__result) as *mut rt::c_void,
        __to_address_vector_u16(__first) as *const rt::c_void,
        size_of::<__Cr_vector_u16_afb8d>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b71a(
    __alloc: *mut allocator_Matcher_i32_ref,
    __first: *mut Matcher_i32_ref,
    __last: *mut Matcher_i32_ref,
    mut __result: *mut Matcher_i32_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_673b);
        __make_exception_guard_c643(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2159::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_i32_ref::construct_Matcher_i32_ref_953f(
                *__alloc,
                __to_address_Matcher_i32_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_673b::__complete(&raw mut guard);
        __allocator_destroy_7377(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6e7d(
    __alloc: *mut allocator_6cb4,
    __first: *mut Matcher_f37d,
    __last: *mut Matcher_f37d,
    mut __result: *mut Matcher_f37d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6621);
        __make_exception_guard_3ff2(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_786a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_e9ea::construct_360c(*__alloc, __to_address_fbed(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6621::__complete(&raw mut guard);
        __allocator_destroy_69e2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f92b(
    __alloc: *mut allocator_Matcher_string_ref,
    __first: *mut Matcher_string_ref,
    __last: *mut Matcher_string_ref,
    mut __result: *mut Matcher_string_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e56d);
        __make_exception_guard_f760(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_918c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_string_ref::construct_6d2c(
                *__alloc,
                __to_address_Matcher_string_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e56d::__complete(&raw mut guard);
        __allocator_destroy_5363(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f0e8(
    __alloc: *mut allocator_Matcher_u8_ref,
    __first: *mut Matcher_u8_ref,
    __last: *mut Matcher_u8_ref,
    mut __result: *mut Matcher_u8_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_bf52);
        __make_exception_guard_4bc1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5313::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_u8_ref::construct_Matcher_u8_ref_Matcher_u8_ref_0(
                *__alloc,
                __to_address_Matcher_u8_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_bf52::__complete(&raw mut guard);
        __allocator_destroy_a5da(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ea3f(
    __alloc: *mut allocator_Matcher_u32_ref,
    __first: *mut Matcher_u32_ref,
    __last: *mut Matcher_u32_ref,
    mut __result: *mut Matcher_u32_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f785);
        __make_exception_guard_42a6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5183::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_u32_ref::construct_Matcher_u32_ref_f60e(
                *__alloc,
                __to_address_Matcher_u32_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f785::__complete(&raw mut guard);
        __allocator_destroy_3565(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_798e(
    __alloc: *mut allocator_Matcher_u16_ref,
    __first: *mut Matcher_u16_ref,
    __last: *mut Matcher_u16_ref,
    mut __result: *mut Matcher_u16_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_099a);
        __make_exception_guard_c4c1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e41::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_u16_ref::construct_Matcher_u16_ref_afae(
                *__alloc,
                __to_address_Matcher_u16_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_099a::__complete(&raw mut guard);
        __allocator_destroy_5672(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_549d(
    __alloc: *mut allocator_Matcher_TryAbortResult_ref,
    __first: *mut Matcher_TryAbortResult_ref,
    __last: *mut Matcher_TryAbortResult_ref,
    mut __result: *mut Matcher_TryAbortResult_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6237);
        __make_exception_guard_4436(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fe70::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_867a::construct_12a5(*__alloc, __to_address_Matcher_TryAbortResult_ref(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6237::__complete(&raw mut guard);
        __allocator_destroy_12b1(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d7bd(
    __alloc: *mut allocator_Matcher_BasicBlock_ptr_ref,
    __first: *mut Matcher_BasicBlock_ptr_ref,
    __last: *mut Matcher_BasicBlock_ptr_ref,
    mut __result: *mut Matcher_BasicBlock_ptr_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_ed18);
        __make_exception_guard_f319(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ded5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_07c6::construct_0774(*__alloc, __to_address_Matcher_BasicBlock_ptr_ref(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_ed18::__complete(&raw mut guard);
        __allocator_destroy_6bc7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6c1a(
    __alloc: *mut allocator_Matcher_Node_ptr,
    __first: *mut Matcher_Node_ptr,
    __last: *mut Matcher_Node_ptr,
    mut __result: *mut Matcher_Node_ptr,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_d830);
        __make_exception_guard_ac04(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_770f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_2f10(
                *__alloc,
                __to_address_Matcher_Node_ptr(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_d830::__complete(&raw mut guard);
        __allocator_destroy_9e16(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3db4(
    __alloc: *mut allocator_Matcher_Node_ptr_ref,
    __first: *mut Matcher_Node_ptr_ref,
    __last: *mut Matcher_Node_ptr_ref,
    mut __result: *mut Matcher_Node_ptr_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4f1b);
        __make_exception_guard_86bf(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_340c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_Node_ptr_ref::construct_bf79(
                *__alloc,
                __to_address_Matcher_Node_ptr_ref(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4f1b::__complete(&raw mut guard);
        __allocator_destroy_c7b3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8b24(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1058b,
    __first: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4db7);
        __make_exception_guard_f9dd(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6eb6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_be760::construct_6e7b(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e33c5(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4db7::__complete(&raw mut guard);
        __allocator_destroy_797a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_662c(
    __alloc: *mut __Cr_allocator_InstantiationInfo_f7089,
    __first: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4265);
        __make_exception_guard_c556(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e5d7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_edb87::construct_a46f(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fd93d(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4265::__complete(&raw mut guard);
        __allocator_destroy_ff99(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a9ef(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c6a93,
    __first: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3f32);
        __make_exception_guard_30df(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c810::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_0fb12::construct_74f1(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_09f29(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3f32::__complete(&raw mut guard);
        __allocator_destroy_39e7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bedd(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c001,
    __first: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_139b);
        __make_exception_guard_e46f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_df2c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e::construct_b7e3(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d5c5a(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_139b::__complete(&raw mut guard);
        __allocator_destroy_bc2f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_34a2(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d342d,
    __first: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1adc);
        __make_exception_guard_f3d8(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d880::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_89f48::construct_50b7(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_35a74(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1adc::__complete(&raw mut guard);
        __allocator_destroy_6c68(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f1e4(
    __alloc: *mut __Cr_allocator_InstantiationInfo_a0773,
    __first: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3130);
        __make_exception_guard_e02e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c25d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d::construct_78c7(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a804d(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3130::__complete(&raw mut guard);
        __allocator_destroy_2fd2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_731c(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4d724,
    __first: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_2448);
        __make_exception_guard_8c85(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_76d9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_579d5::construct_db6a(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_2f30f(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_2448::__complete(&raw mut guard);
        __allocator_destroy_a7b0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_73b4(
    __alloc: *mut __Cr_allocator_InstantiationInfo_77d43,
    __first: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_78cc);
        __make_exception_guard_d0b1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_425d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_06398::construct_a675(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_d1577(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_78cc::__complete(&raw mut guard);
        __allocator_destroy_805c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5c77(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4a470,
    __first: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7bc8);
        __make_exception_guard_cea7(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bcf8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_5eb46::construct_c8f6(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b420c(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7bc8::__complete(&raw mut guard);
        __allocator_destroy_55bf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3636(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d04da,
    __first: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_611f);
        __make_exception_guard_2ecb(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b35a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_def7f::construct_3077(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_90d40(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_611f::__complete(&raw mut guard);
        __allocator_destroy_9ab6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dacb(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c1fc,
    __first: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_10db);
        __make_exception_guard_ccbf(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5627::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_5a05c::construct_3a7b(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e7a0f(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_10db::__complete(&raw mut guard);
        __allocator_destroy_1ce8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d553(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c19dc,
    __first: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9ec0);
        __make_exception_guard_735d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_cf78::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_90ced::construct_e6c4(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_e54b3(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9ec0::__complete(&raw mut guard);
        __allocator_destroy_f256(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3ade(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c462e,
    __first: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1431);
        __make_exception_guard_8ad9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_997f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_30dd2::construct_8719(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_bfb2f(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1431::__complete(&raw mut guard);
        __allocator_destroy_6612(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_add0(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c37ff,
    __first: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1bbf);
        __make_exception_guard_b03c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_79dc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_7491c::construct_00e7(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_8d44b(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1bbf::__complete(&raw mut guard);
        __allocator_destroy_0f26(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c14d(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b4e96,
    __first: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_295d);
        __make_exception_guard_845b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_38bb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_cac51::construct_b9c5(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fbaf1(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_295d::__complete(&raw mut guard);
        __allocator_destroy_277d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1894(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1c79e,
    __first: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b5f1);
        __make_exception_guard_857d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_89c6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_040f5::construct_b166(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_b571f(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b5f1::__complete(&raw mut guard);
        __allocator_destroy_cece(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b704(
    __alloc: *mut __Cr_allocator_InstantiationInfo_57bc6,
    __first: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a4fe);
        __make_exception_guard_6d51(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_02cd::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_b4a39::construct_37cb(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_5f34d(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a4fe::__complete(&raw mut guard);
        __allocator_destroy_0acf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8d36(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6feea,
    __first: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_d5cf);
        __make_exception_guard_d914(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_968f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_b4343::construct_2554(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_59f2f(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_d5cf::__complete(&raw mut guard);
        __allocator_destroy_db10(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0082(
    __alloc: *mut __Cr_allocator_InstantiationInfo_8782a,
    __first: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_782c);
        __make_exception_guard_4006(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e26f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_51c2b::construct_e232(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_515ae(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_782c::__complete(&raw mut guard);
        __allocator_destroy_4561(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b318(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e7b66,
    __first: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_dbf2);
        __make_exception_guard_2f5b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_765c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_e14cb::construct_37fc(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_688ea(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_dbf2::__complete(&raw mut guard);
        __allocator_destroy_c880(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_33d9(
    __alloc: *mut __Cr_allocator_InstantiationInfo_272bc,
    __first: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a4cd);
        __make_exception_guard_ad44(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9a08::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a::construct_911a(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7f917(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a4cd::__complete(&raw mut guard);
        __allocator_destroy_28af(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b60f(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c0681,
    __first: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_f7f6);
        __make_exception_guard_b0d9(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_93da::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_92613::construct_8c22(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_28f42(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_f7f6::__complete(&raw mut guard);
        __allocator_destroy_bd2a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d042(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2ca35,
    __first: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b21e);
        __make_exception_guard_9e12(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9491::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf::construct_feb3(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_177e8(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b21e::__complete(&raw mut guard);
        __allocator_destroy_00b0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a200(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b09ba,
    __first: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_61ef);
        __make_exception_guard_7423(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0181::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_cb277::construct_dca5(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_fe2f9(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_61ef::__complete(&raw mut guard);
        __allocator_destroy_abc9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d830(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2600a,
    __first: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_87f3);
        __make_exception_guard_ccdb(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0809::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_26d92::construct_35c2(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_44cb6(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_87f3::__complete(&raw mut guard);
        __allocator_destroy_fcec(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bc42(
    __alloc: *mut __Cr_allocator_InstantiationInfo_ccda7,
    __first: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_bd33);
        __make_exception_guard_3a55(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4099::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_f0682::construct_9582(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_03ed2(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_bd33::__complete(&raw mut guard);
        __allocator_destroy_7661(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7a52(
    __alloc: *mut __Cr_allocator_InstantiationInfo_9bea0,
    __first: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_e5c5);
        __make_exception_guard_c740(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_832a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_ad493::construct_84a2(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_4b489(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_e5c5::__complete(&raw mut guard);
        __allocator_destroy_eae3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b14a(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4cebd,
    __first: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_3775);
        __make_exception_guard_0fc8(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5362::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_2b189::construct_a84a(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_7d10e(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_3775::__complete(&raw mut guard);
        __allocator_destroy_d70a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9237(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6e622,
    __first: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7a02);
        __make_exception_guard_9dc6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a0cf::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_1ee71::construct_bb29(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_9c5c3(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7a02::__complete(&raw mut guard);
        __allocator_destroy_1b02(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d379(
    __alloc: *mut __Cr_allocator_InstantiationInfo_60d85,
    __first: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_b55d);
        __make_exception_guard_2f23(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d726::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_f333a::construct_85b3(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_6d661(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_b55d::__complete(&raw mut guard);
        __allocator_destroy_dd17(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1ebb(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e6f6c,
    __first: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_7b8b);
        __make_exception_guard_3d63(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0dd7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_62fdd::construct_b8ae(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_cc4c9(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_7b8b::__complete(&raw mut guard);
        __allocator_destroy_cd17(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d9a2(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4e9d8,
    __first: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_8abd);
        __make_exception_guard_1028(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b649::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_3ec31::construct_aaf1(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_a6556(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_8abd::__complete(&raw mut guard);
        __allocator_destroy_68fb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_31d6(
    __alloc: *mut __Cr_allocator_InstantiationInfo_43040,
    __first: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    mut __result: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_af5c);
        __make_exception_guard_6757(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_045f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_InstantiationInfo_a31a8::construct_ce35(
                *__alloc,
                __Cr___to_address_InstantiationInfo_InstantiationInfo_ptr_141_ddb94(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_af5c::__complete(&raw mut guard);
        __allocator_destroy_c1e8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5a62(
    __alloc: *mut allocator_eb02,
    __first: *mut *mut ParameterizedTestSuiteInfoBase,
    __last: *mut *mut ParameterizedTestSuiteInfoBase,
    __result: *mut *mut ParameterizedTestSuiteInfoBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_48c2(__result) as *mut rt::c_void,
        __to_address_48c2(__first) as *const rt::c_void,
        size_of::<*mut ParameterizedTestSuiteInfoBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_73a3(
    __alloc: *mut allocator_DriverActionSpec,
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DriverActionSpec(__result) as *mut rt::c_void,
        __to_address_DriverActionSpec(__first) as *const rt::c_void,
        size_of::<DriverActionSpec>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_EdgeSpec_EdgeSpec_ptr(
    __alloc: *mut allocator_EdgeSpec,
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EdgeSpec(__result) as *mut rt::c_void,
        __to_address_EdgeSpec(__first) as *const rt::c_void,
        size_of::<EdgeSpec>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2b99(
    __alloc: *mut allocator_SourceModuleSpec,
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    mut __result: *mut SourceModuleSpec,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_5fb6);
        __make_exception_guard_fb8f(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6cb2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SourceModuleSpec::construct_SourceModuleSpec_18b3(
                *__alloc,
                __to_address_SourceModuleSpec(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_5fb6::__complete(&raw mut guard);
        __allocator_destroy_5605(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_StmtSpec_StmtSpec_ptr(
    __alloc: *mut allocator_StmtSpec,
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StmtSpec(__result) as *mut rt::c_void,
        __to_address_StmtSpec(__first) as *const rt::c_void,
        size_of::<StmtSpec>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1013(
    __alloc: *mut allocator_SyntheticModuleKind,
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SyntheticModuleKind(__result) as *mut rt::c_void,
        __to_address_SyntheticModuleKind(__first) as *const rt::c_void,
        size_of::<SyntheticModuleKind>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2225(
    __alloc: *mut allocator_Global_Module,
    __first: *mut Global_Module,
    __last: *mut Global_Module,
    mut __result: *mut Global_Module,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_6eee);
        __make_exception_guard_0f82(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9da7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_Module::construct_Global_Module_Global_Module_0(
                *__alloc,
                __to_address_Global_Module(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_6eee::__complete(&raw mut guard);
        __allocator_destroy_7424(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4811(
    __alloc: *mut allocator_Isolate_ptr,
    __first: *mut *mut Isolate,
    __last: *mut *mut Isolate,
    __result: *mut *mut Isolate,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Isolate_ptr(__result) as *mut rt::c_void,
        __to_address_Isolate_ptr(__first) as *const rt::c_void,
        size_of::<*mut Isolate>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_02fd(
    __alloc: *mut allocator_Local_String_,
    __first: *mut Local_String_,
    __last: *mut Local_String_,
    __result: *mut Local_String_,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Local_String_(__result) as *mut rt::c_void,
        __to_address_Local_String_(__first) as *const rt::c_void,
        size_of::<Local_String_>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3989(
    __alloc: *mut allocator_TracedReference_Object,
    __first: *mut TracedReference_Object,
    __last: *mut TracedReference_Object,
    mut __result: *mut TracedReference_Object,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_79ae);
        __make_exception_guard_2668(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_05d1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TracedReference_Object::construct_71d0(
                *__alloc,
                __to_address_TracedReference_Object(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_79ae::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Location_Location_ptr(
    __alloc: *mut allocator_Location,
    __first: *mut Location,
    __last: *mut Location,
    __result: *mut Location,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Location(__result) as *mut rt::c_void,
        __to_address_Location(__first) as *const rt::c_void,
        size_of::<Location>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_755b(
    __alloc: *mut allocator_ScopeType,
    __first: *mut ScopeIterator_ScopeType,
    __last: *mut ScopeIterator_ScopeType,
    __result: *mut ScopeIterator_ScopeType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ScopeType(__result) as *mut rt::c_void,
        __to_address_ScopeType(__first) as *const rt::c_void,
        size_of::<ScopeIterator_ScopeType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6dbe(
    __alloc: *mut allocator_ObjectRequest,
    __first: *mut InnerPointerResolutionTest_ObjectRequest,
    __last: *mut InnerPointerResolutionTest_ObjectRequest,
    __result: *mut InnerPointerResolutionTest_ObjectRequest,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectRequest(__result) as *mut rt::c_void,
        __to_address_ObjectRequest(__first) as *const rt::c_void,
        size_of::<InnerPointerResolutionTest_ObjectRequest>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_121a(
    __alloc: *mut allocator_SnapshotScopeId,
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __result: *mut SnapshotScopeId,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SnapshotScopeId(__result) as *mut rt::c_void,
        __to_address_SnapshotScopeId(__first) as *const rt::c_void,
        size_of::<SnapshotScopeId>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e0bc(
    __alloc: *mut allocator_SnapshotSourceScopeData_ptr,
    __first: *mut *mut SnapshotSourceScopeData,
    __last: *mut *mut SnapshotSourceScopeData,
    __result: *mut *mut SnapshotSourceScopeData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SnapshotSourceScopeData_ptr(__result) as *mut rt::c_void,
        __to_address_SnapshotSourceScopeData_ptr(__first) as *const rt::c_void,
        size_of::<*mut SnapshotSourceScopeData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_490c(
    __alloc: *mut allocator_SnapshotSourceScopeData,
    __first: *mut SnapshotSourceScopeData,
    __last: *mut SnapshotSourceScopeData,
    mut __result: *mut SnapshotSourceScopeData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a00a);
        __make_exception_guard_9a8d(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0efc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_d8ef::construct_786d(*__alloc, __to_address_SnapshotSourceScopeData(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a00a::__complete(&raw mut guard);
        __allocator_destroy_282a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8f4b(
    __alloc: *mut allocator_TracedReferenceWrapper_ptr,
    __first: *mut *mut TracedReferenceWrapper,
    __last: *mut *mut TracedReferenceWrapper,
    __result: *mut *mut TracedReferenceWrapper,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TracedReferenceWrapper_ptr(__result) as *mut rt::c_void,
        __to_address_TracedReferenceWrapper_ptr(__first) as *const rt::c_void,
        size_of::<*mut TracedReferenceWrapper>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_de1e(
    __alloc: *mut allocator_VariableDefinition,
    __first: *mut VariableDefinition,
    __last: *mut VariableDefinition,
    mut __result: *mut VariableDefinition,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4952);
        __make_exception_guard_de1a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d958::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_VariableDefinition::construct_4598(
                *__alloc,
                __to_address_VariableDefinition(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4952::__complete(&raw mut guard);
        __allocator_destroy_445a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_Chunk_p_5dae2(
    __alloc: *mut __Cr_allocator_Chunk_ad100,
    __first: *mut Collector_i32_Chunk,
    __last: *mut Collector_i32_Chunk,
    mut __result: *mut Collector_i32_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_10e6);
        __make_exception_guard_579a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            __Cr_allocator_traits_allocator_Chunk_c9432::construct_Chunk_Chunk_0(
                *__alloc,
                __Cr___to_address_Chunk_Chunk_ptr_141_4289a(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_10e6::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_a283(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f16b(
    __alloc: *mut allocator_DirectHandleUnchecked_HeapNumber,
    __first: *mut DirectHandleUnchecked_HeapNumber,
    __last: *mut DirectHandleUnchecked_HeapNumber,
    __result: *mut DirectHandleUnchecked_HeapNumber,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_HeapNumber(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_HeapNumber(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_HeapNumber>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d20c(
    __alloc: *mut allocator_DirectHandleUnchecked_JSObject,
    __first: *mut DirectHandleUnchecked_JSObject,
    __last: *mut DirectHandleUnchecked_JSObject,
    __result: *mut DirectHandleUnchecked_JSObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_JSObject(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_JSObject(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_JSObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8b99(
    __alloc: *mut allocator_FeedbackSlot,
    __first: *mut FeedbackSlot,
    __last: *mut FeedbackSlot,
    __result: *mut FeedbackSlot,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FeedbackSlot(__result) as *mut rt::c_void,
        __to_address_FeedbackSlot(__first) as *const rt::c_void,
        size_of::<FeedbackSlot>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f67f(
    __alloc: *mut allocator_Handle_FixedArray,
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_FixedArray(__result) as *mut rt::c_void,
        __to_address_Handle_FixedArray(__first) as *const rt::c_void,
        size_of::<Handle_FixedArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4dfe(
    __alloc: *mut allocator_Handle_HeapNumber,
    __first: *mut Handle_HeapNumber,
    __last: *mut Handle_HeapNumber,
    __result: *mut Handle_HeapNumber,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_HeapNumber(__result) as *mut rt::c_void,
        __to_address_Handle_HeapNumber(__first) as *const rt::c_void,
        size_of::<Handle_HeapNumber>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ada3(
    __alloc: *mut allocator_Handle_JSArray,
    __first: *mut Handle_JSArray,
    __last: *mut Handle_JSArray,
    __result: *mut Handle_JSArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_JSArray(__result) as *mut rt::c_void,
        __to_address_Handle_JSArray(__first) as *const rt::c_void,
        size_of::<Handle_JSArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b8bd(
    __alloc: *mut allocator_Handle_Map,
    __first: *mut Handle_Map,
    __last: *mut Handle_Map,
    __result: *mut Handle_Map,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_Map(__result) as *mut rt::c_void,
        __to_address_Handle_Map(__first) as *const rt::c_void,
        size_of::<Handle_Map>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ece0(
    __alloc: *mut allocator_Handle_String_,
    __first: *mut Handle_String_,
    __last: *mut Handle_String_,
    __result: *mut Handle_String_,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_String_(__result) as *mut rt::c_void,
        __to_address_Handle_String_(__first) as *const rt::c_void,
        size_of::<Handle_String_>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d3f8(
    __alloc: *mut allocator_Handle_WasmExportedFunction,
    __first: *mut Handle_WasmExportedFunction,
    __last: *mut Handle_WasmExportedFunction,
    __result: *mut Handle_WasmExportedFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_WasmExportedFunction(__result) as *mut rt::c_void,
        __to_address_Handle_WasmExportedFunction(__first) as *const rt::c_void,
        size_of::<Handle_WasmExportedFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1d21(
    __alloc: *mut allocator_ParkedThread_ptr,
    __first: *mut *mut ParkedThread,
    __last: *mut *mut ParkedThread,
    __result: *mut *mut ParkedThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ParkedThread_ptr(__result) as *mut rt::c_void,
        __to_address_ParkedThread_ptr(__first) as *const rt::c_void,
        size_of::<*mut ParkedThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_778d(
    __alloc: *mut allocator_PositionTableEntry,
    __first: *mut PositionTableEntry,
    __last: *mut PositionTableEntry,
    __result: *mut PositionTableEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PositionTableEntry(__result) as *mut rt::c_void,
        __to_address_PositionTableEntry(__first) as *const rt::c_void,
        size_of::<PositionTableEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1884(
    __alloc: *mut allocator_PropertyDetails,
    __first: *mut PropertyDetails,
    __last: *mut PropertyDetails,
    __result: *mut PropertyDetails,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PropertyDetails(__result) as *mut rt::c_void,
        __to_address_PropertyDetails(__first) as *const rt::c_void,
        size_of::<PropertyDetails>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Register_Register_ptr(
    __alloc: *mut allocator_Register,
    __first: *mut Register,
    __last: *mut Register,
    __result: *mut Register,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Register(__result) as *mut rt::c_void,
        __to_address_Register(__first) as *const rt::c_void,
        size_of::<Register>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_02be(
    __alloc: *mut allocator_RunningThread_ptr,
    __first: *mut *mut RunningThread,
    __last: *mut *mut RunningThread,
    __result: *mut *mut RunningThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RunningThread_ptr(__result) as *mut rt::c_void,
        __to_address_RunningThread_ptr(__first) as *const rt::c_void,
        size_of::<*mut RunningThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4b56(
    __alloc: *mut allocator_Segment_ptr,
    __first: *mut *mut Segment,
    __last: *mut *mut Segment,
    __result: *mut *mut Segment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Segment_ptr(__result) as *mut rt::c_void,
        __to_address_Segment_ptr(__first) as *const rt::c_void,
        size_of::<*mut Segment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f465(
    __alloc: *mut allocator_SegmentBase,
    __first: *mut SegmentedTableBase_SegmentBase,
    __last: *mut SegmentedTableBase_SegmentBase,
    __result: *mut SegmentedTableBase_SegmentBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SegmentBase(__result) as *mut rt::c_void,
        __to_address_SegmentBase(__first) as *const rt::c_void,
        size_of::<SegmentedTableBase_SegmentBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c40f(
    __alloc: *mut allocator_Tagged_FixedArray,
    __first: *mut Tagged_FixedArray,
    __last: *mut Tagged_FixedArray,
    __result: *mut Tagged_FixedArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Tagged_FixedArray(__result) as *mut rt::c_void,
        __to_address_Tagged_FixedArray(__first) as *const rt::c_void,
        size_of::<Tagged_FixedArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __Cr___uninitialized_allocator_relocate_allocator_Value_Value_ptr_allocator_Value_ref_Value_ptr_Value_ptr_Value_p_9b8ef(
    __alloc: *mut __Cr_allocator_Value_e93dc,
    __first: *mut Token_Value,
    __last: *mut Token_Value,
    __result: *mut Token_Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Value_Value_ptr_141_3f5e7(__result) as *mut rt::c_void,
        __Cr___to_address_Value_Value_ptr_141_3f5e7(__first) as *const rt::c_void,
        size_of::<Token_Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_875e(
    __alloc: *mut allocator_WasmCodePointer,
    __first: *mut WasmCodePointer,
    __last: *mut WasmCodePointer,
    __result: *mut WasmCodePointer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmCodePointer(__result) as *mut rt::c_void,
        __to_address_WasmCodePointer(__first) as *const rt::c_void,
        size_of::<WasmCodePointer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_55b6(
    __alloc: *mut allocator_XMMRegister,
    __first: *mut XMMRegister,
    __last: *mut XMMRegister,
    __result: *mut XMMRegister,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_XMMRegister(__result) as *mut rt::c_void,
        __to_address_XMMRegister(__first) as *const rt::c_void,
        size_of::<XMMRegister>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2a7f(
    __alloc: *mut allocator_AllocatedOperand,
    __first: *mut AllocatedOperand,
    __last: *mut AllocatedOperand,
    __result: *mut AllocatedOperand,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_AllocatedOperand(__result) as *mut rt::c_void,
        __to_address_AllocatedOperand(__first) as *const rt::c_void,
        size_of::<AllocatedOperand>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8978(
    __alloc: *mut allocator_ConstantOperand,
    __first: *mut ConstantOperand,
    __last: *mut ConstantOperand,
    __result: *mut ConstantOperand,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ConstantOperand(__result) as *mut rt::c_void,
        __to_address_ConstantOperand(__first) as *const rt::c_void,
        size_of::<ConstantOperand>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_01fc(
    __alloc: *mut allocator_FeedbackSource,
    __first: *mut FeedbackSource,
    __last: *mut FeedbackSource,
    __result: *mut FeedbackSource,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FeedbackSource(__result) as *mut rt::c_void,
        __to_address_FeedbackSource(__first) as *const rt::c_void,
        size_of::<FeedbackSource>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_10d7(
    __alloc: *mut allocator_InstructionOperand,
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __result: *mut InstructionOperand,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_InstructionOperand(__result) as *mut rt::c_void,
        __to_address_InstructionOperand(__first) as *const rt::c_void,
        size_of::<InstructionOperand>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d3e6(
    __alloc: *mut allocator_BlockCompletion,
    __first: *mut InstructionSequenceTest_BlockCompletion,
    __last: *mut InstructionSequenceTest_BlockCompletion,
    __result: *mut InstructionSequenceTest_BlockCompletion,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BlockCompletion(__result) as *mut rt::c_void,
        __to_address_BlockCompletion(__first) as *const rt::c_void,
        size_of::<InstructionSequenceTest_BlockCompletion>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_LoopData_LoopData_ptr(
    __alloc: *mut allocator_LoopData,
    __first: *mut InstructionSequenceTest_LoopData,
    __last: *mut InstructionSequenceTest_LoopData,
    __result: *mut InstructionSequenceTest_LoopData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LoopData(__result) as *mut rt::c_void,
        __to_address_LoopData(__first) as *const rt::c_void,
        size_of::<InstructionSequenceTest_LoopData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6301(
    __alloc: *mut allocator_PersistentMap_i32_i32,
    __first: *mut PersistentMap_i32_i32,
    __last: *mut PersistentMap_i32_i32,
    __result: *mut PersistentMap_i32_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_PersistentMap_i32_i32(__result) as *mut rt::c_void,
        __to_address_PersistentMap_i32_i32(__first) as *const rt::c_void,
        size_of::<PersistentMap_i32_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Type_Type_ptr(
    __alloc: *mut __Cr_allocator_Type_a33b9,
    __first: *mut Type,
    __last: *mut Type,
    __result: *mut Type,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_Type_Type_ptr_141_ab71a(__result) as *mut rt::c_void,
        __Cr___to_address_Type_Type_ptr_141_ab71a(__first) as *const rt::c_void,
        size_of::<Type>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c2ec(
    __alloc: *mut __Cr_allocator_Block_ptr_8552e,
    __first: *mut *mut crate::src::compiler::turboshaft::graph::Block,
    __last: *mut *mut crate::src::compiler::turboshaft::graph::Block,
    __result: *mut *mut crate::src::compiler::turboshaft::graph::Block,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Block_ptr(__result) as *mut rt::c_void,
        __to_address_Block_ptr(__first) as *const rt::c_void,
        size_of::<*mut crate::src::compiler::turboshaft::graph::Block>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_67b3(
    __alloc: *mut allocator_RegisterTransfer,
    __first: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __last: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __result: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RegisterTransfer(__result) as *mut rt::c_void,
        __to_address_RegisterTransfer(__first) as *const rt::c_void,
        size_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>()
            .wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bf4a(
    __alloc: *mut allocator_GoldenCase,
    __first: *mut GoldenCase,
    __last: *mut GoldenCase,
    mut __result: *mut GoldenCase,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_29fd);
        __make_exception_guard_7734(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9b64::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_GoldenCase::construct_GoldenCase_GoldenCase_0(
                *__alloc,
                __to_address_GoldenCase(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_29fd::__complete(&raw mut guard);
        __allocator_destroy_d0a5(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f89e(
    __alloc: *mut allocator_StackEntry,
    __first: *mut HAMT_i32_i32_Iterator__StackEntry,
    __last: *mut HAMT_i32_i32_Iterator__StackEntry,
    __result: *mut HAMT_i32_i32_Iterator__StackEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StackEntry(__result) as *mut rt::c_void,
        __to_address_StackEntry(__first) as *const rt::c_void,
        size_of::<HAMT_i32_i32_Iterator__StackEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Flag_Flag_ptr(
    __alloc: *mut allocator_Flag,
    __first: *mut Flag,
    __last: *mut Flag,
    __result: *mut Flag,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Flag(__result) as *mut rt::c_void,
        __to_address_Flag(__first) as *const rt::c_void,
        size_of::<Flag>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr(
    __alloc: *mut allocator_Node_ptr,
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Node_ptr(__result) as *mut rt::c_void,
        __to_address_Node_ptr(__first) as *const rt::c_void,
        size_of::<*mut Node>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fc46(
    __alloc: *mut allocator_InternalFieldData_ptr,
    __first: *mut *mut InternalFieldData,
    __last: *mut *mut InternalFieldData,
    __result: *mut *mut InternalFieldData,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_InternalFieldData_ptr(__result) as *mut rt::c_void,
        __to_address_InternalFieldData_ptr(__first) as *const rt::c_void,
        size_of::<*mut InternalFieldData>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c23(
    __alloc: *mut allocator_OneByteResource_ptr,
    __first: *mut *mut OneByteResource,
    __last: *mut *mut OneByteResource,
    __result: *mut *mut OneByteResource,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_OneByteResource_ptr(__result) as *mut rt::c_void,
        __to_address_OneByteResource_ptr(__first) as *const rt::c_void,
        size_of::<*mut OneByteResource>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f199(
    __alloc: *mut allocator_TwoByteResource_ptr,
    __first: *mut *mut TwoByteResource,
    __last: *mut *mut TwoByteResource,
    __result: *mut *mut TwoByteResource,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TwoByteResource_ptr(__result) as *mut rt::c_void,
        __to_address_TwoByteResource_ptr(__first) as *const rt::c_void,
        size_of::<*mut TwoByteResource>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8b13(
    __alloc: *mut allocator_DebugSideTableEntry,
    __first: *mut DebugSideTableEntry,
    __last: *mut DebugSideTableEntry,
    mut __result: *mut DebugSideTableEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_37a4);
        __make_exception_guard_99c7(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5eb5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_DebugSideTableEntry::construct_297d(
                *__alloc,
                __to_address_DebugSideTableEntry(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_37a4::__complete(&raw mut guard);
        __allocator_destroy_ea80(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_545d(
    __alloc: *mut allocator_FuzzBinopOp,
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FuzzBinopOp(__result) as *mut rt::c_void,
        __to_address_FuzzBinopOp(__first) as *const rt::c_void,
        size_of::<FuzzBinopOp>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_21ce(
    __alloc: *mut allocator_FieldType,
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_FieldType(__result) as *mut rt::c_void,
        __to_address_FieldType(__first) as *const rt::c_void,
        size_of::<FieldType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Module_Module_ptr(
    __alloc: *mut allocator_Module,
    __first: *mut Module,
    __last: *mut Module,
    mut __result: *mut Module,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_1efe);
        __make_exception_guard_6ad1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Module::construct_Module_Module_0(*__alloc, __to_address_Module(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_1efe::__complete(&raw mut guard);
        __allocator_destroy_allocator_Module_f3a3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_066a(
    __alloc: *mut allocator_RecursionGroup,
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    mut __result: *mut RecursionGroup,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_0320);
        __make_exception_guard_0dc1(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8061::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_RecursionGroup::construct_RecursionGroup_RecursionGroup_0(
                *__alloc,
                __to_address_RecursionGroup(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_0320::__complete(&raw mut guard);
        __allocator_destroy_28e6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_SubType_SubType_ptr(
    __alloc: *mut allocator_SubType,
    __first: *mut SubType,
    __last: *mut SubType,
    mut __result: *mut SubType,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_a175);
        __make_exception_guard_95a8(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SubType::construct_SubType_SubType_0(
                *__alloc,
                __to_address_SubType(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_a175::__complete(&raw mut guard);
        __allocator_destroy_c466(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_ValType_ValType_ptr(
    __alloc: *mut allocator_ValType,
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ValType(__result) as *mut rt::c_void,
        __to_address_ValType(__first) as *const rt::c_void,
        size_of::<ValType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c62e(
    __alloc: *mut allocator_WasmModuleCompiled,
    __first: *mut WasmModuleCompiled,
    __last: *mut WasmModuleCompiled,
    __result: *mut WasmModuleCompiled,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmModuleCompiled(__result) as *mut rt::c_void,
        __to_address_WasmModuleCompiled(__first) as *const rt::c_void,
        size_of::<WasmModuleCompiled>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6d9c(
    __alloc: *mut allocator_WasmModuleDecoded,
    __first: *mut WasmModuleDecoded,
    __last: *mut WasmModuleDecoded,
    __result: *mut WasmModuleDecoded,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmModuleDecoded(__result) as *mut rt::c_void,
        __to_address_WasmModuleDecoded(__first) as *const rt::c_void,
        size_of::<WasmModuleDecoded>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5a58(
    __alloc: *mut allocator_WasmModuleInstantiated,
    __first: *mut WasmModuleInstantiated,
    __last: *mut WasmModuleInstantiated,
    __result: *mut WasmModuleInstantiated,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_WasmModuleInstantiated(__result) as *mut rt::c_void,
        __to_address_WasmModuleInstantiated(__first) as *const rt::c_void,
        size_of::<WasmModuleInstantiated>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e927(
    __alloc: *mut RecyclingZoneAllocator_i32,
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_i32(__result) as *mut rt::c_void,
        __to_address_i32(__first) as *const rt::c_void,
        size_of::<i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ZoneIntAllocator_i32_ptr(
    __alloc: *mut ZoneIntAllocator,
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_i32(__result) as *mut rt::c_void,
        __to_address_i32(__first) as *const rt::c_void,
        size_of::<i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
