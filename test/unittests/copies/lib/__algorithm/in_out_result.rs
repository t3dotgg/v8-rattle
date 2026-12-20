// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__bit_reference::__bit_iterator_vector_bool_0;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr,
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
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_i32, back_insert_iterator_vector_i8, back_insert_iterator_vector_u16,
    back_insert_iterator_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_pair_usize_i32_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr, __wrap_iter_Handle_FixedArray_ptr,
    __wrap_iter_NonTrivial_i32_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_NonTrivial_i32_ptr, __wrap_iter_const_ValType_ptr,
    __wrap_iter_const_i16_ptr, __wrap_iter_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_i32;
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
use crate::test_::unittests::copies::src::handles::handles::DirectHandleUnchecked_HeapNumber;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Value_ptr_Value_ptr {
    pub __in_: *mut Value,
    pub __out_: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_7992 {
    pub __in_: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    pub __out_: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5427 {
    pub __in_: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    pub __out_: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_OldLimit_ptr_OldLimit_ptr {
    pub __in_: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    pub __out_: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6cf7 {
    pub __in_: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    pub __out_: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_bool_ptr_8c42 {
    pub __in_: *const bool,
    pub __out_: __bit_iterator_vector_bool_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_u16_ptr {
    pub __in_: *const i8,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_72a0 {
    pub __in_: *const CustomSpaceIndex,
    pub __out_: *mut CustomSpaceIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_de6b {
    pub __in_: *const CopyableAny,
    pub __out_: *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1e6a {
    pub __in_: *const DictionaryEntry_string,
    pub __out_: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8705 {
    pub __in_: *const DictionaryEntry_vector_i32,
    pub __out_: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1ea8 {
    pub __in_: *const DictionaryEntry_vector_u8,
    pub __out_: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_aad0 {
    pub __in_: *const DictionaryEntry_vector_u16,
    pub __out_: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e5b9 {
    pub __in_: *const ElementOfImplCorpusType,
    pub __out_: *mut ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Edge_ptr_Edge_ptr {
    pub __in_: *const RegexpDFA_Edge,
    pub __out_: *mut RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
    pub __in_: *const ASTNode,
    pub __out_: *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i32_ptr_679a {
    pub __in_: *const i32,
    pub __out_: back_insert_iterator_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i16_ptr_i16_ptr {
    pub __in_: *const i16,
    pub __out_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_i8_ptr {
    pub __in_: *const i8,
    pub __out_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6d06 {
    pub __in_: *const array_f64_8,
    pub __out_: *mut array_f64_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4b71 {
    pub __in_: *const array_f32_16,
    pub __out_: *mut array_f32_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8d0b {
    pub __in_: *const array_f32_8,
    pub __out_: *mut array_f32_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1f3e {
    pub __in_: *const array_i32_4,
    pub __out_: *mut array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fcce {
    pub __in_: *const array_i16_16,
    pub __out_: *mut array_i16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0bf5 {
    pub __in_: *const array_i8_32,
    pub __out_: *mut array_i8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4582 {
    pub __in_: *const array_u8_16,
    pub __out_: *mut array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f68b {
    pub __in_: *const array_u8_32,
    pub __out_: *mut array_u8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6c64 {
    pub __in_: *const array_usize_12,
    pub __out_: *mut array_usize_12,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_34a4 {
    pub __in_: *const array_usize_4,
    pub __out_: *mut array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4072 {
    pub __in_: *const array_usize_8,
    pub __out_: *mut array_usize_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a4a7 {
    pub __in_: *const array_u16_16,
    pub __out_: *mut array_u16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f846 {
    pub __in_: *const variant_i8_ElementOfImplCorpusType,
    pub __out_: *mut variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_893a {
    pub __in_: *const variant_ElementOfImplCorpusType_i32,
    pub __out_: *mut variant_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_35ff {
    pub __in_: *const variant_ElementOfImplCorpusType_u32,
    pub __out_: *mut variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a310 {
    pub __in_: *const variant_Flag_Flag,
    pub __out_: *mut variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u8_ptr_eb6d {
    pub __in_: *const u8,
    pub __out_: back_insert_iterator_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_u16_ptr_24af {
    pub __in_: *const u16,
    pub __out_: back_insert_iterator_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8975 {
    pub __in_: *const DefaultExportKind,
    pub __out_: *mut DefaultExportKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e924 {
    pub __in_: *const DriverActionKind,
    pub __out_: *mut DriverActionKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_EdgeKind_ptr_EdgeKind_ptr {
    pub __in_: *const EdgeKind,
    pub __out_: *mut EdgeKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_OpKind_ptr_OpKind_ptr {
    pub __in_: *const OpKind,
    pub __out_: *mut OpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fe94 {
    pub __in_: *const SyntheticModuleKind,
    pub __out_: *mut SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_fa56 {
    pub __in_: *const ThenSettleKind,
    pub __out_: *mut ThenSettleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_465d {
    pub __in_: *const WrapperKind,
    pub __out_: *mut WrapperKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ac6b {
    pub __in_: *const Local_String_,
    pub __out_: *mut Local_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Chunk_ptr_Chunk_ptr {
    pub __in_: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    pub __out_: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_df58 {
    pub __in_: *const NonTrivial_i32,
    pub __out_: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_328c {
    pub __in_: *const SharedFlag,
    pub __out_: *mut SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a15e {
    pub __in_: *const ScopeIterator_ScopeType,
    pub __out_: *mut ScopeIterator_ScopeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4500 {
    pub __in_: *const InnerPointerResolutionTest_ObjectRequest,
    pub __out_: *mut InnerPointerResolutionTest_ObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e94b {
    pub __in_: *const SnapshotScopeId,
    pub __out_: *mut SnapshotScopeId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f073 {
    pub __in_: *const FlagAndName,
    pub __out_: *mut FlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Float32_ptr_Float32_ptr {
    pub __in_: *const Float32,
    pub __out_: *mut Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6c39 {
    pub __in_: *const Handle_JSArray,
    pub __out_: *mut Handle_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c8ac {
    pub __in_: *const MicrotaskQueueTestConfig,
    pub __out_: *mut MicrotaskQueueTestConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_401d {
    pub __in_: *const NumberFormatSpan,
    pub __out_: *mut NumberFormatSpan,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e997 {
    pub __in_: *const Runtime_FunctionId,
    pub __out_: *mut Runtime_FunctionId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5a49 {
    pub __in_: *const Tagged_Object,
    pub __out_: *mut Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_99c4 {
    pub __in_: *const ParameterType,
    pub __out_: *mut ParameterType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ff7a {
    pub __in_: *const AllocatedOperand,
    pub __out_: *mut AllocatedOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0b8e {
    pub __in_: *const ConstantOperand,
    pub __out_: *mut ConstantOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4ac1 {
    pub __in_: *const ElementAccess,
    pub __out_: *mut ElementAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_edad {
    pub __in_: *const InstructionOperand,
    pub __out_: *mut InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5315 {
    pub __in_: *const WriteBarrierKind,
    pub __out_: *mut WriteBarrierKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bda8 {
    pub __in_: *const SharedOperator,
    pub __out_: *mut SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b9c2 {
    pub __in_: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    pub __out_: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f072 {
    pub __in_: *const PureOperator,
    pub __out_: *mut PureOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a520 {
    pub __in_: *const BinaryOperation,
    pub __out_: *mut BinaryOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e6df {
    pub __in_: *const LoadWithToInt64Extension,
    pub __out_: *mut LoadWithToInt64Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_eae7 {
    pub __in_: *const MachInst2,
    pub __out_: *mut MachInst2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dd3a {
    pub __in_: *const MemoryAccess,
    pub __out_: *mut MemoryAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_49e1 {
    pub __in_: *const AddOrSub128,
    pub __out_: *mut AddOrSub128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_036f {
    pub __in_: *const ArchShuffle,
    pub __out_: *mut ArchShuffle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b4cf {
    pub __in_: *const BoundedLoop,
    pub __out_: *mut BoundedLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ed58 {
    pub __in_: *const BoundedPartialLoop,
    pub __out_: *mut BoundedPartialLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_29a2 {
    pub __in_: *const Float32Type,
    pub __out_: *mut Float32Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ab2f {
    pub __in_: *const Float64Type,
    pub __out_: *mut Float64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9556 {
    pub __in_: *const OverflowBinopOp,
    pub __out_: *mut OverflowBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_35e1 {
    pub __in_: *const RegisterRepresentation,
    pub __out_: *mut RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_df13 {
    pub __in_: *const ShuffleWithZeroInput,
    pub __out_: *mut ShuffleWithZeroInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e4de {
    pub __in_: *const SwizzleConstants,
    pub __out_: *mut SwizzleConstants,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ad2c {
    pub __in_: *const Word32Type,
    pub __out_: *mut Word32Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_296c {
    pub __in_: *const Word64Type,
    pub __out_: *mut Word64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Flag_ptr_Flag_ptr {
    pub __in_: *const Flag,
    pub __out_: *mut Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_62fd {
    pub __in_: *const AddressType,
    pub __out_: *mut AddressType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ce04 {
    pub __in_: *const CompileType,
    pub __out_: *mut CompileType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Value_ptr_Value_ptr {
    pub __in_: *const DebugSideTable_Entry_Value,
    pub __out_: *mut DebugSideTable_Entry_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ac40 {
    pub __in_: *const FuzzExtMulPairwiseTree,
    pub __out_: *mut FuzzExtMulPairwiseTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6c1c {
    pub __in_: *const GenericKind,
    pub __out_: *mut GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b4c0 {
    pub __in_: *const Nullability,
    pub __out_: *mut Nullability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f77f {
    pub __in_: *const TrapHandlerStyle,
    pub __out_: *mut TrapHandlerStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1be3 {
    pub __in_: *const WasmCodeRange,
    pub __out_: *mut WasmCodeRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d1f6 {
    pub __in_: *const WasmOpcode,
    pub __out_: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f40b {
    pub __in_: *const WasmValue,
    pub __out_: *mut WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_02b7 {
    pub __in_: *const FieldType,
    pub __out_: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_ValType_ptr_ValType_ptr {
    pub __in_: *const ValType,
    pub __out_: *mut ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_CopyableAny_ptr_CopyableAny_ptr {
    pub __in_: *mut CopyableAny,
    pub __out_: *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bd83 {
    pub __in_: *mut DictionaryEntry_string,
    pub __out_: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0489 {
    pub __in_: *mut DictionaryEntry_vector_i32,
    pub __out_: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5892 {
    pub __in_: *mut DictionaryEntry_vector_u8,
    pub __out_: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bada {
    pub __in_: *mut DictionaryEntry_vector_u16,
    pub __out_: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_FuzzTest_ptr_ptr_ee9f {
    pub __in_: *mut *mut FuzzTest,
    pub __out_: *mut *mut FuzzTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    pub __in_: *mut *mut FuzzTestFuzzerImpl_Input,
    pub __out_: *mut *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Edge_ptr_Edge_ptr {
    pub __in_: *mut RegexpDFA_Edge,
    pub __out_: *mut RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ASTNode_ptr_ASTNode_ptr {
    pub __in_: *mut ASTNode,
    pub __out_: *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4298 {
    pub __in_: *mut *mut *mut DFA_State,
    pub __out_: *mut *mut *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    pub __in_: *mut *mut NFA_Thread,
    pub __out_: *mut *mut NFA_Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
    pub __in_: *mut SparseArray_i32_IndexValue,
    pub __out_: *mut SparseArray_i32_IndexValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
    pub __in_: *mut SparseArray_Thread_ptr_IndexValue,
    pub __out_: *mut SparseArray_Thread_ptr_IndexValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ecd0 {
    pub __in_: *mut *mut WalkState_bool,
    pub __out_: *mut *mut WalkState_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_da32 {
    pub __in_: *mut *mut WalkState_i32,
    pub __out_: *mut *mut WalkState_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bf7f {
    pub __in_: *mut *mut WalkState_Frag,
    pub __out_: *mut *mut WalkState_Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_63dd {
    pub __in_: *mut *mut WalkState_Info_ptr,
    pub __out_: *mut *mut WalkState_Info_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a857 {
    pub __in_: *mut *mut WalkState_Regexp_ptr,
    pub __out_: *mut *mut WalkState_Regexp_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_i16_ptr_i16_ptr {
    pub __in_: *mut i16,
    pub __out_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9b43 {
    pub __in_: __bit_iterator_vector_bool_1,
    pub __out_: __bit_iterator_vector_bool_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b639 {
    pub __in_: __wrap_iter_const_i8_ptr,
    pub __out_: __wrap_iter_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_563d {
    pub __in_: __wrap_iter_const_i8_ptr,
    pub __out_: back_insert_iterator_vector_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_47f3 {
    pub __in_: __wrap_iter_const_CopyableAny_ptr,
    pub __out_: *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_52a0 {
    pub __in_: __wrap_iter_const_DictionaryEntry_string_ptr,
    pub __out_: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f9dd {
    pub __in_: __wrap_iter_761e,
    pub __out_: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2c3e {
    pub __in_: __wrap_iter_37a1,
    pub __out_: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a911 {
    pub __in_: __wrap_iter_85cb,
    pub __out_: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e89a {
    pub __in_: __wrap_iter_const_i32_ptr,
    pub __out_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_720e {
    pub __in_: __wrap_iter_const_i32_ptr,
    pub __out_: __wrap_iter_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f852 {
    pub __in_: __wrap_iter_const_i32_ptr,
    pub __out_: back_insert_iterator_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b103 {
    pub __in_: __wrap_iter_const_i16_ptr,
    pub __out_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1ec2 {
    pub __in_: __wrap_iter_const_u8_ptr,
    pub __out_: back_insert_iterator_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8e74 {
    pub __in_: __wrap_iter_const_u32_ptr,
    pub __out_: back_insert_iterator_vector_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ac58 {
    pub __in_: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    pub __out_: __Cr___wrap_iter_u16_ptr_d44c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3bab {
    pub __in_: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5f26 {
    pub __in_: __wrap_iter_const_NonTrivial_i32_ptr,
    pub __out_: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_48cd {
    pub __in_: __wrap_iter_const_FieldType_ptr,
    pub __out_: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_33ea {
    pub __in_: __wrap_iter_const_ValType_ptr,
    pub __out_: *mut ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_Edge_ptr_Edge_ptr {
    pub __in_: __wrap_iter_Edge_ptr,
    pub __out_: *mut RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_i32_ptr_i32_ptr {
    pub __in_: __wrap_iter_i32_ptr,
    pub __out_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_710b {
    pub __in_: __wrap_iter_NonTrivial_i32_ptr,
    pub __out_: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1f23 {
    pub __in_: __wrap_iter_Handle_FixedArray_ptr,
    pub __out_: *mut Handle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d22a {
    pub __in_: *mut pair_usize_i32,
    pub __out_: __wrap_iter_pair_usize_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2420 {
    pub __in_: *mut pair_usize_i32,
    pub __out_: *mut pair_usize_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8c18 {
    pub __in_: reverse_iterator_pair_usize_i32_ptr,
    pub __out_: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_view_ptr_string_view_ptr {
    pub __in_: *mut string_view,
    pub __out_: *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e275 {
    pub __in_: *mut unique_ptr_i32,
    pub __out_: *mut unique_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u16_ptr_u16_ptr {
    pub __in_: *mut u16,
    pub __out_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f209 {
    pub __in_: *mut DriverActionSpec,
    pub __out_: *mut DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    pub __in_: *mut EdgeSpec,
    pub __out_: *mut EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b542 {
    pub __in_: *mut SourceModuleSpec,
    pub __out_: *mut SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    pub __in_: *mut StmtSpec,
    pub __out_: *mut StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9544 {
    pub __in_: *mut SyntheticModuleKind,
    pub __out_: *mut SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_MemoryRange_ptr_MemoryRange_ptr {
    pub __in_: *mut MemoryRange,
    pub __out_: *mut MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_cd9a {
    pub __in_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub __out_: *mut ImplicitLifetimeNonTrivialConstructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_551b {
    pub __in_: *mut NonTrivial_i32,
    pub __out_: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_dff9 {
    pub __in_: *mut DirectHandleUnchecked_HeapNumber,
    pub __out_: *mut DirectHandleUnchecked_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Float32_ptr_Float32_ptr {
    pub __in_: *mut Float32,
    pub __out_: *mut Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a2c0 {
    pub __in_: *mut Handle_FixedArray,
    pub __out_: *mut Handle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_49a1 {
    pub __in_: *const *mut HeapEntry,
    pub __out_: *mut *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6c2f {
    pub __in_: *mut *mut *mut FrameStateDescriptor,
    pub __out_: *mut *mut *mut FrameStateDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1728 {
    pub __in_: *mut *mut *mut Instruction,
    pub __out_: *mut *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_62bd {
    pub __in_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_60e2 {
    pub __in_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d6c7 {
    pub __in_: *mut *mut SnapshotTable_i32_SnapshotData,
    pub __out_: *mut *mut SnapshotTable_i32_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_a59f {
    pub __in_: *mut *mut SnapshotTableEntry_bool_KeyData,
    pub __out_: *mut *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f862 {
    pub __in_: *mut *mut SnapshotTableEntry_i32_Data,
    pub __out_: *mut *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d3f4 {
    pub __in_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    pub __out_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_5aa3 {
    pub __in_: *mut *mut KnaMap_i32_i32_4_LeafNode,
    pub __out_: *mut *mut KnaMap_i32_i32_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d324 {
    pub __in_: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_e8e4 {
    pub __in_: *mut *mut KnaMap_i32_i32_LeafNode,
    pub __out_: *mut *mut KnaMap_i32_i32_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4e23 {
    pub __in_: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_i32_i32_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_0c29 {
    pub __in_: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub __out_: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8bcc {
    pub __in_: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_da6b {
    pub __in_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub __out_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4008 {
    pub __in_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_LeafNode_ptr_ptr_a3d3 {
    pub __in_: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub __out_: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6658 {
    pub __in_: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub __out_: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    pub __in_: *const *mut Node,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    pub __in_: *mut FuzzBinopOp,
    pub __out_: *mut FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_GenericKind_ptr_GenericKind_ptr {
    pub __in_: *mut GenericKind,
    pub __out_: *mut GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmOpcode_ptr_WasmOpcode_ptr {
    pub __in_: *mut WasmOpcode,
    pub __out_: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmValue_ptr_WasmValue_ptr {
    pub __in_: *mut WasmValue,
    pub __out_: *mut WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_FieldType_ptr_FieldType_ptr {
    pub __in_: *mut FieldType,
    pub __out_: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Module_ptr_Module_ptr {
    pub __in_: *mut Module,
    pub __out_: *mut Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8e86 {
    pub __in_: *mut RecursionGroup,
    pub __out_: *mut RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_SubType_ptr_SubType_ptr {
    pub __in_: *mut SubType,
    pub __out_: *mut SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ValType_ptr_ValType_ptr {
    pub __in_: *mut ValType,
    pub __out_: *mut ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_void_ptr_ptr_void_ptr_ptr {
    pub __in_: *mut *mut rt::c_void,
    pub __out_: *mut *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_void_ptr_ptr_void_ptr_ptr {
    pub __in_: *const *mut rt::c_void,
    pub __out_: *mut *mut rt::c_void,
}
