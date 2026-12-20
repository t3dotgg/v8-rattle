// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::include::v8_unwinder::MemoryRange;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_ValueType_ptr;
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_Node_ptr_cf3d, __tree_const_iterator_ff28, op_ne___tree_const_iterator_Node_ptr_cf3d_ref,
    op_ne___tree_const_iterator_ff28_ref,
};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__bit_reference::{__bit_iterator_vector_bool_1, op_sub};
use crate::test_::unittests::copies::lib::__iterator::move_iterator::{
    __Cr_move_iterator_SnapshotData_ptr_ptr_360d7, __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
    __Cr_move_iterator_SnapshotData_ptr_ptr_80491, move_iterator_2a0b, move_iterator_DriverActionSpec_ptr,
    move_iterator_EdgeSpec_ptr, move_iterator_FieldType_ptr, move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
    move_iterator_FuzzBinopOp_ptr, move_iterator_FuzzTest_ptr_ptr, move_iterator_Input_ptr_ptr,
    move_iterator_Instruction_ptr_ptr_ptr, move_iterator_Module_ptr, move_iterator_RecursionGroup_ptr,
    move_iterator_SourceModuleSpec_ptr, move_iterator_State_ptr_ptr_ptr, move_iterator_StmtSpec_ptr,
    move_iterator_SubType_ptr, move_iterator_SyntheticModuleKind_ptr, move_iterator_Thread_ptr_ptr,
    move_iterator_ValType_ptr, move_iterator_Value_ptr, move_iterator_WalkState_Frag_ptr_ptr,
    move_iterator_WalkState_Info_ptr_ptr_ptr, move_iterator_WalkState_Regexp_ptr_ptr_ptr,
    move_iterator_WalkState_bool_ptr_ptr, move_iterator_WalkState_i32_ptr_ptr, move_iterator_ba83, move_iterator_bfe2,
    move_iterator_u16_ptr, move_iterator_u8_ptr, op_sub_0ca9, op_sub_16d0, op_sub_1ba6, op_sub_5c67, op_sub_6384,
    op_sub_6a4d, op_sub_71fd, op_sub_8194, op_sub_8ae8, op_sub_8c3e, op_sub_9c04, op_sub_9fb9,
    op_sub_EdgeSpec_ptr_EdgeSpec_ptr, op_sub_FieldType_ptr_FieldType_ptr, op_sub_FuzzBinopOp_ptr_FuzzBinopOp_ptr,
    op_sub_FuzzTest_ptr_ptr_c13c, op_sub_Input_ptr_ptr_Input_ptr_ptr, op_sub_Module_ptr_Module_ptr,
    op_sub_StmtSpec_ptr_StmtSpec_ptr, op_sub_SubType_ptr_SubType_ptr, op_sub_Thread_ptr_ptr_Thread_ptr_ptr,
    op_sub_ValType_ptr_ValType_ptr, op_sub_Value_ptr_Value_ptr, op_sub_af07, op_sub_b3a2, op_sub_b61f, op_sub_e8b3,
    op_sub_e8ce, op_sub_ee6b, op_sub_u16_ptr_u16_ptr, op_sub_u8_ptr_u8_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr,
    __wrap_iter_GenericKind_ptr, __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_NonTrivial_i32_ptr,
    __wrap_iter_WasmOpcode_ptr, __wrap_iter_WasmValue_ptr, __wrap_iter_const_AddressType_ptr,
    __wrap_iter_const_AllocatedOperand_ptr, __wrap_iter_const_CompileType_ptr, __wrap_iter_const_CopyableAny_ptr,
    __wrap_iter_const_DictionaryEntry_string_ptr, __wrap_iter_const_FieldType_ptr, __wrap_iter_const_FlagAndName_ptr,
    __wrap_iter_const_FunctionId_ptr, __wrap_iter_const_MachineType_ptr, __wrap_iter_const_SharedFlag_ptr,
    __wrap_iter_const_StateTransition_ptr, __wrap_iter_const_TrapHandlerStyle_ptr, __wrap_iter_const_ValType_ptr,
    __wrap_iter_const_WriteBarrierKind_ptr, __wrap_iter_const_i16_ptr, __wrap_iter_const_path_ptr, __wrap_iter_fb81,
    __wrap_iter_pair_usize_i32_ptr, __wrap_iter_raw_view_ptr, op_sub_1184, op_sub_334f, op_sub_Edge_ptr,
    op_sub_GenericKind_ptr, op_sub_Handle_FixedArray_ptr, op_sub_NonTrivial_i32_ptr, op_sub_WasmOpcode_ptr,
    op_sub_WasmValue_ptr, op_sub_b8c7, op_sub_c0a4, op_sub_const_AddressType_ptr, op_sub_const_AllocatedOperand_ptr,
    op_sub_const_CompileType_ptr, op_sub_const_CopyableAny_ptr, op_sub_const_DictionaryEntry_string_ptr,
    op_sub_const_FieldType_ptr, op_sub_const_FlagAndName_ptr, op_sub_const_FunctionId_ptr,
    op_sub_const_MachineType_ptr, op_sub_const_SharedFlag_ptr, op_sub_const_StateTransition_ptr,
    op_sub_const_TrapHandlerStyle_ptr, op_sub_const_ValType_ptr, op_sub_const_ValueType_ptr,
    op_sub_const_WriteBarrierKind_ptr, op_sub_const_i16_ptr, op_sub_const_path_ptr, op_sub_d0fb,
    op_sub_pair_usize_i32_ptr, op_sub_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_const_UseCounterFeature_i32;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_13617, container_internal_op_ne_iterator_ref_iterator_ref_2b836,
    container_internal_op_ne_iterator_ref_iterator_ref_8989f, container_internal_op_ne_iterator_ref_iterator_ref_89a4f,
    container_internal_op_ne_iterator_ref_iterator_ref_93539, container_internal_op_ne_iterator_ref_iterator_ref_9c171,
    container_internal_op_ne_iterator_ref_iterator_ref_ed889, raw_hash_set_2a54_iterator, raw_hash_set_939e_iterator,
    raw_hash_set_9456_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
    raw_hash_set_ea0c_iterator,
};
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;

#[inline]
pub unsafe fn __distance_const_Edge_ptr_0(__first: *const RegexpDFA_Edge, __last: *const RegexpDFA_Edge) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ASTNode_ptr_0(__first: *const ASTNode, __last: *const ASTNode) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_cc52(
    __first: *const pair_const_UseCounterFeature_i32,
    __last: *const pair_const_UseCounterFeature_i32,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_NonTrivial_i32_ptr_0(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_3e6f(__first: *const MachineRepresentation, __last: *const MachineRepresentation) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_MachineType_ptr_0(__first: *const MachineType, __last: *const MachineType) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ParameterType_ptr_0(
    __first: *const ParameterType,
    __last: *const ParameterType,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ElementAccess_ptr_0(
    __first: *const ElementAccess,
    __last: *const ElementAccess,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_const_SharedOperator_ptr_0_SharedOperator_ptr_SharedOperator_ptr_48_1e0dd(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_const_SharedOperator_ptr_0_SharedOperator_ptr_SharedOperator_ptr_48_73146(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_PureOperator_ptr_0(__first: *const PureOperator, __last: *const PureOperator) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BinaryOperation_ptr_0(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_0352(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_MachInst2_ptr_0(__first: *const MachInst2, __last: *const MachInst2) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_MemoryAccess_ptr_0(__first: *const MemoryAccess, __last: *const MemoryAccess) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_AddOrSub128_ptr_0(__first: *const AddOrSub128, __last: *const AddOrSub128) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ArchShuffle_ptr_0(__first: *const ArchShuffle, __last: *const ArchShuffle) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BoundedLoop_ptr_0(__first: *const BoundedLoop, __last: *const BoundedLoop) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BoundedPartialLoop_ptr_0(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_OverflowBinopOp_ptr_0(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ShuffleWithZeroInput_ptr_0(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_SwizzleConstants_ptr_0(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_TestCaseData_ptr_0(__first: *const TestCaseData, __last: *const TestCaseData) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Flag_ptr_0(__first: *const Flag, __last: *const Flag) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Value_ptr_0(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_i32_ptr_ptr_0(__first: *mut *mut i32, __last: *mut *mut i32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_i32_ptr_0(__first: *mut i32, __last: *mut i32) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance___bit_iterator_vector_bool_1_0(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
) -> isize {
    op_sub(__last, __first)
}

#[inline]
pub unsafe fn __distance_a731(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __last: __wrap_iter_const_CopyableAny_ptr,
) -> isize {
    op_sub_const_CopyableAny_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_9b30(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
) -> isize {
    op_sub_const_DictionaryEntry_string_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_8d4a(__first: __wrap_iter_761e, __last: __wrap_iter_761e) -> isize {
    op_sub_1184(__last, __first)
}

#[inline]
pub unsafe fn __distance_d308(__first: __wrap_iter_37a1, __last: __wrap_iter_37a1) -> isize {
    op_sub_b8c7(__last, __first)
}

#[inline]
pub unsafe fn __distance_6afd(__first: __wrap_iter_85cb, __last: __wrap_iter_85cb) -> isize {
    op_sub_334f(__last, __first)
}

#[inline]
pub unsafe fn __distance_f688(
    __first: __wrap_iter_const_StateTransition_ptr,
    __last: __wrap_iter_const_StateTransition_ptr,
) -> isize {
    op_sub_const_StateTransition_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_i16_ptr_0(
    __first: __wrap_iter_const_i16_ptr,
    __last: __wrap_iter_const_i16_ptr,
) -> isize {
    op_sub_const_i16_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_path_ptr_0(
    __first: __wrap_iter_const_path_ptr,
    __last: __wrap_iter_const_path_ptr,
) -> isize {
    op_sub_const_path_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_b1ba(__first: __wrap_iter_fb81, __last: __wrap_iter_fb81) -> isize {
    op_sub_d0fb(__last, __first)
}

#[inline]
pub unsafe fn __distance_fce9(
    __first: __wrap_iter_const_SharedFlag_ptr,
    __last: __wrap_iter_const_SharedFlag_ptr,
) -> isize {
    op_sub_const_SharedFlag_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_9705(
    __first: __wrap_iter_const_FlagAndName_ptr,
    __last: __wrap_iter_const_FlagAndName_ptr,
) -> isize {
    op_sub_const_FlagAndName_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_c1e8(
    __first: __wrap_iter_const_MachineType_ptr,
    __last: __wrap_iter_const_MachineType_ptr,
) -> isize {
    op_sub_const_MachineType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_bf79(__first: __wrap_iter_36f7, __last: __wrap_iter_36f7) -> isize {
    op_sub_c0a4(__last, __first)
}

#[inline]
pub unsafe fn __distance_f32d(
    __first: __wrap_iter_const_FunctionId_ptr,
    __last: __wrap_iter_const_FunctionId_ptr,
) -> isize {
    op_sub_const_FunctionId_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_cd4a(
    __first: __wrap_iter_const_AllocatedOperand_ptr,
    __last: __wrap_iter_const_AllocatedOperand_ptr,
) -> isize {
    op_sub_const_AllocatedOperand_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_56e0(
    __first: __wrap_iter_const_WriteBarrierKind_ptr,
    __last: __wrap_iter_const_WriteBarrierKind_ptr,
) -> isize {
    op_sub_const_WriteBarrierKind_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_a698(
    __first: __wrap_iter_const_AddressType_ptr,
    __last: __wrap_iter_const_AddressType_ptr,
) -> isize {
    op_sub_const_AddressType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_44db(
    __first: __wrap_iter_const_CompileType_ptr,
    __last: __wrap_iter_const_CompileType_ptr,
) -> isize {
    op_sub_const_CompileType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_9a42(
    __first: __wrap_iter_const_TrapHandlerStyle_ptr,
    __last: __wrap_iter_const_TrapHandlerStyle_ptr,
) -> isize {
    op_sub_const_TrapHandlerStyle_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_7bb9(
    __first: __wrap_iter_const_ValueType_ptr,
    __last: __wrap_iter_const_ValueType_ptr,
) -> isize {
    op_sub_const_ValueType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_de15(
    __first: __wrap_iter_const_FieldType_ptr,
    __last: __wrap_iter_const_FieldType_ptr,
) -> isize {
    op_sub_const_FieldType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_ValType_ptr_0(
    __first: __wrap_iter_const_ValType_ptr,
    __last: __wrap_iter_const_ValType_ptr,
) -> isize {
    op_sub_const_ValType_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Edge_ptr_0(__first: __wrap_iter_Edge_ptr, __last: __wrap_iter_Edge_ptr) -> isize {
    op_sub_Edge_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_raw_view_ptr_0(
    __first: __wrap_iter_raw_view_ptr,
    __last: __wrap_iter_raw_view_ptr,
) -> isize {
    op_sub_raw_view_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_pair_usize_i32_ptr_0(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
) -> isize {
    op_sub_pair_usize_i32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_NonTrivial_i32_ptr_0(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
) -> isize {
    op_sub_NonTrivial_i32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_751a(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __last: __wrap_iter_Handle_FixedArray_ptr,
) -> isize {
    op_sub_Handle_FixedArray_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_GenericKind_ptr_0(
    __first: __wrap_iter_GenericKind_ptr,
    __last: __wrap_iter_GenericKind_ptr,
) -> isize {
    op_sub_GenericKind_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_WasmOpcode_ptr_0(
    __first: __wrap_iter_WasmOpcode_ptr,
    __last: __wrap_iter_WasmOpcode_ptr,
) -> isize {
    op_sub_WasmOpcode_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_WasmValue_ptr_0(
    __first: __wrap_iter_WasmValue_ptr,
    __last: __wrap_iter_WasmValue_ptr,
) -> isize {
    op_sub_WasmValue_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Value_ptr_0(
    __first: move_iterator_Value_ptr,
    __last: move_iterator_Value_ptr,
) -> isize {
    op_sub_Value_ptr_Value_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_FuzzTest_ptr_ptr_0(
    __first: move_iterator_FuzzTest_ptr_ptr,
    __last: move_iterator_FuzzTest_ptr_ptr,
) -> isize {
    op_sub_FuzzTest_ptr_ptr_c13c(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Input_ptr_ptr_0(
    __first: move_iterator_Input_ptr_ptr,
    __last: move_iterator_Input_ptr_ptr,
) -> isize {
    op_sub_Input_ptr_ptr_Input_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_2f71(
    __first: move_iterator_State_ptr_ptr_ptr,
    __last: move_iterator_State_ptr_ptr_ptr,
) -> isize {
    op_sub_e8ce(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Thread_ptr_ptr_0(
    __first: move_iterator_Thread_ptr_ptr,
    __last: move_iterator_Thread_ptr_ptr,
) -> isize {
    op_sub_Thread_ptr_ptr_Thread_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_c753(
    __first: move_iterator_WalkState_bool_ptr_ptr,
    __last: move_iterator_WalkState_bool_ptr_ptr,
) -> isize {
    op_sub_5c67(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_2d2b(
    __first: move_iterator_WalkState_i32_ptr_ptr,
    __last: move_iterator_WalkState_i32_ptr_ptr,
) -> isize {
    op_sub_0ca9(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_aab6(
    __first: move_iterator_WalkState_Frag_ptr_ptr,
    __last: move_iterator_WalkState_Frag_ptr_ptr,
) -> isize {
    op_sub_e8b3(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_77a5(
    __first: move_iterator_WalkState_Info_ptr_ptr_ptr,
    __last: move_iterator_WalkState_Info_ptr_ptr_ptr,
) -> isize {
    op_sub_71fd(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0a7f(
    __first: move_iterator_WalkState_Regexp_ptr_ptr_ptr,
    __last: move_iterator_WalkState_Regexp_ptr_ptr_ptr,
) -> isize {
    op_sub_1ba6(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_u8_ptr_0(__first: move_iterator_u8_ptr, __last: move_iterator_u8_ptr) -> isize {
    op_sub_u8_ptr_u8_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_u16_ptr_0(
    __first: move_iterator_u16_ptr,
    __last: move_iterator_u16_ptr,
) -> isize {
    op_sub_u16_ptr_u16_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_aa8c(
    __first: move_iterator_DriverActionSpec_ptr,
    __last: move_iterator_DriverActionSpec_ptr,
) -> isize {
    op_sub_8c3e(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_EdgeSpec_ptr_0(
    __first: move_iterator_EdgeSpec_ptr,
    __last: move_iterator_EdgeSpec_ptr,
) -> isize {
    op_sub_EdgeSpec_ptr_EdgeSpec_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8eda(
    __first: move_iterator_SourceModuleSpec_ptr,
    __last: move_iterator_SourceModuleSpec_ptr,
) -> isize {
    op_sub_9fb9(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_StmtSpec_ptr_0(
    __first: move_iterator_StmtSpec_ptr,
    __last: move_iterator_StmtSpec_ptr,
) -> isize {
    op_sub_StmtSpec_ptr_StmtSpec_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_6ea5(
    __first: move_iterator_SyntheticModuleKind_ptr,
    __last: move_iterator_SyntheticModuleKind_ptr,
) -> isize {
    op_sub_af07(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_5ad5(
    __first: move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
    __last: move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
) -> isize {
    op_sub_b3a2(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_36d9(
    __first: move_iterator_Instruction_ptr_ptr_ptr,
    __last: move_iterator_Instruction_ptr_ptr_ptr,
) -> isize {
    op_sub_9c04(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d336(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
) -> isize {
    op_sub_8ae8(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_4ed7(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
) -> isize {
    op_sub_6384(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d1d6(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
) -> isize {
    op_sub_8194(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_b7e1(__first: move_iterator_2a0b, __last: move_iterator_2a0b) -> isize {
    op_sub_ee6b(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_6f3c(__first: move_iterator_bfe2, __last: move_iterator_bfe2) -> isize {
    op_sub_b61f(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_5b36(__first: move_iterator_ba83, __last: move_iterator_ba83) -> isize {
    op_sub_16d0(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_FuzzBinopOp_ptr_0(
    __first: move_iterator_FuzzBinopOp_ptr,
    __last: move_iterator_FuzzBinopOp_ptr,
) -> isize {
    op_sub_FuzzBinopOp_ptr_FuzzBinopOp_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_FieldType_ptr_0(
    __first: move_iterator_FieldType_ptr,
    __last: move_iterator_FieldType_ptr,
) -> isize {
    op_sub_FieldType_ptr_FieldType_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Module_ptr_0(
    __first: move_iterator_Module_ptr,
    __last: move_iterator_Module_ptr,
) -> isize {
    op_sub_Module_ptr_Module_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7a75(
    __first: move_iterator_RecursionGroup_ptr,
    __last: move_iterator_RecursionGroup_ptr,
) -> isize {
    op_sub_6a4d(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_SubType_ptr_0(
    __first: move_iterator_SubType_ptr,
    __last: move_iterator_SubType_ptr,
) -> isize {
    op_sub_SubType_ptr_SubType_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_ValType_ptr_0(
    __first: move_iterator_ValType_ptr,
    __last: move_iterator_ValType_ptr,
) -> isize {
    op_sub_ValType_ptr_ValType_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_MemoryRange_ptr_0(__first: *mut MemoryRange, __last: *mut MemoryRange) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_2d68b(
    mut __first: raw_hash_set_2a54_iterator,
    __last: raw_hash_set_2a54_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_9c171(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_2a54_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_fd49f(
    mut __first: raw_hash_set_9456_iterator,
    __last: raw_hash_set_9456_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_89a4f(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_9456_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_90b53(
    mut __first: raw_hash_set_939e_iterator,
    __last: raw_hash_set_939e_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_93539(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_939e_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_82408(
    mut __first: raw_hash_set_ea0c_iterator,
    __last: raw_hash_set_ea0c_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_8989f(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_ea0c_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_60e8a(
    mut __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_ed889(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_FlatHashSetPolicy_u8_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_9cbc1(
    mut __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_13617(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_FlatHashSetPolicy_u32_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr___distance_iterator_iterator_iterator_iterator_54_7cea9(
    mut __first: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_iterator_ref_iterator_ref_2b836(&raw const __first, &raw const __last) {
        r = r.wrapping_add(1);
        raw_hash_set_FlatHashSetPolicy_u16_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_6d35(mut __first: __tree_const_iterator_ff28, __last: __tree_const_iterator_ff28) -> isize {
    let mut r: isize = 0;
    while op_ne___tree_const_iterator_ff28_ref(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator_ff28::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_1876(
    mut __first: __tree_const_iterator_Node_ptr_cf3d,
    __last: __tree_const_iterator_Node_ptr_cf3d,
) -> isize {
    let mut r: isize = 0;
    while op_ne___tree_const_iterator_Node_ptr_cf3d_ref(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator_Node_ptr_cf3d::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_Iterator__Iterator_(
    mut __first: SparseBitVector_Iterator_,
    __last: SparseBitVector_Iterator_,
) -> isize {
    let mut r: isize = 0;
    while __first.op_ne(__last) {
        r = r.wrapping_add(1);
        SparseBitVector_Iterator_::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_0d8ee(
    __first: raw_hash_set_2a54_iterator,
    __last: raw_hash_set_2a54_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_2d68b(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_0bfc1(
    __first: raw_hash_set_9456_iterator,
    __last: raw_hash_set_9456_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_fd49f(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_9616c(
    __first: raw_hash_set_939e_iterator,
    __last: raw_hash_set_939e_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_90b53(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_02f8d(
    __first: raw_hash_set_ea0c_iterator,
    __last: raw_hash_set_ea0c_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_82408(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_0dcfa(
    __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_60e8a(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_8be28(
    __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_9cbc1(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_iterator_iterator_iterator_73_9bb36(
    __first: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_u16_iterator,
) -> isize {
    __Cr___distance_iterator_iterator_iterator_iterator_54_7cea9(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Edge_ptr(__first: *const RegexpDFA_Edge, __last: *const RegexpDFA_Edge) -> isize {
    __distance_const_Edge_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ASTNode_ptr(__first: *const ASTNode, __last: *const ASTNode) -> isize {
    __distance_const_ASTNode_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_6954(
    __first: *const pair_const_UseCounterFeature_i32,
    __last: *const pair_const_UseCounterFeature_i32,
) -> isize {
    __distance_cc52(__first, __last)
}

#[inline]
pub unsafe fn distance_const_NonTrivial_i32_ptr(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
) -> isize {
    __distance_const_NonTrivial_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MachineRepresentation_ptr(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
) -> isize {
    __distance_3e6f(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MachineType_ptr(__first: *const MachineType, __last: *const MachineType) -> isize {
    __distance_const_MachineType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ParameterType_ptr(__first: *const ParameterType, __last: *const ParameterType) -> isize {
    __distance_const_ParameterType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ElementAccess_ptr(__first: *const ElementAccess, __last: *const ElementAccess) -> isize {
    __distance_const_ElementAccess_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_73_52c34(
    __first: *const SharedOperator,
    __last: *const SharedOperator,
) -> isize {
    __Cr___distance_const_SharedOperator_ptr_0_SharedOperator_ptr_SharedOperator_ptr_48_1e0dd(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_73_aa7a2(
    __first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    __last: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) -> isize {
    __Cr___distance_const_SharedOperator_ptr_0_SharedOperator_ptr_SharedOperator_ptr_48_73146(__first, __last)
}

#[inline]
pub unsafe fn distance_const_PureOperator_ptr(__first: *const PureOperator, __last: *const PureOperator) -> isize {
    __distance_const_PureOperator_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BinaryOperation_ptr(
    __first: *const BinaryOperation,
    __last: *const BinaryOperation,
) -> isize {
    __distance_const_BinaryOperation_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_6c3d(
    __first: *const LoadWithToInt64Extension,
    __last: *const LoadWithToInt64Extension,
) -> isize {
    __distance_0352(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MachInst2_ptr(__first: *const MachInst2, __last: *const MachInst2) -> isize {
    __distance_const_MachInst2_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MemoryAccess_ptr(__first: *const MemoryAccess, __last: *const MemoryAccess) -> isize {
    __distance_const_MemoryAccess_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_AddOrSub128_ptr(__first: *const AddOrSub128, __last: *const AddOrSub128) -> isize {
    __distance_const_AddOrSub128_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ArchShuffle_ptr(__first: *const ArchShuffle, __last: *const ArchShuffle) -> isize {
    __distance_const_ArchShuffle_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BoundedLoop_ptr(__first: *const BoundedLoop, __last: *const BoundedLoop) -> isize {
    __distance_const_BoundedLoop_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BoundedPartialLoop_ptr(
    __first: *const BoundedPartialLoop,
    __last: *const BoundedPartialLoop,
) -> isize {
    __distance_const_BoundedPartialLoop_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_OverflowBinopOp_ptr(
    __first: *const OverflowBinopOp,
    __last: *const OverflowBinopOp,
) -> isize {
    __distance_const_OverflowBinopOp_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ShuffleWithZeroInput_ptr(
    __first: *const ShuffleWithZeroInput,
    __last: *const ShuffleWithZeroInput,
) -> isize {
    __distance_const_ShuffleWithZeroInput_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_SwizzleConstants_ptr(
    __first: *const SwizzleConstants,
    __last: *const SwizzleConstants,
) -> isize {
    __distance_const_SwizzleConstants_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_TestCaseData_ptr(__first: *const TestCaseData, __last: *const TestCaseData) -> isize {
    __distance_const_TestCaseData_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Flag_ptr(__first: *const Flag, __last: *const Flag) -> isize {
    __distance_const_Flag_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Value_ptr(
    __first: *const DebugSideTable_Entry_Value,
    __last: *const DebugSideTable_Entry_Value,
) -> isize {
    __distance_const_Value_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_i32_ptr_ptr(__first: *mut *mut i32, __last: *mut *mut i32) -> isize {
    __distance_i32_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_i32_ptr(__first: *mut i32, __last: *mut i32) -> isize { __distance_i32_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance___bit_iterator_vector_bool_1(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
) -> isize {
    __distance___bit_iterator_vector_bool_1_0(__first, __last)
}

#[inline]
pub unsafe fn distance_0753(__first: __tree_const_iterator_ff28, __last: __tree_const_iterator_ff28) -> isize {
    __distance_6d35(__first, __last)
}

#[inline]
pub unsafe fn distance_b74a(
    __first: __tree_const_iterator_Node_ptr_cf3d,
    __last: __tree_const_iterator_Node_ptr_cf3d,
) -> isize {
    __distance_1876(__first, __last)
}

#[inline]
pub unsafe fn distance_cf50(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __last: __wrap_iter_const_CopyableAny_ptr,
) -> isize {
    __distance_a731(__first, __last)
}

#[inline]
pub unsafe fn distance_d268(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
) -> isize {
    __distance_9b30(__first, __last)
}

#[inline]
pub unsafe fn distance_4b9a(__first: __wrap_iter_761e, __last: __wrap_iter_761e) -> isize {
    __distance_8d4a(__first, __last)
}

#[inline]
pub unsafe fn distance_fa4c(__first: __wrap_iter_37a1, __last: __wrap_iter_37a1) -> isize {
    __distance_d308(__first, __last)
}

#[inline]
pub unsafe fn distance_1e39(__first: __wrap_iter_85cb, __last: __wrap_iter_85cb) -> isize {
    __distance_6afd(__first, __last)
}

#[inline]
pub unsafe fn distance_05cb(
    __first: __wrap_iter_const_StateTransition_ptr,
    __last: __wrap_iter_const_StateTransition_ptr,
) -> isize {
    __distance_f688(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_i16_ptr(
    __first: __wrap_iter_const_i16_ptr,
    __last: __wrap_iter_const_i16_ptr,
) -> isize {
    __distance___wrap_iter_const_i16_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_path_ptr(
    __first: __wrap_iter_const_path_ptr,
    __last: __wrap_iter_const_path_ptr,
) -> isize {
    __distance___wrap_iter_const_path_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_676e(__first: __wrap_iter_fb81, __last: __wrap_iter_fb81) -> isize {
    __distance_b1ba(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_SharedFlag_ptr(
    __first: __wrap_iter_const_SharedFlag_ptr,
    __last: __wrap_iter_const_SharedFlag_ptr,
) -> isize {
    __distance_fce9(__first, __last)
}

#[inline]
pub unsafe fn distance_ad57(
    __first: __wrap_iter_const_FlagAndName_ptr,
    __last: __wrap_iter_const_FlagAndName_ptr,
) -> isize {
    __distance_9705(__first, __last)
}

#[inline]
pub unsafe fn distance_b23a(
    __first: __wrap_iter_const_MachineType_ptr,
    __last: __wrap_iter_const_MachineType_ptr,
) -> isize {
    __distance_c1e8(__first, __last)
}

#[inline]
pub unsafe fn distance_b9c9(__first: __wrap_iter_36f7, __last: __wrap_iter_36f7) -> isize {
    __distance_bf79(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_FunctionId_ptr(
    __first: __wrap_iter_const_FunctionId_ptr,
    __last: __wrap_iter_const_FunctionId_ptr,
) -> isize {
    __distance_f32d(__first, __last)
}

#[inline]
pub unsafe fn distance_db33(
    __first: __wrap_iter_const_AllocatedOperand_ptr,
    __last: __wrap_iter_const_AllocatedOperand_ptr,
) -> isize {
    __distance_cd4a(__first, __last)
}

#[inline]
pub unsafe fn distance_8b25(
    __first: __wrap_iter_const_WriteBarrierKind_ptr,
    __last: __wrap_iter_const_WriteBarrierKind_ptr,
) -> isize {
    __distance_56e0(__first, __last)
}

#[inline]
pub unsafe fn distance_dd3a(
    __first: __wrap_iter_const_AddressType_ptr,
    __last: __wrap_iter_const_AddressType_ptr,
) -> isize {
    __distance_a698(__first, __last)
}

#[inline]
pub unsafe fn distance_7043(
    __first: __wrap_iter_const_CompileType_ptr,
    __last: __wrap_iter_const_CompileType_ptr,
) -> isize {
    __distance_44db(__first, __last)
}

#[inline]
pub unsafe fn distance_53bc(
    __first: __wrap_iter_const_TrapHandlerStyle_ptr,
    __last: __wrap_iter_const_TrapHandlerStyle_ptr,
) -> isize {
    __distance_9a42(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_ValueType_ptr(
    __first: __wrap_iter_const_ValueType_ptr,
    __last: __wrap_iter_const_ValueType_ptr,
) -> isize {
    __distance_7bb9(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_FieldType_ptr(
    __first: __wrap_iter_const_FieldType_ptr,
    __last: __wrap_iter_const_FieldType_ptr,
) -> isize {
    __distance_de15(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_ValType_ptr(
    __first: __wrap_iter_const_ValType_ptr,
    __last: __wrap_iter_const_ValType_ptr,
) -> isize {
    __distance___wrap_iter_const_ValType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Edge_ptr(__first: __wrap_iter_Edge_ptr, __last: __wrap_iter_Edge_ptr) -> isize {
    __distance___wrap_iter_Edge_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_raw_view_ptr(
    __first: __wrap_iter_raw_view_ptr,
    __last: __wrap_iter_raw_view_ptr,
) -> isize {
    __distance___wrap_iter_raw_view_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_pair_usize_i32_ptr(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
) -> isize {
    __distance___wrap_iter_pair_usize_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_NonTrivial_i32_ptr(
    __first: __wrap_iter_NonTrivial_i32_ptr,
    __last: __wrap_iter_NonTrivial_i32_ptr,
) -> isize {
    __distance___wrap_iter_NonTrivial_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_a9ca(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __last: __wrap_iter_Handle_FixedArray_ptr,
) -> isize {
    __distance_751a(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_GenericKind_ptr(
    __first: __wrap_iter_GenericKind_ptr,
    __last: __wrap_iter_GenericKind_ptr,
) -> isize {
    __distance___wrap_iter_GenericKind_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_WasmOpcode_ptr(
    __first: __wrap_iter_WasmOpcode_ptr,
    __last: __wrap_iter_WasmOpcode_ptr,
) -> isize {
    __distance___wrap_iter_WasmOpcode_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_WasmValue_ptr(
    __first: __wrap_iter_WasmValue_ptr,
    __last: __wrap_iter_WasmValue_ptr,
) -> isize {
    __distance___wrap_iter_WasmValue_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Value_ptr(
    __first: move_iterator_Value_ptr,
    __last: move_iterator_Value_ptr,
) -> isize {
    __distance_move_iterator_Value_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_FuzzTest_ptr_ptr(
    __first: move_iterator_FuzzTest_ptr_ptr,
    __last: move_iterator_FuzzTest_ptr_ptr,
) -> isize {
    __distance_move_iterator_FuzzTest_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Input_ptr_ptr(
    __first: move_iterator_Input_ptr_ptr,
    __last: move_iterator_Input_ptr_ptr,
) -> isize {
    __distance_move_iterator_Input_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_State_ptr_ptr_ptr(
    __first: move_iterator_State_ptr_ptr_ptr,
    __last: move_iterator_State_ptr_ptr_ptr,
) -> isize {
    __distance_2f71(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Thread_ptr_ptr(
    __first: move_iterator_Thread_ptr_ptr,
    __last: move_iterator_Thread_ptr_ptr,
) -> isize {
    __distance_move_iterator_Thread_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_88d2(
    __first: move_iterator_WalkState_bool_ptr_ptr,
    __last: move_iterator_WalkState_bool_ptr_ptr,
) -> isize {
    __distance_c753(__first, __last)
}

#[inline]
pub unsafe fn distance_20cc(
    __first: move_iterator_WalkState_i32_ptr_ptr,
    __last: move_iterator_WalkState_i32_ptr_ptr,
) -> isize {
    __distance_2d2b(__first, __last)
}

#[inline]
pub unsafe fn distance_0fcf(
    __first: move_iterator_WalkState_Frag_ptr_ptr,
    __last: move_iterator_WalkState_Frag_ptr_ptr,
) -> isize {
    __distance_aab6(__first, __last)
}

#[inline]
pub unsafe fn distance_1466(
    __first: move_iterator_WalkState_Info_ptr_ptr_ptr,
    __last: move_iterator_WalkState_Info_ptr_ptr_ptr,
) -> isize {
    __distance_77a5(__first, __last)
}

#[inline]
pub unsafe fn distance_3b8b(
    __first: move_iterator_WalkState_Regexp_ptr_ptr_ptr,
    __last: move_iterator_WalkState_Regexp_ptr_ptr_ptr,
) -> isize {
    __distance_0a7f(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_u8_ptr(__first: move_iterator_u8_ptr, __last: move_iterator_u8_ptr) -> isize {
    __distance_move_iterator_u8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_u16_ptr(__first: move_iterator_u16_ptr, __last: move_iterator_u16_ptr) -> isize {
    __distance_move_iterator_u16_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_f0f8(
    __first: move_iterator_DriverActionSpec_ptr,
    __last: move_iterator_DriverActionSpec_ptr,
) -> isize {
    __distance_aa8c(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_EdgeSpec_ptr(
    __first: move_iterator_EdgeSpec_ptr,
    __last: move_iterator_EdgeSpec_ptr,
) -> isize {
    __distance_move_iterator_EdgeSpec_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_0b16(
    __first: move_iterator_SourceModuleSpec_ptr,
    __last: move_iterator_SourceModuleSpec_ptr,
) -> isize {
    __distance_8eda(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_StmtSpec_ptr(
    __first: move_iterator_StmtSpec_ptr,
    __last: move_iterator_StmtSpec_ptr,
) -> isize {
    __distance_move_iterator_StmtSpec_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_0b4f(
    __first: move_iterator_SyntheticModuleKind_ptr,
    __last: move_iterator_SyntheticModuleKind_ptr,
) -> isize {
    __distance_6ea5(__first, __last)
}

#[inline]
pub unsafe fn distance_60fe(
    __first: move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
    __last: move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
) -> isize {
    __distance_5ad5(__first, __last)
}

#[inline]
pub unsafe fn distance_4b04(
    __first: move_iterator_Instruction_ptr_ptr_ptr,
    __last: move_iterator_Instruction_ptr_ptr_ptr,
) -> isize {
    __distance_36d9(__first, __last)
}

#[inline]
pub unsafe fn distance_122d(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
) -> isize {
    __distance_d336(__first, __last)
}

#[inline]
pub unsafe fn distance_1cdd(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
) -> isize {
    __distance_4ed7(__first, __last)
}

#[inline]
pub unsafe fn distance_c093(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
) -> isize {
    __distance_d1d6(__first, __last)
}

#[inline]
pub unsafe fn distance_80cf(__first: move_iterator_2a0b, __last: move_iterator_2a0b) -> isize {
    __distance_b7e1(__first, __last)
}

#[inline]
pub unsafe fn distance_e8d6(__first: move_iterator_bfe2, __last: move_iterator_bfe2) -> isize {
    __distance_6f3c(__first, __last)
}

#[inline]
pub unsafe fn distance_1552(__first: move_iterator_ba83, __last: move_iterator_ba83) -> isize {
    __distance_5b36(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_FuzzBinopOp_ptr(
    __first: move_iterator_FuzzBinopOp_ptr,
    __last: move_iterator_FuzzBinopOp_ptr,
) -> isize {
    __distance_move_iterator_FuzzBinopOp_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_FieldType_ptr(
    __first: move_iterator_FieldType_ptr,
    __last: move_iterator_FieldType_ptr,
) -> isize {
    __distance_move_iterator_FieldType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Module_ptr(
    __first: move_iterator_Module_ptr,
    __last: move_iterator_Module_ptr,
) -> isize {
    __distance_move_iterator_Module_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_RecursionGroup_ptr(
    __first: move_iterator_RecursionGroup_ptr,
    __last: move_iterator_RecursionGroup_ptr,
) -> isize {
    __distance_7a75(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_SubType_ptr(
    __first: move_iterator_SubType_ptr,
    __last: move_iterator_SubType_ptr,
) -> isize {
    __distance_move_iterator_SubType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_ValType_ptr(
    __first: move_iterator_ValType_ptr,
    __last: move_iterator_ValType_ptr,
) -> isize {
    __distance_move_iterator_ValType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_MemoryRange_ptr(__first: *mut MemoryRange, __last: *mut MemoryRange) -> isize {
    __distance_MemoryRange_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_Iterator_(__first: SparseBitVector_Iterator_, __last: SparseBitVector_Iterator_) -> isize {
    __distance_Iterator__Iterator_(__first, __last)
}
