//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__bit_reference::{__bit_iterator_vector_bool_0, __bit_reference_vector_bool_1};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::array::array_i32_4;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__algorithm::copy::{__copy_50e9, __copy_7b0a, __copy_92fd};
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __copy_trivial_impl_f64_f64, __copy_trivial_impl_i32_ptr_i32_ptr,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __in_out_result_const_i8_ptr_88eb, __in_out_result_f64_ptr_f64_ptr, __in_out_result_i32_ptr_ptr_i32_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr, __wrap_iter_u8_ptr,
};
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
use crate::test_::shared::copies::lib::__algorithm::copy::__copy_b39d;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_4d2d3,
    __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_f4392,
    __copy_move_unwrap_iters___copy_impl_01bd, __copy_move_unwrap_iters___copy_impl_042b,
    __copy_move_unwrap_iters___copy_impl_0602, __copy_move_unwrap_iters___copy_impl_064d,
    __copy_move_unwrap_iters___copy_impl_0b03, __copy_move_unwrap_iters___copy_impl_0e17,
    __copy_move_unwrap_iters___copy_impl_11ad, __copy_move_unwrap_iters___copy_impl_12e0,
    __copy_move_unwrap_iters___copy_impl_14bd, __copy_move_unwrap_iters___copy_impl_1831,
    __copy_move_unwrap_iters___copy_impl_1a10, __copy_move_unwrap_iters___copy_impl_1cd8,
    __copy_move_unwrap_iters___copy_impl_1d43, __copy_move_unwrap_iters___copy_impl_1e68,
    __copy_move_unwrap_iters___copy_impl_22f1, __copy_move_unwrap_iters___copy_impl_22f4,
    __copy_move_unwrap_iters___copy_impl_2313, __copy_move_unwrap_iters___copy_impl_23d3,
    __copy_move_unwrap_iters___copy_impl_25dd, __copy_move_unwrap_iters___copy_impl_2684,
    __copy_move_unwrap_iters___copy_impl_271e, __copy_move_unwrap_iters___copy_impl_285f,
    __copy_move_unwrap_iters___copy_impl_2988, __copy_move_unwrap_iters___copy_impl_2beb,
    __copy_move_unwrap_iters___copy_impl_2cc6, __copy_move_unwrap_iters___copy_impl_2e69,
    __copy_move_unwrap_iters___copy_impl_2f83, __copy_move_unwrap_iters___copy_impl_306e,
    __copy_move_unwrap_iters___copy_impl_31cc, __copy_move_unwrap_iters___copy_impl_32a1,
    __copy_move_unwrap_iters___copy_impl_32f5, __copy_move_unwrap_iters___copy_impl_3431,
    __copy_move_unwrap_iters___copy_impl_3470, __copy_move_unwrap_iters___copy_impl_3546,
    __copy_move_unwrap_iters___copy_impl_354e, __copy_move_unwrap_iters___copy_impl_3770,
    __copy_move_unwrap_iters___copy_impl_379b, __copy_move_unwrap_iters___copy_impl_3b55,
    __copy_move_unwrap_iters___copy_impl_4066, __copy_move_unwrap_iters___copy_impl_4195,
    __copy_move_unwrap_iters___copy_impl_4397, __copy_move_unwrap_iters___copy_impl_45e9,
    __copy_move_unwrap_iters___copy_impl_467e, __copy_move_unwrap_iters___copy_impl_4ec3,
    __copy_move_unwrap_iters___copy_impl_4f19, __copy_move_unwrap_iters___copy_impl_5518,
    __copy_move_unwrap_iters___copy_impl_5622, __copy_move_unwrap_iters___copy_impl_5819,
    __copy_move_unwrap_iters___copy_impl_5840, __copy_move_unwrap_iters___copy_impl_5975,
    __copy_move_unwrap_iters___copy_impl_5b53, __copy_move_unwrap_iters___copy_impl_5c10,
    __copy_move_unwrap_iters___copy_impl_5e5e, __copy_move_unwrap_iters___copy_impl_648a,
    __copy_move_unwrap_iters___copy_impl_6c81, __copy_move_unwrap_iters___copy_impl_6fee,
    __copy_move_unwrap_iters___copy_impl_723c, __copy_move_unwrap_iters___copy_impl_743e,
    __copy_move_unwrap_iters___copy_impl_758d, __copy_move_unwrap_iters___copy_impl_7912,
    __copy_move_unwrap_iters___copy_impl_796b, __copy_move_unwrap_iters___copy_impl_7c10,
    __copy_move_unwrap_iters___copy_impl_7d64, __copy_move_unwrap_iters___copy_impl_7e46,
    __copy_move_unwrap_iters___copy_impl_7f01, __copy_move_unwrap_iters___copy_impl_80bc,
    __copy_move_unwrap_iters___copy_impl_8242, __copy_move_unwrap_iters___copy_impl_84a5,
    __copy_move_unwrap_iters___copy_impl_8618, __copy_move_unwrap_iters___copy_impl_888d,
    __copy_move_unwrap_iters___copy_impl_8f9c, __copy_move_unwrap_iters___copy_impl_920a,
    __copy_move_unwrap_iters___copy_impl_930c, __copy_move_unwrap_iters___copy_impl_94f9,
    __copy_move_unwrap_iters___copy_impl_9698, __copy_move_unwrap_iters___copy_impl_969e,
    __copy_move_unwrap_iters___copy_impl_98d7, __copy_move_unwrap_iters___copy_impl_9e34,
    __copy_move_unwrap_iters___copy_impl_9e70, __copy_move_unwrap_iters___copy_impl_9eff,
    __copy_move_unwrap_iters___copy_impl_9fae, __copy_move_unwrap_iters___copy_impl_a159,
    __copy_move_unwrap_iters___copy_impl_a3c9, __copy_move_unwrap_iters___copy_impl_a51a,
    __copy_move_unwrap_iters___copy_impl_a853, __copy_move_unwrap_iters___copy_impl_b01a,
    __copy_move_unwrap_iters___copy_impl_b11e, __copy_move_unwrap_iters___copy_impl_b568,
    __copy_move_unwrap_iters___copy_impl_b5c3, __copy_move_unwrap_iters___copy_impl_b73e,
    __copy_move_unwrap_iters___copy_impl_ba6b, __copy_move_unwrap_iters___copy_impl_bb77,
    __copy_move_unwrap_iters___copy_impl_bc73, __copy_move_unwrap_iters___copy_impl_be0a,
    __copy_move_unwrap_iters___copy_impl_bef6, __copy_move_unwrap_iters___copy_impl_c004,
    __copy_move_unwrap_iters___copy_impl_c287, __copy_move_unwrap_iters___copy_impl_c6b5,
    __copy_move_unwrap_iters___copy_impl_c89f, __copy_move_unwrap_iters___copy_impl_cd7d,
    __copy_move_unwrap_iters___copy_impl_cea1, __copy_move_unwrap_iters___copy_impl_cf92,
    __copy_move_unwrap_iters___copy_impl_d18b, __copy_move_unwrap_iters___copy_impl_d24d,
    __copy_move_unwrap_iters___copy_impl_d37c, __copy_move_unwrap_iters___copy_impl_d390,
    __copy_move_unwrap_iters___copy_impl_db34, __copy_move_unwrap_iters___copy_impl_e483,
    __copy_move_unwrap_iters___copy_impl_e5d8, __copy_move_unwrap_iters___copy_impl_e6ca,
    __copy_move_unwrap_iters___copy_impl_e922, __copy_move_unwrap_iters___copy_impl_ead3,
    __copy_move_unwrap_iters___copy_impl_ebf0, __copy_move_unwrap_iters___copy_impl_ec90,
    __copy_move_unwrap_iters___copy_impl_eca3, __copy_move_unwrap_iters___copy_impl_efbc,
    __copy_move_unwrap_iters___copy_impl_f0f1, __copy_move_unwrap_iters___copy_impl_f66e,
    __copy_move_unwrap_iters___copy_impl_f767, __copy_move_unwrap_iters___copy_impl_fa57,
    __copy_move_unwrap_iters___copy_impl_fa6c, __copy_move_unwrap_iters___copy_impl_fc06, __copy_trivial_impl_063f,
    __copy_trivial_impl_069a, __copy_trivial_impl_0bc0, __copy_trivial_impl_0bd8, __copy_trivial_impl_181a,
    __copy_trivial_impl_1dd0, __copy_trivial_impl_2737, __copy_trivial_impl_2a96, __copy_trivial_impl_2adb,
    __copy_trivial_impl_2de7, __copy_trivial_impl_3971, __copy_trivial_impl_410a, __copy_trivial_impl_4112,
    __copy_trivial_impl_4757, __copy_trivial_impl_48a5, __copy_trivial_impl_4d4c, __copy_trivial_impl_548c,
    __copy_trivial_impl_55b5, __copy_trivial_impl_57c3, __copy_trivial_impl_6705, __copy_trivial_impl_6c3d,
    __copy_trivial_impl_71da, __copy_trivial_impl_7ff9, __copy_trivial_impl_842d, __copy_trivial_impl_8f26,
    __copy_trivial_impl_9235, __copy_trivial_impl_9338, __copy_trivial_impl_9730, __copy_trivial_impl_9906,
    __copy_trivial_impl_9abd, __copy_trivial_impl_Edge_Edge, __copy_trivial_impl_GenericKind_GenericKind,
    __copy_trivial_impl_MemoryRange_MemoryRange, __copy_trivial_impl_WasmOpcode_WasmOpcode,
    __copy_trivial_impl_WasmValue_WasmValue, __copy_trivial_impl_a5b6, __copy_trivial_impl_ab20,
    __copy_trivial_impl_ac21, __copy_trivial_impl_b9d4, __copy_trivial_impl_bd50, __copy_trivial_impl_c0d3,
    __copy_trivial_impl_ca34, __copy_trivial_impl_ce68, __copy_trivial_impl_const_AddOrSub128_AddOrSub128,
    __copy_trivial_impl_const_AddressType_AddressType, __copy_trivial_impl_const_ArchShuffle_ArchShuffle,
    __copy_trivial_impl_const_BoundedLoop_BoundedLoop, __copy_trivial_impl_const_Chunk_Chunk,
    __copy_trivial_impl_const_CompileType_CompileType, __copy_trivial_impl_const_EdgeKind_EdgeKind,
    __copy_trivial_impl_const_Edge_Edge, __copy_trivial_impl_const_FieldType_FieldType,
    __copy_trivial_impl_const_FlagAndName_FlagAndName, __copy_trivial_impl_const_Flag_Flag,
    __copy_trivial_impl_const_Float32Type_Float32Type, __copy_trivial_impl_const_Float64Type_Float64Type,
    __copy_trivial_impl_const_FunctionId_FunctionId, __copy_trivial_impl_const_GenericKind_GenericKind,
    __copy_trivial_impl_const_MachInst2_MachInst2, __copy_trivial_impl_const_MemoryAccess_MemoryAccess,
    __copy_trivial_impl_const_Node_ptr_Node_ptr, __copy_trivial_impl_const_Nullability_Nullability,
    __copy_trivial_impl_const_OldLimit_OldLimit, __copy_trivial_impl_const_OpKind_OpKind,
    __copy_trivial_impl_const_PureOperator_PureOperator, __copy_trivial_impl_const_ScopeType_ScopeType,
    __copy_trivial_impl_const_SharedFlag_SharedFlag, __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr,
    __copy_trivial_impl_const_ValType_ValType, __copy_trivial_impl_const_Value_Value,
    __copy_trivial_impl_const_WasmOpcode_WasmOpcode, __copy_trivial_impl_const_WasmValue_WasmValue,
    __copy_trivial_impl_const_Word32Type_Word32Type, __copy_trivial_impl_const_Word64Type_Word64Type,
    __copy_trivial_impl_const_WrapperKind_WrapperKind, __copy_trivial_impl_const_YoungLimit_YoungLimit,
    __copy_trivial_impl_const_array_f32_16_array_f32_16, __copy_trivial_impl_const_array_f32_8_array_f32_8,
    __copy_trivial_impl_const_array_f64_8_array_f64_8, __copy_trivial_impl_const_array_i16_16_array_i16_16,
    __copy_trivial_impl_const_array_i32_4_array_i32_4, __copy_trivial_impl_const_array_i8_32_array_i8_32,
    __copy_trivial_impl_const_array_u16_16_array_u16_16, __copy_trivial_impl_const_array_u8_16_array_u8_16,
    __copy_trivial_impl_const_array_u8_32_array_u8_32, __copy_trivial_impl_const_i16_i16,
    __copy_trivial_impl_const_i8_i8, __copy_trivial_impl_const_void_ptr_void_ptr, __copy_trivial_impl_d00b,
    __copy_trivial_impl_d1e5, __copy_trivial_impl_d9ea,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa, __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9,
    __in_out_result_02b7, __in_out_result_036f, __in_out_result_0b8e, __in_out_result_0bf5, __in_out_result_1be3,
    __in_out_result_1e6a, __in_out_result_1ea8, __in_out_result_1f23, __in_out_result_1f3e, __in_out_result_296c,
    __in_out_result_29a2, __in_out_result_2c3e, __in_out_result_328c, __in_out_result_33ea, __in_out_result_34a4,
    __in_out_result_35ff, __in_out_result_3bab, __in_out_result_401d, __in_out_result_4072, __in_out_result_4500,
    __in_out_result_4582, __in_out_result_465d, __in_out_result_47f3, __in_out_result_48cd, __in_out_result_49a1,
    __in_out_result_49e1, __in_out_result_4ac1, __in_out_result_4b71, __in_out_result_52a0, __in_out_result_5315,
    __in_out_result_5427, __in_out_result_551b, __in_out_result_5a49, __in_out_result_62fd, __in_out_result_6c1c,
    __in_out_result_6c39, __in_out_result_6c64, __in_out_result_6cf7, __in_out_result_6d06, __in_out_result_710b,
    __in_out_result_720e, __in_out_result_72a0, __in_out_result_7992, __in_out_result_8705, __in_out_result_893a,
    __in_out_result_8975, __in_out_result_8d0b, __in_out_result_9556, __in_out_result_99c4, __in_out_result_9b43,
    __in_out_result_Edge_ptr_Edge_ptr, __in_out_result_GenericKind_ptr_GenericKind_ptr,
    __in_out_result_MemoryRange_ptr_MemoryRange_ptr, __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr,
    __in_out_result_WasmValue_ptr_WasmValue_ptr, __in_out_result___wrap_iter_Edge_ptr_Edge_ptr,
    __in_out_result___wrap_iter_i32_ptr_i32_ptr, __in_out_result_a15e, __in_out_result_a2c0, __in_out_result_a310,
    __in_out_result_a4a7, __in_out_result_a520, __in_out_result_a911, __in_out_result_aad0, __in_out_result_ab2f,
    __in_out_result_ac40, __in_out_result_ac58, __in_out_result_ac6b, __in_out_result_ad2c, __in_out_result_b103,
    __in_out_result_b4c0, __in_out_result_b4cf, __in_out_result_b639, __in_out_result_b9c2, __in_out_result_bda8,
    __in_out_result_c8ac, __in_out_result_ce04, __in_out_result_const_ASTNode_ptr_ASTNode_ptr,
    __in_out_result_const_Chunk_ptr_Chunk_ptr, __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr,
    __in_out_result_const_Edge_ptr_Edge_ptr, __in_out_result_const_Flag_ptr_Flag_ptr,
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_const_OldLimit_ptr_OldLimit_ptr,
    __in_out_result_const_OpKind_ptr_OpKind_ptr, __in_out_result_const_ValType_ptr_ValType_ptr,
    __in_out_result_const_Value_ptr_Value_ptr, __in_out_result_const_bool_ptr_8c42,
    __in_out_result_const_i16_ptr_i16_ptr, __in_out_result_const_i32_ptr_679a, __in_out_result_const_i8_ptr_i8_ptr,
    __in_out_result_const_i8_ptr_u16_ptr, __in_out_result_const_u16_ptr_24af, __in_out_result_const_u8_ptr_eb6d,
    __in_out_result_const_void_ptr_ptr_void_ptr_ptr, __in_out_result_d1f6, __in_out_result_dd3a, __in_out_result_de6b,
    __in_out_result_df13, __in_out_result_df58, __in_out_result_e4de, __in_out_result_e5b9, __in_out_result_e6df,
    __in_out_result_e89a, __in_out_result_e924, __in_out_result_e94b, __in_out_result_e997, __in_out_result_eae7,
    __in_out_result_ed58, __in_out_result_edad, __in_out_result_f072, __in_out_result_f073, __in_out_result_f40b,
    __in_out_result_f68b, __in_out_result_f77f, __in_out_result_f846, __in_out_result_f9dd, __in_out_result_fa56,
    __in_out_result_fcce, __in_out_result_fe94, __in_out_result_ff7a,
};
use crate::test_::unittests::copies::lib::__bit_reference::{
    __bit_iterator_vector_bool_1, __specialized_algorithm___copy_14b5,
};
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_i32, back_insert_iterator_vector_u16, back_insert_iterator_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr, __wrap_iter_Handle_FixedArray_ptr,
    __wrap_iter_NonTrivial_i32_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_ValType_ptr, __wrap_iter_const_i16_ptr,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_i8_ElementOfImplCorpusType,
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_bool_ptr_88e2(
        self,
        mut __first: *const bool,
        __last: *const bool,
        mut __result: __bit_iterator_vector_bool_0,
    ) -> __in_out_result_const_bool_ptr_8c42 {
        while __first != __last {
            __bit_reference_vector_bool_1::op_assign(&mut __result.op_deref(), *__first);
            __first = __first.add(1);
            __bit_iterator_vector_bool_0::op_inc(&raw mut __result);
        }
        __in_out_result_const_bool_ptr_8c42 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_i8_ptr_f230(
        self,
        mut __first: *const i8,
        __last: *const i8,
        mut __result: *mut u16,
    ) -> __in_out_result_const_i8_ptr_u16_ptr {
        while __first != __last {
            *__result = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_i8_ptr_u16_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5b8b(
        self,
        mut __first: *const CopyableAny,
        __last: *const CopyableAny,
        mut __result: *mut CopyableAny,
    ) -> __in_out_result_de6b {
        while __first != __last {
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_de6b { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4731(
        self,
        mut __first: *const DictionaryEntry_string,
        __last: *const DictionaryEntry_string,
        mut __result: *mut DictionaryEntry_string,
    ) -> __in_out_result_1e6a {
        while __first != __last {
            DictionaryEntry_string::internal_op_assign_DictionaryEntry_string_ref_61846(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1e6a { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5e6e(
        self,
        mut __first: *const DictionaryEntry_vector_i32,
        __last: *const DictionaryEntry_vector_i32,
        mut __result: *mut DictionaryEntry_vector_i32,
    ) -> __in_out_result_8705 {
        while __first != __last {
            DictionaryEntry_vector_i32::internal_op_assign_DictionaryEntry_vector_i32_ref_89918(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_8705 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_b112(
        self,
        mut __first: *const DictionaryEntry_vector_u8,
        __last: *const DictionaryEntry_vector_u8,
        mut __result: *mut DictionaryEntry_vector_u8,
    ) -> __in_out_result_1ea8 {
        while __first != __last {
            DictionaryEntry_vector_u8::internal_op_assign_DictionaryEntry_vector_u8_ref_84f2b(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1ea8 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_7748(
        self,
        mut __first: *const DictionaryEntry_vector_u16,
        __last: *const DictionaryEntry_vector_u16,
        mut __result: *mut DictionaryEntry_vector_u16,
    ) -> __in_out_result_aad0 {
        while __first != __last {
            DictionaryEntry_vector_u16::internal_op_assign_DictionaryEntry_vector_u16_ref_c19dc(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_aad0 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_61cb(
        self,
        mut __first: *const ASTNode,
        __last: *const ASTNode,
        mut __result: *mut ASTNode,
    ) -> __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
        while __first != __last {
            ASTNode::grammar_op_assign_ASTNode_ref_3c489(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_ASTNode_ptr_ASTNode_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_i32_ptr_921b(
        self,
        mut __first: *const i32,
        __last: *const i32,
        mut __result: back_insert_iterator_vector_i32,
    ) -> __in_out_result_const_i32_ptr_679a {
        while __first != __last {
            back_insert_iterator_vector_i32::op_assign(
                back_insert_iterator_vector_i32::op_deref(&raw mut __result),
                __first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_i32_ptr_679a { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u8_ptr_5ca6(
        self,
        mut __first: *const u8,
        __last: *const u8,
        mut __result: back_insert_iterator_vector_u8,
    ) -> __in_out_result_const_u8_ptr_eb6d {
        while __first != __last {
            back_insert_iterator_vector_u8::op_assign(
                back_insert_iterator_vector_u8::op_deref(&raw mut __result),
                __first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_u8_ptr_eb6d { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u16_ptr_92a8(
        self,
        mut __first: *const u16,
        __last: *const u16,
        mut __result: back_insert_iterator_vector_u16,
    ) -> __in_out_result_const_u16_ptr_24af {
        while __first != __last {
            back_insert_iterator_vector_u16::op_assign(
                back_insert_iterator_vector_u16::op_deref(&raw mut __result),
                __first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_u16_ptr_24af { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1433(
        self,
        mut __first: *const NonTrivial_i32,
        __last: *const NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result_df58 {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_f0727(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_df58 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_8419(
        self,
        mut __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result_551b {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_f0727(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_551b { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f05a(
        __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        __result: __bit_iterator_vector_bool_0,
    ) -> __in_out_result_9b43 {
        __specialized_algorithm___copy_14b5::call(__first, __last, __result)
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_2ac8(
        self,
        __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __result: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> __in_out_result_7992 {
        __copy_trivial_impl_d00b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4dd5(
        self,
        __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __result: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> __in_out_result_5427 {
        __copy_trivial_impl_8f26(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_OldLimit_OldLimit_0(
        self,
        __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
        __copy_trivial_impl_const_OldLimit_OldLimit(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_YoungLimit_YoungLimit_0(
        self,
        __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> __in_out_result_6cf7 {
        __copy_trivial_impl_const_YoungLimit_YoungLimit(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b8e9(
        self,
        __first: *const CustomSpaceIndex,
        __last: *const CustomSpaceIndex,
        __result: *mut CustomSpaceIndex,
    ) -> __in_out_result_72a0 {
        __copy_trivial_impl_ce68(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1a6b(
        self,
        __first: *const ElementOfImplCorpusType,
        __last: *const ElementOfImplCorpusType,
        __result: *mut ElementOfImplCorpusType,
    ) -> __in_out_result_e5b9 {
        __copy_trivial_impl_4d4c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Edge_Edge_0(
        self,
        __first: *const RegexpDFA_Edge,
        __last: *const RegexpDFA_Edge,
        __result: *mut RegexpDFA_Edge,
    ) -> __in_out_result_const_Edge_ptr_Edge_ptr {
        __copy_trivial_impl_const_Edge_Edge(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_i16_i16_0(
        self,
        __first: *const i16,
        __last: *const i16,
        __result: *mut i16,
    ) -> __in_out_result_const_i16_ptr_i16_ptr {
        __copy_trivial_impl_const_i16_i16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_173e6(
        self,
        __first: *const i8,
        __last: *const i8,
        __result: *mut i8,
    ) -> __in_out_result_const_i8_ptr_i8_ptr {
        __copy_trivial_impl_const_i8_i8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_f64_8_array_f64_8_0(
        self,
        __first: *const array_f64_8,
        __last: *const array_f64_8,
        __result: *mut array_f64_8,
    ) -> __in_out_result_6d06 {
        __copy_trivial_impl_const_array_f64_8_array_f64_8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c6bc(
        self,
        __first: *const array_f32_16,
        __last: *const array_f32_16,
        __result: *mut array_f32_16,
    ) -> __in_out_result_4b71 {
        __copy_trivial_impl_const_array_f32_16_array_f32_16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_f32_8_array_f32_8_0(
        self,
        __first: *const array_f32_8,
        __last: *const array_f32_8,
        __result: *mut array_f32_8,
    ) -> __in_out_result_8d0b {
        __copy_trivial_impl_const_array_f32_8_array_f32_8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_i32_4_array_i32_4_0(
        self,
        __first: *const array_i32_4,
        __last: *const array_i32_4,
        __result: *mut array_i32_4,
    ) -> __in_out_result_1f3e {
        __copy_trivial_impl_const_array_i32_4_array_i32_4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8aa8(
        self,
        __first: *const array_i16_16,
        __last: *const array_i16_16,
        __result: *mut array_i16_16,
    ) -> __in_out_result_fcce {
        __copy_trivial_impl_const_array_i16_16_array_i16_16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_i8_32_array_i8_32_0(
        self,
        __first: *const array_i8_32,
        __last: *const array_i8_32,
        __result: *mut array_i8_32,
    ) -> __in_out_result_0bf5 {
        __copy_trivial_impl_const_array_i8_32_array_i8_32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_u8_16_array_u8_16_0(
        self,
        __first: *const array_u8_16,
        __last: *const array_u8_16,
        __result: *mut array_u8_16,
    ) -> __in_out_result_4582 {
        __copy_trivial_impl_const_array_u8_16_array_u8_16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_array_u8_32_array_u8_32_0(
        self,
        __first: *const array_u8_32,
        __last: *const array_u8_32,
        __result: *mut array_u8_32,
    ) -> __in_out_result_f68b {
        __copy_trivial_impl_const_array_u8_32_array_u8_32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c164(
        self,
        __first: *const array_usize_12,
        __last: *const array_usize_12,
        __result: *mut array_usize_12,
    ) -> __in_out_result_6c64 {
        __copy_trivial_impl_57c3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_59df(
        self,
        __first: *const array_usize_4,
        __last: *const array_usize_4,
        __result: *mut array_usize_4,
    ) -> __in_out_result_34a4 {
        __copy_trivial_impl_9abd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7170(
        self,
        __first: *const array_usize_8,
        __last: *const array_usize_8,
        __result: *mut array_usize_8,
    ) -> __in_out_result_4072 {
        __copy_trivial_impl_d1e5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_57df(
        self,
        __first: *const array_u16_16,
        __last: *const array_u16_16,
        __result: *mut array_u16_16,
    ) -> __in_out_result_a4a7 {
        __copy_trivial_impl_const_array_u16_16_array_u16_16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_74a4(
        self,
        __first: *const variant_i8_ElementOfImplCorpusType,
        __last: *const variant_i8_ElementOfImplCorpusType,
        __result: *mut variant_i8_ElementOfImplCorpusType,
    ) -> __in_out_result_f846 {
        __copy_trivial_impl_71da(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_99e7(
        self,
        __first: *const variant_ElementOfImplCorpusType_i32,
        __last: *const variant_ElementOfImplCorpusType_i32,
        __result: *mut variant_ElementOfImplCorpusType_i32,
    ) -> __in_out_result_893a {
        __copy_trivial_impl_410a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_de63(
        self,
        __first: *const variant_ElementOfImplCorpusType_u32,
        __last: *const variant_ElementOfImplCorpusType_u32,
        __result: *mut variant_ElementOfImplCorpusType_u32,
    ) -> __in_out_result_35ff {
        __copy_trivial_impl_9235(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_96c4(
        self,
        __first: *const variant_Flag_Flag,
        __last: *const variant_Flag_Flag,
        __result: *mut variant_Flag_Flag,
    ) -> __in_out_result_a310 {
        __copy_trivial_impl_2adb(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ed4b(
        self,
        __first: *const DefaultExportKind,
        __last: *const DefaultExportKind,
        __result: *mut DefaultExportKind,
    ) -> __in_out_result_8975 {
        __copy_trivial_impl_7ff9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6b6b(
        self,
        __first: *const DriverActionKind,
        __last: *const DriverActionKind,
        __result: *mut DriverActionKind,
    ) -> __in_out_result_e924 {
        __copy_trivial_impl_6705(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_EdgeKind_EdgeKind_0(
        self,
        __first: *const EdgeKind,
        __last: *const EdgeKind,
        __result: *mut EdgeKind,
    ) -> __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
        __copy_trivial_impl_const_EdgeKind_EdgeKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_OpKind_OpKind_0(
        self,
        __first: *const OpKind,
        __last: *const OpKind,
        __result: *mut OpKind,
    ) -> __in_out_result_const_OpKind_ptr_OpKind_ptr {
        __copy_trivial_impl_const_OpKind_OpKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_df36(
        self,
        __first: *const SyntheticModuleKind,
        __last: *const SyntheticModuleKind,
        __result: *mut SyntheticModuleKind,
    ) -> __in_out_result_fe94 {
        __copy_trivial_impl_2737(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_84fa(
        self,
        __first: *const ThenSettleKind,
        __last: *const ThenSettleKind,
        __result: *mut ThenSettleKind,
    ) -> __in_out_result_fa56 {
        __copy_trivial_impl_ca34(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_WrapperKind_WrapperKind_0(
        self,
        __first: *const WrapperKind,
        __last: *const WrapperKind,
        __result: *mut WrapperKind,
    ) -> __in_out_result_465d {
        __copy_trivial_impl_const_WrapperKind_WrapperKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0c6f(
        self,
        __first: *const Local_String_,
        __last: *const Local_String_,
        __result: *mut Local_String_,
    ) -> __in_out_result_ac6b {
        __copy_trivial_impl_0bd8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Chunk_Chunk_0(
        self,
        __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
        __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
        __result: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> __in_out_result_const_Chunk_ptr_Chunk_ptr {
        __copy_trivial_impl_const_Chunk_Chunk(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_SharedFlag_SharedFlag_0(
        self,
        __first: *const SharedFlag,
        __last: *const SharedFlag,
        __result: *mut SharedFlag,
    ) -> __in_out_result_328c {
        __copy_trivial_impl_const_SharedFlag_SharedFlag(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ScopeType_ScopeType_0(
        self,
        __first: *const ScopeIterator_ScopeType,
        __last: *const ScopeIterator_ScopeType,
        __result: *mut ScopeIterator_ScopeType,
    ) -> __in_out_result_a15e {
        __copy_trivial_impl_const_ScopeType_ScopeType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_abab(
        self,
        __first: *const InnerPointerResolutionTest_ObjectRequest,
        __last: *const InnerPointerResolutionTest_ObjectRequest,
        __result: *mut InnerPointerResolutionTest_ObjectRequest,
    ) -> __in_out_result_4500 {
        __copy_trivial_impl_9730(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_cf46(
        self,
        __first: *const SnapshotScopeId,
        __last: *const SnapshotScopeId,
        __result: *mut SnapshotScopeId,
    ) -> __in_out_result_e94b {
        __copy_trivial_impl_2de7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_FlagAndName_FlagAndName_0(
        self,
        __first: *const FlagAndName,
        __last: *const FlagAndName,
        __result: *mut FlagAndName,
    ) -> __in_out_result_f073 {
        __copy_trivial_impl_const_FlagAndName_FlagAndName(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_08be(
        self,
        __first: *const Handle_JSArray,
        __last: *const Handle_JSArray,
        __result: *mut Handle_JSArray,
    ) -> __in_out_result_6c39 {
        __copy_trivial_impl_0bc0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_426a(
        self,
        __first: *const MicrotaskQueueTestConfig,
        __last: *const MicrotaskQueueTestConfig,
        __result: *mut MicrotaskQueueTestConfig,
    ) -> __in_out_result_c8ac {
        __copy_trivial_impl_2a96(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_bbe8(
        self,
        __first: *const NumberFormatSpan,
        __last: *const NumberFormatSpan,
        __result: *mut NumberFormatSpan,
    ) -> __in_out_result_401d {
        __copy_trivial_impl_48a5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_FunctionId_FunctionId_0(
        self,
        __first: *const Runtime_FunctionId,
        __last: *const Runtime_FunctionId,
        __result: *mut Runtime_FunctionId,
    ) -> __in_out_result_e997 {
        __copy_trivial_impl_const_FunctionId_FunctionId(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4b99(
        self,
        __first: *const Tagged_Object,
        __last: *const Tagged_Object,
        __result: *mut Tagged_Object,
    ) -> __in_out_result_5a49 {
        __copy_trivial_impl_6c3d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_9f07(
        self,
        __first: *const ParameterType,
        __last: *const ParameterType,
        __result: *mut ParameterType,
    ) -> __in_out_result_99c4 {
        __copy_trivial_impl_b9d4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_09cb(
        self,
        __first: *const AllocatedOperand,
        __last: *const AllocatedOperand,
        __result: *mut AllocatedOperand,
    ) -> __in_out_result_ff7a {
        __copy_trivial_impl_bd50(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6694(
        self,
        __first: *const ConstantOperand,
        __last: *const ConstantOperand,
        __result: *mut ConstantOperand,
    ) -> __in_out_result_0b8e {
        __copy_trivial_impl_d9ea(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_5a7b(
        self,
        __first: *const ElementAccess,
        __last: *const ElementAccess,
        __result: *mut ElementAccess,
    ) -> __in_out_result_4ac1 {
        __copy_trivial_impl_a5b6(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d57b(
        self,
        __first: *const InstructionOperand,
        __last: *const InstructionOperand,
        __result: *mut InstructionOperand,
    ) -> __in_out_result_edad {
        __copy_trivial_impl_c0d3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1f44(
        self,
        __first: *const WriteBarrierKind,
        __last: *const WriteBarrierKind,
        __result: *mut WriteBarrierKind,
    ) -> __in_out_result_5315 {
        __copy_trivial_impl_1dd0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7bbb(
        self,
        __first: *const SharedOperator,
        __last: *const SharedOperator,
        __result: *mut SharedOperator,
    ) -> __in_out_result_bda8 {
        __copy_trivial_impl_9906(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_89c7(
        self,
        __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __result: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> __in_out_result_b9c2 {
        __copy_trivial_impl_069a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3639(
        self,
        __first: *const PureOperator,
        __last: *const PureOperator,
        __result: *mut PureOperator,
    ) -> __in_out_result_f072 {
        __copy_trivial_impl_const_PureOperator_PureOperator(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e7b8(
        self,
        __first: *const BinaryOperation,
        __last: *const BinaryOperation,
        __result: *mut BinaryOperation,
    ) -> __in_out_result_a520 {
        __copy_trivial_impl_ac21(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ddf1(
        self,
        __first: *const LoadWithToInt64Extension,
        __last: *const LoadWithToInt64Extension,
        __result: *mut LoadWithToInt64Extension,
    ) -> __in_out_result_e6df {
        __copy_trivial_impl_ab20(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_MachInst2_MachInst2_0(
        self,
        __first: *const MachInst2,
        __last: *const MachInst2,
        __result: *mut MachInst2,
    ) -> __in_out_result_eae7 {
        __copy_trivial_impl_const_MachInst2_MachInst2(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_44c0(
        self,
        __first: *const MemoryAccess,
        __last: *const MemoryAccess,
        __result: *mut MemoryAccess,
    ) -> __in_out_result_dd3a {
        __copy_trivial_impl_const_MemoryAccess_MemoryAccess(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_AddOrSub128_AddOrSub128_0(
        self,
        __first: *const AddOrSub128,
        __last: *const AddOrSub128,
        __result: *mut AddOrSub128,
    ) -> __in_out_result_49e1 {
        __copy_trivial_impl_const_AddOrSub128_AddOrSub128(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ArchShuffle_ArchShuffle_0(
        self,
        __first: *const ArchShuffle,
        __last: *const ArchShuffle,
        __result: *mut ArchShuffle,
    ) -> __in_out_result_036f {
        __copy_trivial_impl_const_ArchShuffle_ArchShuffle(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_BoundedLoop_BoundedLoop_0(
        self,
        __first: *const BoundedLoop,
        __last: *const BoundedLoop,
        __result: *mut BoundedLoop,
    ) -> __in_out_result_b4cf {
        __copy_trivial_impl_const_BoundedLoop_BoundedLoop(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_913b(
        self,
        __first: *const BoundedPartialLoop,
        __last: *const BoundedPartialLoop,
        __result: *mut BoundedPartialLoop,
    ) -> __in_out_result_ed58 {
        __copy_trivial_impl_55b5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Float32Type_Float32Type_0(
        self,
        __first: *const Float32Type,
        __last: *const Float32Type,
        __result: *mut Float32Type,
    ) -> __in_out_result_29a2 {
        __copy_trivial_impl_const_Float32Type_Float32Type(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Float64Type_Float64Type_0(
        self,
        __first: *const Float64Type,
        __last: *const Float64Type,
        __result: *mut Float64Type,
    ) -> __in_out_result_ab2f {
        __copy_trivial_impl_const_Float64Type_Float64Type(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_62f6(
        self,
        __first: *const OverflowBinopOp,
        __last: *const OverflowBinopOp,
        __result: *mut OverflowBinopOp,
    ) -> __in_out_result_9556 {
        __copy_trivial_impl_548c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1773(
        self,
        __first: *const ShuffleWithZeroInput,
        __last: *const ShuffleWithZeroInput,
        __result: *mut ShuffleWithZeroInput,
    ) -> __in_out_result_df13 {
        __copy_trivial_impl_9338(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2907(
        self,
        __first: *const SwizzleConstants,
        __last: *const SwizzleConstants,
        __result: *mut SwizzleConstants,
    ) -> __in_out_result_e4de {
        __copy_trivial_impl_3971(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Word32Type_Word32Type_0(
        self,
        __first: *const Word32Type,
        __last: *const Word32Type,
        __result: *mut Word32Type,
    ) -> __in_out_result_ad2c {
        __copy_trivial_impl_const_Word32Type_Word32Type(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Word64Type_Word64Type_0(
        self,
        __first: *const Word64Type,
        __last: *const Word64Type,
        __result: *mut Word64Type,
    ) -> __in_out_result_296c {
        __copy_trivial_impl_const_Word64Type_Word64Type(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Flag_Flag_0(
        self,
        __first: *const Flag,
        __last: *const Flag,
        __result: *mut Flag,
    ) -> __in_out_result_const_Flag_ptr_Flag_ptr {
        __copy_trivial_impl_const_Flag_Flag(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_AddressType_AddressType_0(
        self,
        __first: *const AddressType,
        __last: *const AddressType,
        __result: *mut AddressType,
    ) -> __in_out_result_62fd {
        __copy_trivial_impl_const_AddressType_AddressType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_CompileType_CompileType_0(
        self,
        __first: *const CompileType,
        __last: *const CompileType,
        __result: *mut CompileType,
    ) -> __in_out_result_ce04 {
        __copy_trivial_impl_const_CompileType_CompileType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Value_Value_0(
        self,
        __first: *const DebugSideTable_Entry_Value,
        __last: *const DebugSideTable_Entry_Value,
        __result: *mut DebugSideTable_Entry_Value,
    ) -> __in_out_result_const_Value_ptr_Value_ptr {
        __copy_trivial_impl_const_Value_Value(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_a03b(
        self,
        __first: *const FuzzExtMulPairwiseTree,
        __last: *const FuzzExtMulPairwiseTree,
        __result: *mut FuzzExtMulPairwiseTree,
    ) -> __in_out_result_ac40 {
        __copy_trivial_impl_4112(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_GenericKind_GenericKind_0(
        self,
        __first: *const GenericKind,
        __last: *const GenericKind,
        __result: *mut GenericKind,
    ) -> __in_out_result_6c1c {
        __copy_trivial_impl_const_GenericKind_GenericKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Nullability_Nullability_0(
        self,
        __first: *const Nullability,
        __last: *const Nullability,
        __result: *mut Nullability,
    ) -> __in_out_result_b4c0 {
        __copy_trivial_impl_const_Nullability_Nullability(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ef8d(
        self,
        __first: *const TrapHandlerStyle,
        __last: *const TrapHandlerStyle,
        __result: *mut TrapHandlerStyle,
    ) -> __in_out_result_f77f {
        __copy_trivial_impl_181a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_603e(
        self,
        __first: *const WasmCodeRange,
        __last: *const WasmCodeRange,
        __result: *mut WasmCodeRange,
    ) -> __in_out_result_1be3 {
        __copy_trivial_impl_4757(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_WasmOpcode_WasmOpcode_0(
        self,
        __first: *const WasmOpcode,
        __last: *const WasmOpcode,
        __result: *mut WasmOpcode,
    ) -> __in_out_result_d1f6 {
        __copy_trivial_impl_const_WasmOpcode_WasmOpcode(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_WasmValue_WasmValue_0(
        self,
        __first: *const WasmValue,
        __last: *const WasmValue,
        __result: *mut WasmValue,
    ) -> __in_out_result_f40b {
        __copy_trivial_impl_const_WasmValue_WasmValue(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_FieldType_FieldType_0(
        self,
        __first: *const FieldType,
        __last: *const FieldType,
        __result: *mut FieldType,
    ) -> __in_out_result_02b7 {
        __copy_trivial_impl_const_FieldType_FieldType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ValType_ValType_0(
        self,
        __first: *const ValType,
        __last: *const ValType,
        __result: *mut ValType,
    ) -> __in_out_result_const_ValType_ptr_ValType_ptr {
        __copy_trivial_impl_const_ValType_ValType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f64_f64_0(
        self,
        __first: *mut f64,
        __last: *mut f64,
        __result: *mut f64,
    ) -> __in_out_result_f64_ptr_f64_ptr {
        __copy_trivial_impl_f64_f64(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Edge_Edge_0(
        self,
        __first: *mut RegexpDFA_Edge,
        __last: *mut RegexpDFA_Edge,
        __result: *mut RegexpDFA_Edge,
    ) -> __in_out_result_Edge_ptr_Edge_ptr {
        __copy_trivial_impl_Edge_Edge(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr_0(
        self,
        __first: *mut *mut i32,
        __last: *mut *mut i32,
        __result: *mut *mut i32,
    ) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __copy_trivial_impl_i32_ptr_i32_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_IndexValue_IndexValue_0_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_co_2c607(
        self,
        __first: *mut SparseArray_i32_IndexValue,
        __last: *mut SparseArray_i32_IndexValue,
        __result: *mut SparseArray_i32_IndexValue,
    ) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
        __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_f4392(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_IndexValue_IndexValue_0_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_co_85952(
        self,
        __first: *mut SparseArray_Thread_ptr_IndexValue,
        __last: *mut SparseArray_Thread_ptr_IndexValue,
        __result: *mut SparseArray_Thread_ptr_IndexValue,
    ) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
        __Cr___copy_trivial_impl_IndexValue_IndexValue_IndexValue_ptr_IndexValue_ptr_IndexValue_ptr_58_4d2d3(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_MemoryRange_MemoryRange_0(
        self,
        __first: *mut MemoryRange,
        __last: *mut MemoryRange,
        __result: *mut MemoryRange,
    ) -> __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
        __copy_trivial_impl_MemoryRange_MemoryRange(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ef08(
        self,
        __first: *mut Handle_FixedArray,
        __last: *mut Handle_FixedArray,
        __result: *mut Handle_FixedArray,
    ) -> __in_out_result_a2c0 {
        __copy_trivial_impl_842d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_40af(
        self,
        __first: *const *mut HeapEntry,
        __last: *const *mut HeapEntry,
        __result: *mut *mut HeapEntry,
    ) -> __in_out_result_49a1 {
        __copy_trivial_impl_063f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_83afb(
        self,
        __first: *const *mut Node,
        __last: *const *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_const_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Symbol_ptr_Symbol_ptr_0_Symbol_ptr_ptr_Symbol_ptr_ptr_Symbol_ptr_ptr_co_421c7(
        self,
        __first: *const *mut Symbol,
        __last: *const *mut Symbol,
        __result: *mut *mut Symbol,
    ) -> __in_out_result_7536 {
        __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_GenericKind_GenericKind_0(
        self,
        __first: *mut GenericKind,
        __last: *mut GenericKind,
        __result: *mut GenericKind,
    ) -> __in_out_result_GenericKind_ptr_GenericKind_ptr {
        __copy_trivial_impl_GenericKind_GenericKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmOpcode_WasmOpcode_0(
        self,
        __first: *mut WasmOpcode,
        __last: *mut WasmOpcode,
        __result: *mut WasmOpcode,
    ) -> __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
        __copy_trivial_impl_WasmOpcode_WasmOpcode(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmValue_WasmValue_0(
        self,
        __first: *mut WasmValue,
        __last: *mut WasmValue,
        __result: *mut WasmValue,
    ) -> __in_out_result_WasmValue_ptr_WasmValue_ptr {
        __copy_trivial_impl_WasmValue_WasmValue(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_void_ptr_void_ptr_0(
        self,
        __first: *const *mut rt::c_void,
        __last: *const *mut rt::c_void,
        __result: *mut *mut rt::c_void,
    ) -> __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
        __copy_trivial_impl_const_void_ptr_void_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_8ee1(
    __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __result: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> __in_out_result_7992 {
    __copy_move_unwrap_iters___copy_impl_7912(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b868(
    __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __result: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> __in_out_result_5427 {
    __copy_move_unwrap_iters___copy_impl_796b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fd2d(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
    __copy_move_unwrap_iters___copy_impl_285f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_91cd(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> __in_out_result_6cf7 {
    __copy_move_unwrap_iters___copy_impl_467e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_bool_ptr_b7b7(
    __first: *const bool,
    __last: *const bool,
    __result: __bit_iterator_vector_bool_0,
) -> __in_out_result_const_bool_ptr_8c42 {
    __copy_move_unwrap_iters___copy_impl_a3c9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_421e(
    __first: *const i8,
    __last: *const i8,
    __result: back_insert_iterator_string,
) -> __in_out_result_const_i8_ptr_88eb {
    __copy_move_unwrap_iters___copy_impl_e5d8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_7c48(
    __first: *const i8,
    __last: *const i8,
    __result: *mut u16,
) -> __in_out_result_const_i8_ptr_u16_ptr {
    __copy_move_unwrap_iters___copy_impl_e6ca(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e2b7(
    __first: *const CustomSpaceIndex,
    __last: *const CustomSpaceIndex,
    __result: *mut CustomSpaceIndex,
) -> __in_out_result_72a0 {
    __copy_move_unwrap_iters___copy_impl_306e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9ee4(
    __first: *const ElementOfImplCorpusType,
    __last: *const ElementOfImplCorpusType,
    __result: *mut ElementOfImplCorpusType,
) -> __in_out_result_e5b9 {
    __copy_move_unwrap_iters___copy_impl_1831(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Edge_ptr_55f2(
    __first: *const RegexpDFA_Edge,
    __last: *const RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_const_Edge_ptr_Edge_ptr {
    __copy_move_unwrap_iters___copy_impl_3431(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d04e(
    __first: *const ASTNode,
    __last: *const ASTNode,
    __result: *mut ASTNode,
) -> __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
    __copy_move_unwrap_iters___copy_impl_25dd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i32_ptr_a0e9(
    __first: *const i32,
    __last: *const i32,
    __result: back_insert_iterator_vector_i32,
) -> __in_out_result_const_i32_ptr_679a {
    __copy_move_unwrap_iters___copy_impl_2f83(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i16_ptr_6ef3(
    __first: *const i16,
    __last: *const i16,
    __result: *mut i16,
) -> __in_out_result_const_i16_ptr_i16_ptr {
    __copy_move_unwrap_iters___copy_impl_2beb(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_const_i8_ptr_i8_ptr(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters___copy_impl_cd7d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4370(
    __first: *const array_f64_8,
    __last: *const array_f64_8,
    __result: *mut array_f64_8,
) -> __in_out_result_6d06 {
    __copy_move_unwrap_iters___copy_impl_969e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a37f(
    __first: *const array_f32_16,
    __last: *const array_f32_16,
    __result: *mut array_f32_16,
) -> __in_out_result_4b71 {
    __copy_move_unwrap_iters___copy_impl_ebf0(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ae4a(
    __first: *const array_f32_8,
    __last: *const array_f32_8,
    __result: *mut array_f32_8,
) -> __in_out_result_8d0b {
    __copy_move_unwrap_iters___copy_impl_4397(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1abd(
    __first: *const array_i32_4,
    __last: *const array_i32_4,
    __result: *mut array_i32_4,
) -> __in_out_result_1f3e {
    __copy_move_unwrap_iters___copy_impl_db34(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fc51(
    __first: *const array_i16_16,
    __last: *const array_i16_16,
    __result: *mut array_i16_16,
) -> __in_out_result_fcce {
    __copy_move_unwrap_iters___copy_impl_354e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b246(
    __first: *const array_i8_32,
    __last: *const array_i8_32,
    __result: *mut array_i8_32,
) -> __in_out_result_0bf5 {
    __copy_move_unwrap_iters___copy_impl_7f01(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a0a2(
    __first: *const array_u8_16,
    __last: *const array_u8_16,
    __result: *mut array_u8_16,
) -> __in_out_result_4582 {
    __copy_move_unwrap_iters___copy_impl_cea1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5585(
    __first: *const array_u8_32,
    __last: *const array_u8_32,
    __result: *mut array_u8_32,
) -> __in_out_result_f68b {
    __copy_move_unwrap_iters___copy_impl_bef6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_050a(
    __first: *const array_usize_12,
    __last: *const array_usize_12,
    __result: *mut array_usize_12,
) -> __in_out_result_6c64 {
    __copy_move_unwrap_iters___copy_impl_2e69(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_191e(
    __first: *const array_usize_4,
    __last: *const array_usize_4,
    __result: *mut array_usize_4,
) -> __in_out_result_34a4 {
    __copy_move_unwrap_iters___copy_impl_8242(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3f4d(
    __first: *const array_usize_8,
    __last: *const array_usize_8,
    __result: *mut array_usize_8,
) -> __in_out_result_4072 {
    __copy_move_unwrap_iters___copy_impl_758d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9d31(
    __first: *const array_u16_16,
    __last: *const array_u16_16,
    __result: *mut array_u16_16,
) -> __in_out_result_a4a7 {
    __copy_move_unwrap_iters___copy_impl_888d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_59d3(
    __first: *const variant_i8_ElementOfImplCorpusType,
    __last: *const variant_i8_ElementOfImplCorpusType,
    __result: *mut variant_i8_ElementOfImplCorpusType,
) -> __in_out_result_f846 {
    __copy_move_unwrap_iters___copy_impl_4195(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fb91(
    __first: *const variant_ElementOfImplCorpusType_i32,
    __last: *const variant_ElementOfImplCorpusType_i32,
    __result: *mut variant_ElementOfImplCorpusType_i32,
) -> __in_out_result_893a {
    __copy_move_unwrap_iters___copy_impl_e483(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c5b3(
    __first: *const variant_ElementOfImplCorpusType_u32,
    __last: *const variant_ElementOfImplCorpusType_u32,
    __result: *mut variant_ElementOfImplCorpusType_u32,
) -> __in_out_result_35ff {
    __copy_move_unwrap_iters___copy_impl_8f9c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_47c4(
    __first: *const variant_Flag_Flag,
    __last: *const variant_Flag_Flag,
    __result: *mut variant_Flag_Flag,
) -> __in_out_result_a310 {
    __copy_move_unwrap_iters___copy_impl_efbc(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_691d(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator_vector_u8,
) -> __in_out_result_const_u8_ptr_eb6d {
    __copy_move_unwrap_iters___copy_impl_c287(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u16_ptr_62d9(
    __first: *const u16,
    __last: *const u16,
    __result: back_insert_iterator_vector_u16,
) -> __in_out_result_const_u16_ptr_24af {
    __copy_move_unwrap_iters___copy_impl_271e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0f51(
    __first: *const DefaultExportKind,
    __last: *const DefaultExportKind,
    __result: *mut DefaultExportKind,
) -> __in_out_result_8975 {
    __copy_move_unwrap_iters___copy_impl_723c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0a09(
    __first: *const DriverActionKind,
    __last: *const DriverActionKind,
    __result: *mut DriverActionKind,
) -> __in_out_result_e924 {
    __copy_move_unwrap_iters___copy_impl_fc06(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a811(
    __first: *const EdgeKind,
    __last: *const EdgeKind,
    __result: *mut EdgeKind,
) -> __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
    __copy_move_unwrap_iters___copy_impl_bb77(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_OpKind_ptr_2526(
    __first: *const OpKind,
    __last: *const OpKind,
    __result: *mut OpKind,
) -> __in_out_result_const_OpKind_ptr_OpKind_ptr {
    __copy_move_unwrap_iters___copy_impl_2cc6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9b7f(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> __in_out_result_fe94 {
    __copy_move_unwrap_iters___copy_impl_31cc(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_888c(
    __first: *const ThenSettleKind,
    __last: *const ThenSettleKind,
    __result: *mut ThenSettleKind,
) -> __in_out_result_fa56 {
    __copy_move_unwrap_iters___copy_impl_a51a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e0dc(
    __first: *const WrapperKind,
    __last: *const WrapperKind,
    __result: *mut WrapperKind,
) -> __in_out_result_465d {
    __copy_move_unwrap_iters___copy_impl_32a1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a512(
    __first: *const Local_String_,
    __last: *const Local_String_,
    __result: *mut Local_String_,
) -> __in_out_result_ac6b {
    __copy_move_unwrap_iters___copy_impl_064d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Chunk_ptr_8cd6(
    __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __result: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> __in_out_result_const_Chunk_ptr_Chunk_ptr {
    __copy_move_unwrap_iters___copy_impl_84a5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_78b1(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_df58 {
    __copy_move_unwrap_iters___copy_impl_11ad(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2fed(
    __first: *const SharedFlag,
    __last: *const SharedFlag,
    __result: *mut SharedFlag,
) -> __in_out_result_328c {
    __copy_move_unwrap_iters___copy_impl_2988(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6873(
    __first: *const ScopeIterator_ScopeType,
    __last: *const ScopeIterator_ScopeType,
    __result: *mut ScopeIterator_ScopeType,
) -> __in_out_result_a15e {
    __copy_move_unwrap_iters___copy_impl_0602(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bec1(
    __first: *const InnerPointerResolutionTest_ObjectRequest,
    __last: *const InnerPointerResolutionTest_ObjectRequest,
    __result: *mut InnerPointerResolutionTest_ObjectRequest,
) -> __in_out_result_4500 {
    __copy_move_unwrap_iters___copy_impl_7d64(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8a47(
    __first: *const SnapshotScopeId,
    __last: *const SnapshotScopeId,
    __result: *mut SnapshotScopeId,
) -> __in_out_result_e94b {
    __copy_move_unwrap_iters___copy_impl_042b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9f2b(
    __first: *const FlagAndName,
    __last: *const FlagAndName,
    __result: *mut FlagAndName,
) -> __in_out_result_f073 {
    __copy_move_unwrap_iters___copy_impl_920a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4d9c(
    __first: *const Handle_JSArray,
    __last: *const Handle_JSArray,
    __result: *mut Handle_JSArray,
) -> __in_out_result_6c39 {
    __copy_move_unwrap_iters___copy_impl_b5c3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6952(
    __first: *const MicrotaskQueueTestConfig,
    __last: *const MicrotaskQueueTestConfig,
    __result: *mut MicrotaskQueueTestConfig,
) -> __in_out_result_c8ac {
    __copy_move_unwrap_iters___copy_impl_6c81(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6aeb(
    __first: *const NumberFormatSpan,
    __last: *const NumberFormatSpan,
    __result: *mut NumberFormatSpan,
) -> __in_out_result_401d {
    __copy_move_unwrap_iters___copy_impl_23d3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7c11(
    __first: *const Runtime_FunctionId,
    __last: *const Runtime_FunctionId,
    __result: *mut Runtime_FunctionId,
) -> __in_out_result_e997 {
    __copy_move_unwrap_iters___copy_impl_743e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0bd7(
    __first: *const Tagged_Object,
    __last: *const Tagged_Object,
    __result: *mut Tagged_Object,
) -> __in_out_result_5a49 {
    __copy_move_unwrap_iters___copy_impl_e922(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bae3(
    __first: *const ParameterType,
    __last: *const ParameterType,
    __result: *mut ParameterType,
) -> __in_out_result_99c4 {
    __copy_move_unwrap_iters___copy_impl_a159(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2e9b(
    __first: *const AllocatedOperand,
    __last: *const AllocatedOperand,
    __result: *mut AllocatedOperand,
) -> __in_out_result_ff7a {
    __copy_move_unwrap_iters___copy_impl_2313(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_15c5(
    __first: *const ConstantOperand,
    __last: *const ConstantOperand,
    __result: *mut ConstantOperand,
) -> __in_out_result_0b8e {
    __copy_move_unwrap_iters___copy_impl_f66e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_db43(
    __first: *const ElementAccess,
    __last: *const ElementAccess,
    __result: *mut ElementAccess,
) -> __in_out_result_4ac1 {
    __copy_move_unwrap_iters___copy_impl_98d7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2522(
    __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __result: *mut InstructionOperand,
) -> __in_out_result_edad {
    __copy_move_unwrap_iters___copy_impl_fa6c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_368b(
    __first: *const WriteBarrierKind,
    __last: *const WriteBarrierKind,
    __result: *mut WriteBarrierKind,
) -> __in_out_result_5315 {
    __copy_move_unwrap_iters___copy_impl_9fae(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d7e9(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
    __result: *mut SharedOperator,
) -> __in_out_result_bda8 {
    __copy_move_unwrap_iters___copy_impl_f0f1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a397(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __result: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> __in_out_result_b9c2 {
    __copy_move_unwrap_iters___copy_impl_45e9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a25b(
    __first: *const PureOperator,
    __last: *const PureOperator,
    __result: *mut PureOperator,
) -> __in_out_result_f072 {
    __copy_move_unwrap_iters___copy_impl_1d43(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9cbd(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
    __result: *mut BinaryOperation,
) -> __in_out_result_a520 {
    __copy_move_unwrap_iters___copy_impl_9698(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_19c5(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
    __result: *mut LoadWithToInt64Extension,
) -> __in_out_result_e6df {
    __copy_move_unwrap_iters___copy_impl_3770(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c7be(
    __first: *const MachInst2,
    __last: *const MachInst2,
    __result: *mut MachInst2,
) -> __in_out_result_eae7 {
    __copy_move_unwrap_iters___copy_impl_5e5e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d3b1(
    __first: *const MemoryAccess,
    __last: *const MemoryAccess,
    __result: *mut MemoryAccess,
) -> __in_out_result_dd3a {
    __copy_move_unwrap_iters___copy_impl_d24d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4028(
    __first: *const AddOrSub128,
    __last: *const AddOrSub128,
    __result: *mut AddOrSub128,
) -> __in_out_result_49e1 {
    __copy_move_unwrap_iters___copy_impl_c004(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_18cb(
    __first: *const ArchShuffle,
    __last: *const ArchShuffle,
    __result: *mut ArchShuffle,
) -> __in_out_result_036f {
    __copy_move_unwrap_iters___copy_impl_4f19(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c44b(
    __first: *const BoundedLoop,
    __last: *const BoundedLoop,
    __result: *mut BoundedLoop,
) -> __in_out_result_b4cf {
    __copy_move_unwrap_iters___copy_impl_3546(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d822(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
    __result: *mut BoundedPartialLoop,
) -> __in_out_result_ed58 {
    __copy_move_unwrap_iters___copy_impl_d18b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3a70(
    __first: *const Float32Type,
    __last: *const Float32Type,
    __result: *mut Float32Type,
) -> __in_out_result_29a2 {
    __copy_move_unwrap_iters___copy_impl_3b55(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bb0a(
    __first: *const Float64Type,
    __last: *const Float64Type,
    __result: *mut Float64Type,
) -> __in_out_result_ab2f {
    __copy_move_unwrap_iters___copy_impl_b11e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d0fc(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
    __result: *mut OverflowBinopOp,
) -> __in_out_result_9556 {
    __copy_move_unwrap_iters___copy_impl_01bd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_676c(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
    __result: *mut ShuffleWithZeroInput,
) -> __in_out_result_df13 {
    __copy_move_unwrap_iters___copy_impl_b568(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_712f(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
    __result: *mut SwizzleConstants,
) -> __in_out_result_e4de {
    __copy_move_unwrap_iters___copy_impl_22f1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4f1c(
    __first: *const Word32Type,
    __last: *const Word32Type,
    __result: *mut Word32Type,
) -> __in_out_result_ad2c {
    __copy_move_unwrap_iters___copy_impl_1cd8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d921(
    __first: *const Word64Type,
    __last: *const Word64Type,
    __result: *mut Word64Type,
) -> __in_out_result_296c {
    __copy_move_unwrap_iters___copy_impl_cf92(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Flag_ptr_dc0e(
    __first: *const Flag,
    __last: *const Flag,
    __result: *mut Flag,
) -> __in_out_result_const_Flag_ptr_Flag_ptr {
    __copy_move_unwrap_iters___copy_impl_9e34(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dd01(
    __first: *const AddressType,
    __last: *const AddressType,
    __result: *mut AddressType,
) -> __in_out_result_62fd {
    __copy_move_unwrap_iters___copy_impl_eca3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1d7a(
    __first: *const CompileType,
    __last: *const CompileType,
    __result: *mut CompileType,
) -> __in_out_result_ce04 {
    __copy_move_unwrap_iters___copy_impl_648a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Value_ptr_4164(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> __in_out_result_const_Value_ptr_Value_ptr {
    __copy_move_unwrap_iters___copy_impl_6fee(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e159(
    __first: *const FuzzExtMulPairwiseTree,
    __last: *const FuzzExtMulPairwiseTree,
    __result: *mut FuzzExtMulPairwiseTree,
) -> __in_out_result_ac40 {
    __copy_move_unwrap_iters___copy_impl_fa57(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_162e(
    __first: *const GenericKind,
    __last: *const GenericKind,
    __result: *mut GenericKind,
) -> __in_out_result_6c1c {
    __copy_move_unwrap_iters___copy_impl_c89f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7dbc(
    __first: *const Nullability,
    __last: *const Nullability,
    __result: *mut Nullability,
) -> __in_out_result_b4c0 {
    __copy_move_unwrap_iters___copy_impl_12e0(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7057(
    __first: *const TrapHandlerStyle,
    __last: *const TrapHandlerStyle,
    __result: *mut TrapHandlerStyle,
) -> __in_out_result_f77f {
    __copy_move_unwrap_iters___copy_impl_b73e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_08e7(
    __first: *const WasmCodeRange,
    __last: *const WasmCodeRange,
    __result: *mut WasmCodeRange,
) -> __in_out_result_1be3 {
    __copy_move_unwrap_iters___copy_impl_5975(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2230(
    __first: *const WasmOpcode,
    __last: *const WasmOpcode,
    __result: *mut WasmOpcode,
) -> __in_out_result_d1f6 {
    __copy_move_unwrap_iters___copy_impl_14bd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5436(
    __first: *const WasmValue,
    __last: *const WasmValue,
    __result: *mut WasmValue,
) -> __in_out_result_f40b {
    __copy_move_unwrap_iters___copy_impl_ba6b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3846(
    __first: *const FieldType,
    __last: *const FieldType,
    __result: *mut FieldType,
) -> __in_out_result_02b7 {
    __copy_move_unwrap_iters___copy_impl_4ec3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8039(
    __first: *const ValType,
    __last: *const ValType,
    __result: *mut ValType,
) -> __in_out_result_const_ValType_ptr_ValType_ptr {
    __copy_move_unwrap_iters___copy_impl_5819(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f64_ptr_f64_ptr_f64_ptr(
    __first: *mut f64,
    __last: *mut f64,
    __result: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    __copy_move_unwrap_iters___copy_impl_1a10(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Edge_ptr_Edge_ptr_Edge_ptr(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    __copy_move_unwrap_iters___copy_impl_bc73(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_i32_ptr_ptr_c314(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_0e17(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_IndexValue_ptr_b05d(
    __first: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __result: *mut SparseArray_i32_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
    __copy_move_unwrap_iters___copy_impl_7c10(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_IndexValue_ptr_3297(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __last: *mut SparseArray_Thread_ptr_IndexValue,
    __result: *mut SparseArray_Thread_ptr_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
    __copy_move_unwrap_iters___copy_impl_b01a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d4a6(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
    __result: __bit_iterator_vector_bool_0,
) -> __in_out_result_9b43 {
    __copy_move_unwrap_iters___copy_impl_930c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fcdc(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: __wrap_iter_i8_ptr,
) -> __in_out_result_b639 {
    __copy_move_unwrap_iters___copy_impl_5c10(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e32d(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __last: __wrap_iter_const_CopyableAny_ptr,
    __result: *mut CopyableAny,
) -> __in_out_result_47f3 {
    __copy_move_unwrap_iters___copy_impl_9e70(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_85d3(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
    __result: *mut DictionaryEntry_string,
) -> __in_out_result_52a0 {
    __copy_move_unwrap_iters___copy_impl_94f9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a6ed(
    __first: __wrap_iter_761e,
    __last: __wrap_iter_761e,
    __result: *mut DictionaryEntry_vector_i32,
) -> __in_out_result_f9dd {
    __copy_move_unwrap_iters___copy_impl_9eff(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_db15(
    __first: __wrap_iter_37a1,
    __last: __wrap_iter_37a1,
    __result: *mut DictionaryEntry_vector_u8,
) -> __in_out_result_2c3e {
    __copy_move_unwrap_iters___copy_impl_4066(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1a3d(
    __first: __wrap_iter_85cb,
    __last: __wrap_iter_85cb,
    __result: *mut DictionaryEntry_vector_u16,
) -> __in_out_result_a911 {
    __copy_move_unwrap_iters___copy_impl_8618(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_525d(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __result: *mut i32,
) -> __in_out_result_e89a {
    __copy_move_unwrap_iters___copy_impl_1e68(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_54d7(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __result: __wrap_iter_i32_ptr,
) -> __in_out_result_720e {
    __copy_move_unwrap_iters___copy_impl_3470(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2d9a(
    __first: __wrap_iter_const_i16_ptr,
    __last: __wrap_iter_const_i16_ptr,
    __result: *mut i16,
) -> __in_out_result_b103 {
    __copy_move_unwrap_iters___copy_impl_32f5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9411(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __result: __Cr___wrap_iter_u16_ptr_d44c5,
) -> __in_out_result_ac58 {
    __copy_move_unwrap_iters___copy_impl_ec90(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7f7c(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __result: *mut u16,
) -> __in_out_result_3bab {
    __copy_move_unwrap_iters___copy_impl_be0a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6d41(
    __first: __wrap_iter_const_FieldType_ptr,
    __last: __wrap_iter_const_FieldType_ptr,
    __result: *mut FieldType,
) -> __in_out_result_48cd {
    __copy_move_unwrap_iters___copy_impl_2684(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_cce6(
    __first: __wrap_iter_const_ValType_ptr,
    __last: __wrap_iter_const_ValType_ptr,
    __result: *mut ValType,
) -> __in_out_result_33ea {
    __copy_move_unwrap_iters___copy_impl_22f4(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b623(
    __first: __wrap_iter_Edge_ptr,
    __last: __wrap_iter_Edge_ptr,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result___wrap_iter_Edge_ptr_Edge_ptr {
    __copy_move_unwrap_iters___copy_impl_a853(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_694b(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __result: *mut i32,
) -> __in_out_result___wrap_iter_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters___copy_impl_7e46(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9855(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_710b {
    __copy_move_unwrap_iters___copy_impl_c6b5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_44a8(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __last: __wrap_iter_Handle_FixedArray_ptr,
    __result: *mut Handle_FixedArray,
) -> __in_out_result_1f23 {
    __copy_move_unwrap_iters___copy_impl_0b03(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_MemoryRange_ptr_12ef(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: *mut MemoryRange,
) -> __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
    __copy_move_unwrap_iters___copy_impl_d37c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0e3c(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    __copy_move_unwrap_iters___copy_impl_5622(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ac07(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    __copy_move_unwrap_iters___copy_impl_5518(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_217d(
    __first: *const *mut HeapEntry,
    __last: *const *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> __in_out_result_49a1 {
    __copy_move_unwrap_iters___copy_impl_d390(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_83d7(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_379b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f4a6(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> __in_out_result_7536 {
    __copy_move_unwrap_iters___copy_impl_ead3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_GenericKind_ptr_a527(
    __first: *mut GenericKind,
    __last: *mut GenericKind,
    __result: *mut GenericKind,
) -> __in_out_result_GenericKind_ptr_GenericKind_ptr {
    __copy_move_unwrap_iters___copy_impl_f767(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_WasmOpcode_ptr_33fd(
    __first: *mut WasmOpcode,
    __last: *mut WasmOpcode,
    __result: *mut WasmOpcode,
) -> __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
    __copy_move_unwrap_iters___copy_impl_80bc(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_WasmValue_ptr_d206(
    __first: *mut WasmValue,
    __last: *mut WasmValue,
    __result: *mut WasmValue,
) -> __in_out_result_WasmValue_ptr_WasmValue_ptr {
    __copy_move_unwrap_iters___copy_impl_5840(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1108(
    __first: *const *mut rt::c_void,
    __last: *const *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_5b53(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_a7e4(
    __first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __last: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    __result: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
) -> *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
    __copy_8ee1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0862(
    __first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __last: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    __result: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    __copy_b868(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_OldLimit_ptr_OldLimit_ptr(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
    __copy_fd2d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_bd1e(
    __first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __last: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    __result: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
) -> *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
    __copy_91cd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_dcd2(
    __first: *const i8,
    __last: *const i8,
    __result: back_insert_iterator_string,
) -> back_insert_iterator_string {
    __copy_const_i8_ptr_421e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_u16_ptr(__first: *const i8, __last: *const i8, __result: *mut u16) -> *mut u16 {
    __copy_const_i8_ptr_7c48(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5de9(
    __first: *const CustomSpaceIndex,
    __last: *const CustomSpaceIndex,
    __result: *mut CustomSpaceIndex,
) -> *mut CustomSpaceIndex {
    __copy_e2b7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_036d(
    __first: *const ElementOfImplCorpusType,
    __last: *const ElementOfImplCorpusType,
    __result: *mut ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    __copy_9ee4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Edge_ptr_Edge_ptr(
    __first: *const RegexpDFA_Edge,
    __last: *const RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __copy_const_Edge_ptr_55f2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i32_ptr_db37(
    __first: *const i32,
    __last: *const i32,
    __result: back_insert_iterator_vector_i32,
) -> back_insert_iterator_vector_i32 {
    __copy_const_i32_ptr_a0e9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i16_ptr_i16_ptr(__first: *const i16, __last: *const i16, __result: *mut i16) -> *mut i16 {
    __copy_const_i16_ptr_6ef3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_i8_ptr(__first: *const i8, __last: *const i8, __result: *mut i8) -> *mut i8 {
    __copy_const_i8_ptr_const_i8_ptr_i8_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_e535(
    __first: *const array_f64_8,
    __last: *const array_f64_8,
    __result: *mut array_f64_8,
) -> *mut array_f64_8 {
    __copy_4370(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_561e(
    __first: *const array_f32_16,
    __last: *const array_f32_16,
    __result: *mut array_f32_16,
) -> *mut array_f32_16 {
    __copy_a37f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3f23(
    __first: *const array_f32_8,
    __last: *const array_f32_8,
    __result: *mut array_f32_8,
) -> *mut array_f32_8 {
    __copy_ae4a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_85ce(
    __first: *const array_i32_4,
    __last: *const array_i32_4,
    __result: *mut array_i32_4,
) -> *mut array_i32_4 {
    __copy_1abd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ea83(
    __first: *const array_i16_16,
    __last: *const array_i16_16,
    __result: *mut array_i16_16,
) -> *mut array_i16_16 {
    __copy_fc51(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_2e1d(
    __first: *const array_i8_32,
    __last: *const array_i8_32,
    __result: *mut array_i8_32,
) -> *mut array_i8_32 {
    __copy_b246(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_2f0d(
    __first: *const array_u8_16,
    __last: *const array_u8_16,
    __result: *mut array_u8_16,
) -> *mut array_u8_16 {
    __copy_a0a2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_9d8a(
    __first: *const array_u8_32,
    __last: *const array_u8_32,
    __result: *mut array_u8_32,
) -> *mut array_u8_32 {
    __copy_5585(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_af47(
    __first: *const array_usize_12,
    __last: *const array_usize_12,
    __result: *mut array_usize_12,
) -> *mut array_usize_12 {
    __copy_050a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0487(
    __first: *const array_usize_4,
    __last: *const array_usize_4,
    __result: *mut array_usize_4,
) -> *mut array_usize_4 {
    __copy_191e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_bf8e(
    __first: *const array_usize_8,
    __last: *const array_usize_8,
    __result: *mut array_usize_8,
) -> *mut array_usize_8 {
    __copy_3f4d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_a825(
    __first: *const array_u16_16,
    __last: *const array_u16_16,
    __result: *mut array_u16_16,
) -> *mut array_u16_16 {
    __copy_9d31(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8ec7(
    __first: *const variant_i8_ElementOfImplCorpusType,
    __last: *const variant_i8_ElementOfImplCorpusType,
    __result: *mut variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    __copy_59d3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_22ea(
    __first: *const variant_ElementOfImplCorpusType_i32,
    __last: *const variant_ElementOfImplCorpusType_i32,
    __result: *mut variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    __copy_fb91(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6bbf(
    __first: *const variant_ElementOfImplCorpusType_u32,
    __last: *const variant_ElementOfImplCorpusType_u32,
    __result: *mut variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    __copy_c5b3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_30a4(
    __first: *const variant_Flag_Flag,
    __last: *const variant_Flag_Flag,
    __result: *mut variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    __copy_47c4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u8_ptr_8c4c(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator_vector_u8,
) -> back_insert_iterator_vector_u8 {
    __copy_const_u8_ptr_691d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u16_ptr_15a5(
    __first: *const u16,
    __last: *const u16,
    __result: back_insert_iterator_vector_u16,
) -> back_insert_iterator_vector_u16 {
    __copy_const_u16_ptr_62d9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_75f0(
    __first: *const DefaultExportKind,
    __last: *const DefaultExportKind,
    __result: *mut DefaultExportKind,
) -> *mut DefaultExportKind {
    __copy_0f51(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_17bc(
    __first: *const DriverActionKind,
    __last: *const DriverActionKind,
    __result: *mut DriverActionKind,
) -> *mut DriverActionKind {
    __copy_0a09(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_EdgeKind_ptr_EdgeKind_ptr(
    __first: *const EdgeKind,
    __last: *const EdgeKind,
    __result: *mut EdgeKind,
) -> *mut EdgeKind {
    __copy_a811(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_OpKind_ptr_OpKind_ptr(
    __first: *const OpKind,
    __last: *const OpKind,
    __result: *mut OpKind,
) -> *mut OpKind {
    __copy_const_OpKind_ptr_2526(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f76d(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    __copy_9b7f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_da7f(
    __first: *const ThenSettleKind,
    __last: *const ThenSettleKind,
    __result: *mut ThenSettleKind,
) -> *mut ThenSettleKind {
    __copy_888c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ed5b(
    __first: *const WrapperKind,
    __last: *const WrapperKind,
    __result: *mut WrapperKind,
) -> *mut WrapperKind {
    __copy_e0dc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_084a(
    __first: *const Local_String_,
    __last: *const Local_String_,
    __result: *mut Local_String_,
) -> *mut Local_String_ {
    __copy_a512(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Chunk_ptr_Chunk_ptr(
    __first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __last: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    __result: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
    __copy_const_Chunk_ptr_8cd6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_aa30(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_78b1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5eda(
    __first: *const SharedFlag,
    __last: *const SharedFlag,
    __result: *mut SharedFlag,
) -> *mut SharedFlag {
    __copy_2fed(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5296(
    __first: *const ScopeIterator_ScopeType,
    __last: *const ScopeIterator_ScopeType,
    __result: *mut ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    __copy_6873(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_db8a(
    __first: *const InnerPointerResolutionTest_ObjectRequest,
    __last: *const InnerPointerResolutionTest_ObjectRequest,
    __result: *mut InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    __copy_bec1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3b06(
    __first: *const SnapshotScopeId,
    __last: *const SnapshotScopeId,
    __result: *mut SnapshotScopeId,
) -> *mut SnapshotScopeId {
    __copy_8a47(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c4c5(
    __first: *const FlagAndName,
    __last: *const FlagAndName,
    __result: *mut FlagAndName,
) -> *mut FlagAndName {
    __copy_9f2b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d396(
    __first: *const Handle_JSArray,
    __last: *const Handle_JSArray,
    __result: *mut Handle_JSArray,
) -> *mut Handle_JSArray {
    __copy_4d9c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ecca(
    __first: *const MicrotaskQueueTestConfig,
    __last: *const MicrotaskQueueTestConfig,
    __result: *mut MicrotaskQueueTestConfig,
) -> *mut MicrotaskQueueTestConfig {
    __copy_6952(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ff1a(
    __first: *const NumberFormatSpan,
    __last: *const NumberFormatSpan,
    __result: *mut NumberFormatSpan,
) -> *mut NumberFormatSpan {
    __copy_6aeb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_a8cb(
    __first: *const Runtime_FunctionId,
    __last: *const Runtime_FunctionId,
    __result: *mut Runtime_FunctionId,
) -> *mut Runtime_FunctionId {
    __copy_7c11(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0e5f(
    __first: *const Tagged_Object,
    __last: *const Tagged_Object,
    __result: *mut Tagged_Object,
) -> *mut Tagged_Object {
    __copy_0bd7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4229(
    __first: *const ParameterType,
    __last: *const ParameterType,
    __result: *mut ParameterType,
) -> *mut ParameterType {
    __copy_bae3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_baad(
    __first: *const AllocatedOperand,
    __last: *const AllocatedOperand,
    __result: *mut AllocatedOperand,
) -> *mut AllocatedOperand {
    __copy_2e9b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ee3e(
    __first: *const ConstantOperand,
    __last: *const ConstantOperand,
    __result: *mut ConstantOperand,
) -> *mut ConstantOperand {
    __copy_15c5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_00bf(
    __first: *const ElementAccess,
    __last: *const ElementAccess,
    __result: *mut ElementAccess,
) -> *mut ElementAccess {
    __copy_db43(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1334(
    __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __result: *mut InstructionOperand,
) -> *mut InstructionOperand {
    __copy_2522(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d5fa(
    __first: *const WriteBarrierKind,
    __last: *const WriteBarrierKind,
    __result: *mut WriteBarrierKind,
) -> *mut WriteBarrierKind {
    __copy_368b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d5f8(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
    __result: *mut SharedOperator,
) -> *mut SharedOperator {
    __copy_d7e9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_df02(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __result: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
    __copy_a397(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6d6f(
    __first: *const PureOperator,
    __last: *const PureOperator,
    __result: *mut PureOperator,
) -> *mut PureOperator {
    __copy_a25b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_50ae(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
    __result: *mut BinaryOperation,
) -> *mut BinaryOperation {
    __copy_9cbd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d11c(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
    __result: *mut LoadWithToInt64Extension,
) -> *mut LoadWithToInt64Extension {
    __copy_19c5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f605(
    __first: *const MachInst2,
    __last: *const MachInst2,
    __result: *mut MachInst2,
) -> *mut MachInst2 {
    __copy_c7be(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4a83(
    __first: *const MemoryAccess,
    __last: *const MemoryAccess,
    __result: *mut MemoryAccess,
) -> *mut MemoryAccess {
    __copy_d3b1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_b54a(
    __first: *const AddOrSub128,
    __last: *const AddOrSub128,
    __result: *mut AddOrSub128,
) -> *mut AddOrSub128 {
    __copy_4028(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1e45(
    __first: *const ArchShuffle,
    __last: *const ArchShuffle,
    __result: *mut ArchShuffle,
) -> *mut ArchShuffle {
    __copy_18cb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_364d(
    __first: *const BoundedLoop,
    __last: *const BoundedLoop,
    __result: *mut BoundedLoop,
) -> *mut BoundedLoop {
    __copy_c44b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_56be(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
    __result: *mut BoundedPartialLoop,
) -> *mut BoundedPartialLoop {
    __copy_d822(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_dfd7(
    __first: *const Float32Type,
    __last: *const Float32Type,
    __result: *mut Float32Type,
) -> *mut Float32Type {
    __copy_3a70(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5c25(
    __first: *const Float64Type,
    __last: *const Float64Type,
    __result: *mut Float64Type,
) -> *mut Float64Type {
    __copy_bb0a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_91b5(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
    __result: *mut OverflowBinopOp,
) -> *mut OverflowBinopOp {
    __copy_d0fc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_81a8(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
    __result: *mut ShuffleWithZeroInput,
) -> *mut ShuffleWithZeroInput {
    __copy_676c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d6ea(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
    __result: *mut SwizzleConstants,
) -> *mut SwizzleConstants {
    __copy_712f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4d46(
    __first: *const Word32Type,
    __last: *const Word32Type,
    __result: *mut Word32Type,
) -> *mut Word32Type {
    __copy_4f1c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_2e30(
    __first: *const Word64Type,
    __last: *const Word64Type,
    __result: *mut Word64Type,
) -> *mut Word64Type {
    __copy_d921(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Flag_ptr_Flag_ptr(
    __first: *const Flag,
    __last: *const Flag,
    __result: *mut Flag,
) -> *mut Flag {
    __copy_const_Flag_ptr_dc0e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f802(
    __first: *const AddressType,
    __last: *const AddressType,
    __result: *mut AddressType,
) -> *mut AddressType {
    __copy_dd01(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5858(
    __first: *const CompileType,
    __last: *const CompileType,
    __result: *mut CompileType,
) -> *mut CompileType {
    __copy_1d7a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Value_ptr_Value_ptr(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __copy_const_Value_ptr_4164(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8e86(
    __first: *const FuzzExtMulPairwiseTree,
    __last: *const FuzzExtMulPairwiseTree,
    __result: *mut FuzzExtMulPairwiseTree,
) -> *mut FuzzExtMulPairwiseTree {
    __copy_e159(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d3b4(
    __first: *const GenericKind,
    __last: *const GenericKind,
    __result: *mut GenericKind,
) -> *mut GenericKind {
    __copy_162e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8db2(
    __first: *const Nullability,
    __last: *const Nullability,
    __result: *mut Nullability,
) -> *mut Nullability {
    __copy_7dbc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ab4d(
    __first: *const TrapHandlerStyle,
    __last: *const TrapHandlerStyle,
    __result: *mut TrapHandlerStyle,
) -> *mut TrapHandlerStyle {
    __copy_7057(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_761b(
    __first: *const WasmCodeRange,
    __last: *const WasmCodeRange,
    __result: *mut WasmCodeRange,
) -> *mut WasmCodeRange {
    __copy_08e7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_a5af(
    __first: *const WasmOpcode,
    __last: *const WasmOpcode,
    __result: *mut WasmOpcode,
) -> *mut WasmOpcode {
    __copy_2230(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3843(
    __first: *const WasmValue,
    __last: *const WasmValue,
    __result: *mut WasmValue,
) -> *mut WasmValue {
    __copy_5436(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_e1bf(
    __first: *const FieldType,
    __last: *const FieldType,
    __result: *mut FieldType,
) -> *mut FieldType {
    __copy_3846(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_ValType_ptr_ValType_ptr(
    __first: *const ValType,
    __last: *const ValType,
    __result: *mut ValType,
) -> *mut ValType {
    __copy_8039(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f64_ptr_f64_ptr(__first: *mut f64, __last: *mut f64, __result: *mut f64) -> *mut f64 {
    __copy_f64_ptr_f64_ptr_f64_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_Edge_ptr_Edge_ptr(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __copy_Edge_ptr_Edge_ptr_Edge_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_i32_ptr_ptr_i32_ptr_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> *mut *mut i32 {
    __copy_i32_ptr_ptr_c314(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_const_i8_ptr_i8_ptr(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: *mut i8,
) -> *mut i8 {
    __copy_b39d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ff33(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: __wrap_iter_i8_ptr,
) -> __wrap_iter_i8_ptr {
    __copy_fcdc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d00b(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __result: __wrap_iter_i32_ptr,
) -> __wrap_iter_i32_ptr {
    __copy_54d7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_const_u8_ptr_u8_ptr(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __result: *mut u8,
) -> *mut u8 {
    __copy_7b0a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c19c(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __result: __Cr___wrap_iter_u16_ptr_d44c5,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    __copy_9411(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_i32_ptr_i32_ptr(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __result: *mut i32,
) -> *mut i32 {
    __copy_694b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_50be(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __result: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    __copy_50e9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_u8_ptr_u8_ptr(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __result: *mut u8,
) -> *mut u8 {
    __copy_92fd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_27d7(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_9855(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_MemoryRange_ptr_MemoryRange_ptr(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: *mut MemoryRange,
) -> *mut MemoryRange {
    __copy_MemoryRange_ptr_12ef(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1018(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_0e3c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3207(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    __copy_ac07(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_9e33(
    __first: *const *mut HeapEntry,
    __last: *const *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    __copy_217d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Node_ptr_ptr_Node_ptr_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_83d7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5c0c(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> *mut *mut Symbol {
    __copy_f4a6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_GenericKind_ptr_GenericKind_ptr(
    __first: *mut GenericKind,
    __last: *mut GenericKind,
    __result: *mut GenericKind,
) -> *mut GenericKind {
    __copy_GenericKind_ptr_a527(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_WasmOpcode_ptr_WasmOpcode_ptr(
    __first: *mut WasmOpcode,
    __last: *mut WasmOpcode,
    __result: *mut WasmOpcode,
) -> *mut WasmOpcode {
    __copy_WasmOpcode_ptr_33fd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_WasmValue_ptr_WasmValue_ptr(
    __first: *mut WasmValue,
    __last: *mut WasmValue,
    __result: *mut WasmValue,
) -> *mut WasmValue {
    __copy_WasmValue_ptr_d206(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_void_ptr_ptr_void_ptr_ptr(
    __first: *const *mut rt::c_void,
    __last: *const *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    __copy_1108(__first, __last, __result).__out_
}
