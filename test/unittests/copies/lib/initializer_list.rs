// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::v8_local_handle::{Local_Context, Local_String_};
use crate::lib::__utility::pair::{pair_const_i8_ptr_const_i8_ptr, pair_i32_i32};
use crate::lib::__vector::vector::vector_string;
use crate::lib::json::value::Value;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder_8166};
use crate::src::codegen::x64::assembler_x64::RoundingMode;
use crate::src::common::globals::SaveFPRegsMode;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand};
use crate::src::compiler::turboshaft::index::V_Word32;
use crate::src::compiler::turboshaft::operations::ComparisonOp_Kind;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__utility::pair::pair_const_i32_i32;
use crate::src::copies::lib::array::{array_u8_32, array_usize_4};
use crate::src::copies::lib::initializer_list::{
    initializer_list_AddressRegion, initializer_list_MachineType, initializer_list_bool, initializer_list_const_u8,
    initializer_list_i32, initializer_list_u8, initializer_list_void_ptr,
};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::DirectHandle_String_;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::property_details::{PropertyCellType, PropertyConstness, PropertyKind};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::regexp::special_case::CaseFolding_Mode;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{IndependentHeapType, Nullability};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::{AddressType, WasmModule};
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::base::vlq_base64_unittest::ExpectedVLQBase64Result;
use crate::test_::unittests::compiler::code_generator_unittest::{
    CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind,
    CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_3bd7, pair_ValueType_bool, pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4,
    pair_const_UseCounterFeature_i32, pair_string_ByteSize, pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::tuple::{tuple_const_i8_ptr_i32, tuple_i32_i32_vector_u8_bool};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_bool_KeyData_Snapshot, SnapshotTable_i32_Snapshot,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::interpreter::interpreter_unittest::{
    InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType,
    InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString,
};
use crate::test_::unittests::objects::field_type_tracking_unittest::UpdateDirectionCheck;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotSourceScopeData;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_CycleKind_ee2e7 {
    pub __begin_: *const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_CycleKind_3163b {
    pub __begin_: *const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_GenerationLimit {
    pub __begin_: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Value_a2e39 {
    pub __begin_: *const Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_OldLimit {
    pub __begin_: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_StringType {
    pub __begin_: *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_TestCase_c6583 {
    pub __begin_: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_TestCase_a04d9 {
    pub __begin_: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_TestCase_94462 {
    pub __begin_: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_TestCase_027be {
    pub __begin_: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WhichSideString {
    pub __begin_: *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_YoungLimit {
    pub __begin_: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_d56c {
    pub __begin_: *const *const SnapshotSourceScopeData,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CustomSpaceIndex {
    pub __begin_: *const CustomSpaceIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Edge {
    pub __begin_: *const RegexpDFA_Edge,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ASTNode {
    pub __begin_: *const ASTNode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_i16 {
    pub __begin_: *const i16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_i8 {
    pub __begin_: *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_f64_8 {
    pub __begin_: *const array_f64_8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_f32_16 {
    pub __begin_: *const array_f32_16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_f32_8 {
    pub __begin_: *const array_f32_8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_i16_16 {
    pub __begin_: *const array_i16_16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_i8_32 {
    pub __begin_: *const array_i8_32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_u8_32 {
    pub __begin_: *const array_u8_32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_usize_12 {
    pub __begin_: *const array_usize_12,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_usize_4 {
    pub __begin_: *const array_usize_4,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_usize_8 {
    pub __begin_: *const array_usize_8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_array_u16_16 {
    pub __begin_: *const array_u16_16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_const_i8_ptr_const_i8_ptr {
    pub __begin_: *const pair_const_i8_ptr_const_i8_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_const_i32_i32 {
    pub __begin_: *const pair_const_i32_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_const_UseCounterFeature_i32 {
    pub __begin_: *const pair_const_UseCounterFeature_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_51ba {
    pub __begin_: *const pair_const_MachineRepresentation_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ae3b {
    pub __begin_: *const pair_const_ShuffleKey_6bb4,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_i32_i32 {
    pub __begin_: *const pair_i32_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_string_usize {
    pub __begin_: *const pair_string_usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_string_ByteSize {
    pub __begin_: *const pair_string_ByteSize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_vector_i32_vector_i32 {
    pub __begin_: *const pair_vector_i32_vector_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_7ed4 {
    pub __begin_: *const pair_3bd7,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_ValueType_bool {
    pub __begin_: *const pair_ValueType_bool,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_tuple_const_i8_ptr_i32 {
    pub __begin_: *const tuple_const_i8_ptr_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_tuple_i32_i32_vector_u8_bool {
    pub __begin_: *const tuple_i32_i32_vector_u8_bool,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_vector_string {
    pub __begin_: *const vector_string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_DefaultExportKind {
    pub __begin_: *const DefaultExportKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_DriverActionKind {
    pub __begin_: *const DriverActionKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_EdgeKind {
    pub __begin_: *const EdgeKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_OpKind {
    pub __begin_: *const OpKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SyntheticModuleKind {
    pub __begin_: *const SyntheticModuleKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ThenSettleKind {
    pub __begin_: *const ThenSettleKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WrapperKind {
    pub __begin_: *const WrapperKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Local_Context {
    pub __begin_: *const Local_Context,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Local_String_ {
    pub __begin_: *const Local_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_NonTrivial_i32 {
    pub __begin_: *const NonTrivial_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ExpectedVLQBase64Result {
    pub __begin_: *const ExpectedVLQBase64Result,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SharedFlag {
    pub __begin_: *const SharedFlag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Location {
    pub __begin_: *const Location,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ScopeType {
    pub __begin_: *const ScopeIterator_ScopeType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ObjectRequest {
    pub __begin_: *const InnerPointerResolutionTest_ObjectRequest,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CopyAssignable {
    pub __begin_: *const CopyAssignable,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CpuFeature {
    pub __begin_: *const CpuFeature,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_DirectHandle_String_ {
    pub __begin_: *const DirectHandle_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FlagAndName {
    pub __begin_: *const FlagAndName,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Float32 {
    pub __begin_: *const Float32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_HeapEntry_ptr {
    pub __begin_: *const *mut HeapEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MicrotaskQueueTestConfig {
    pub __begin_: *const MicrotaskQueueTestConfig,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MoveAssignable {
    pub __begin_: *const MoveAssignable,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_NotAssignable {
    pub __begin_: *const NotAssignable,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_NumberFormatSpan {
    pub __begin_: *const NumberFormatSpan,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_PropertyCellType {
    pub __begin_: *const PropertyCellType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_PropertyConstness {
    pub __begin_: *const PropertyConstness,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_PropertyKind {
    pub __begin_: *const PropertyKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_RegListBase_Register {
    pub __begin_: *const RegListBase_Register,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_RegListBase_XMMRegister {
    pub __begin_: *const RegListBase_XMMRegister,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_RoundingMode {
    pub __begin_: *const RoundingMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FunctionId {
    pub __begin_: *const Runtime_FunctionId,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SaveFPRegsMode {
    pub __begin_: *const SaveFPRegsMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FunctionSig_ptr {
    pub __begin_: *const *mut FunctionSig,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_24ea {
    pub __begin_: *const *mut SignatureBuilder_8166,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SnapshotSpace {
    pub __begin_: *const SnapshotSpace,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Trivial {
    pub __begin_: *const Trivial,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_AllocatedOperand {
    pub __begin_: *const AllocatedOperand,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ConstantOperand {
    pub __begin_: *const ConstantOperand,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_InstructionOperand {
    pub __begin_: *const InstructionOperand,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WriteBarrierKind {
    pub __begin_: *const WriteBarrierKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Kind {
    pub __begin_: *const ComparisonOp_Kind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Float32Type {
    pub __begin_: *const Float32Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Float64Type {
    pub __begin_: *const Float64Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_6f237 {
    pub __begin_: *const SnapshotTable_bool_KeyData_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_fd8be {
    pub __begin_: *const SnapshotTable_i32_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_V_Word32 {
    pub __begin_: *const V_Word32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Word32Type {
    pub __begin_: *const Word32Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Word64Type {
    pub __begin_: *const Word64Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_UpdateDirectionCheck {
    pub __begin_: *const UpdateDirectionCheck,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Mode {
    pub __begin_: *const CaseFolding_Mode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Flag {
    pub __begin_: *const Flag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Node_ptr {
    pub __begin_: *const *mut Node,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BreakPoint {
    pub __begin_: *const BreakHandler_BreakPoint,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BreakpointValues {
    pub __begin_: *const CollectValuesBreakHandler_BreakpointValues,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_DebugSideTableEntry {
    pub __begin_: *const DebugSideTableEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_AddressType {
    pub __begin_: *const AddressType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CompileType {
    pub __begin_: *const CompileType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Value_51392 {
    pub __begin_: *const DebugSideTable_Entry_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FuzzExtMulPairwiseTree {
    pub __begin_: *const FuzzExtMulPairwiseTree,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_IndependentHeapType {
    pub __begin_: *const IndependentHeapType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Nullability {
    pub __begin_: *const Nullability,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TrapHandlerStyle {
    pub __begin_: *const TrapHandlerStyle,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WasmCodeRange {
    pub __begin_: *const WasmCodeRange,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WasmModule_ptr {
    pub __begin_: *const *mut WasmModule,
    pub __size_: usize,
}

impl initializer_list_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<bool>(), __size_: 0 } }
}

impl initializer_list_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<u8>(), __size_: 0 } }
}

impl initializer_list_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<i32>(), __size_: 0 } }
}

impl initializer_list_pair_ValueType_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<pair_ValueType_bool>(), __size_: 0 } }
}

impl initializer_list_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<u8>(), __size_: 0 } }
}

impl initializer_list_AddressRegion {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<AddressRegion>(), __size_: 0 } }
}

impl initializer_list_Location {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Location>(), __size_: 0 } }
}

impl initializer_list_Float32Type {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Float32Type>(), __size_: 0 } }
}

impl initializer_list_Float64Type {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Float64Type>(), __size_: 0 } }
}

impl std__initializer_list_Snapshot_6f237 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null::<SnapshotTable_bool_KeyData_Snapshot>(), __size_: 0 }
    }
}

impl std__initializer_list_Snapshot_fd8be {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<SnapshotTable_i32_Snapshot>(), __size_: 0 } }
}

impl initializer_list_Word32Type {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Word32Type>(), __size_: 0 } }
}

impl initializer_list_Word64Type {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<Word64Type>(), __size_: 0 } }
}

impl std__initializer_list_Value_51392 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<DebugSideTable_Entry_Value>(), __size_: 0 } }
}

impl initializer_list_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*mut rt::c_void>(), __size_: 0 } }
}

impl initializer_list_GenerationLimit {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Value_a2e39 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_OldLimit {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_TestCase_94462 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_TestCase_a04d9 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_TestCase_c6583 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_TestCase_027be {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_YoungLimit {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_d56c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CustomSpaceIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Edge {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ASTNode {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_i16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_f64_8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_f32_16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_f32_8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_i16_16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_i8_32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_u8_32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_usize_12 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_usize_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_usize_8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_array_u16_16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_i32_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_string_usize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_string_ByteSize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_7ed4 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_ValueType_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_vector_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_DefaultExportKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_DriverActionKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_EdgeKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_OpKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_SyntheticModuleKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ThenSettleKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_WrapperKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Local_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_NonTrivial_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_SharedFlag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ScopeType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ObjectRequest {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CopyAssignable {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_DirectHandle_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FlagAndName {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Float32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_HeapEntry_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MachineType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MoveAssignable {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_NotAssignable {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_NumberFormatSpan {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FunctionId {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Trivial {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_AllocatedOperand {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ConstantOperand {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_InstructionOperand {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_WriteBarrierKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Float32Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Float64Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_6f237 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_fd8be {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_V_Word32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Word32Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Word64Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_BreakPoint {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_BreakpointValues {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_DebugSideTableEntry {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_AddressType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CompileType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Value_51392 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Nullability {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TrapHandlerStyle {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_WasmCodeRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_CycleKind_ee2e7 {
    #[inline]
    pub unsafe fn begin(self) -> *const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind {
        self.__begin_
    }
}

impl std__initializer_list_CycleKind_3163b {
    #[inline]
    pub unsafe fn begin(self) -> *const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind { self.__begin_ }
}

impl initializer_list_GenerationLimit {
    #[inline]
    pub unsafe fn begin(self) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit { self.__begin_ }
}

impl std__initializer_list_Value_a2e39 {
    #[inline]
    pub unsafe fn begin(self) -> *const Value { self.__begin_ }
}

impl initializer_list_OldLimit {
    #[inline]
    pub unsafe fn begin(self) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        self.__begin_
    }
}

impl initializer_list_StringType {
    #[inline]
    pub unsafe fn begin(self) -> *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType {
        self.__begin_
    }
}

impl std__initializer_list_TestCase_c6583 {
    #[inline]
    pub unsafe fn begin(self) -> *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase { self.__begin_ }
}

impl std__initializer_list_TestCase_a04d9 {
    #[inline]
    pub unsafe fn begin(self) -> *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase { self.__begin_ }
}

impl std__initializer_list_TestCase_94462 {
    #[inline]
    pub unsafe fn begin(self) -> *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase { self.__begin_ }
}

impl std__initializer_list_TestCase_027be {
    #[inline]
    pub unsafe fn begin(self) -> *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase { self.__begin_ }
}

impl initializer_list_WhichSideString {
    #[inline]
    pub unsafe fn begin(self) -> *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString {
        self.__begin_
    }
}

impl initializer_list_YoungLimit {
    #[inline]
    pub unsafe fn begin(self) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        self.__begin_
    }
}

impl initializer_list_d56c {
    #[inline]
    pub unsafe fn begin(self) -> *const *const SnapshotSourceScopeData { self.__begin_ }
}

impl initializer_list_CustomSpaceIndex {
    #[inline]
    pub unsafe fn begin(self) -> *const CustomSpaceIndex { self.__begin_ }
}

impl initializer_list_Edge {
    #[inline]
    pub unsafe fn begin(self) -> *const RegexpDFA_Edge { self.__begin_ }
}

impl initializer_list_ASTNode {
    #[inline]
    pub unsafe fn begin(self) -> *const ASTNode { self.__begin_ }
}

impl initializer_list_i16 {
    #[inline]
    pub unsafe fn begin(self) -> *const i16 { self.__begin_ }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn begin(self) -> *const i8 { self.__begin_ }
}

impl initializer_list_array_f64_8 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_f64_8 { self.__begin_ }
}

impl initializer_list_array_f32_16 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_f32_16 { self.__begin_ }
}

impl initializer_list_array_f32_8 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_f32_8 { self.__begin_ }
}

impl initializer_list_array_i16_16 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_i16_16 { self.__begin_ }
}

impl initializer_list_array_i8_32 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_i8_32 { self.__begin_ }
}

impl initializer_list_array_u8_32 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_u8_32 { self.__begin_ }
}

impl initializer_list_array_usize_12 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_usize_12 { self.__begin_ }
}

impl initializer_list_array_usize_4 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_usize_4 { self.__begin_ }
}

impl initializer_list_array_usize_8 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_usize_8 { self.__begin_ }
}

impl initializer_list_array_u16_16 {
    #[inline]
    pub unsafe fn begin(self) -> *const array_u16_16 { self.__begin_ }
}

impl initializer_list_pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_i8_ptr_const_i8_ptr { self.__begin_ }
}

impl initializer_list_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_i32_i32 { self.__begin_ }
}

impl initializer_list_pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_UseCounterFeature_i32 { self.__begin_ }
}

impl initializer_list_51ba {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_MachineRepresentation_i32 { self.__begin_ }
}

impl initializer_list_ae3b {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_const_ShuffleKey_6bb4 { self.__begin_ }
}

impl initializer_list_pair_i32_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_i32_i32 { self.__begin_ }
}

impl initializer_list_pair_string_usize {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_string_usize { self.__begin_ }
}

impl initializer_list_pair_string_ByteSize {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_string_ByteSize { self.__begin_ }
}

impl initializer_list_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_vector_i32_vector_i32 { self.__begin_ }
}

impl initializer_list_7ed4 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_3bd7 { self.__begin_ }
}

impl initializer_list_pair_ValueType_bool {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_ValueType_bool { self.__begin_ }
}

impl initializer_list_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_const_i8_ptr_i32 { self.__begin_ }
}

impl initializer_list_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_i32_i32_vector_u8_bool { self.__begin_ }
}

impl initializer_list_vector_string {
    #[inline]
    pub unsafe fn begin(self) -> *const vector_string { self.__begin_ }
}

impl initializer_list_DefaultExportKind {
    #[inline]
    pub unsafe fn begin(self) -> *const DefaultExportKind { self.__begin_ }
}

impl initializer_list_DriverActionKind {
    #[inline]
    pub unsafe fn begin(self) -> *const DriverActionKind { self.__begin_ }
}

impl initializer_list_EdgeKind {
    #[inline]
    pub unsafe fn begin(self) -> *const EdgeKind { self.__begin_ }
}

impl initializer_list_OpKind {
    #[inline]
    pub unsafe fn begin(self) -> *const OpKind { self.__begin_ }
}

impl initializer_list_SyntheticModuleKind {
    #[inline]
    pub unsafe fn begin(self) -> *const SyntheticModuleKind { self.__begin_ }
}

impl initializer_list_ThenSettleKind {
    #[inline]
    pub unsafe fn begin(self) -> *const ThenSettleKind { self.__begin_ }
}

impl initializer_list_WrapperKind {
    #[inline]
    pub unsafe fn begin(self) -> *const WrapperKind { self.__begin_ }
}

impl initializer_list_Local_Context {
    #[inline]
    pub unsafe fn begin(self) -> *const Local_Context { self.__begin_ }
}

impl initializer_list_Local_String_ {
    #[inline]
    pub unsafe fn begin(self) -> *const Local_String_ { self.__begin_ }
}

impl initializer_list_NonTrivial_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const NonTrivial_i32 { self.__begin_ }
}

impl initializer_list_ExpectedVLQBase64Result {
    #[inline]
    pub unsafe fn begin(self) -> *const ExpectedVLQBase64Result { self.__begin_ }
}

impl initializer_list_SharedFlag {
    #[inline]
    pub unsafe fn begin(self) -> *const SharedFlag { self.__begin_ }
}

impl initializer_list_Location {
    #[inline]
    pub unsafe fn begin(self) -> *const Location { self.__begin_ }
}

impl initializer_list_ScopeType {
    #[inline]
    pub unsafe fn begin(self) -> *const ScopeIterator_ScopeType { self.__begin_ }
}

impl initializer_list_ObjectRequest {
    #[inline]
    pub unsafe fn begin(self) -> *const InnerPointerResolutionTest_ObjectRequest { self.__begin_ }
}

impl initializer_list_CopyAssignable {
    #[inline]
    pub unsafe fn begin(self) -> *const CopyAssignable { self.__begin_ }
}

impl initializer_list_CpuFeature {
    #[inline]
    pub unsafe fn begin(self) -> *const CpuFeature { self.__begin_ }
}

impl initializer_list_DirectHandle_String_ {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_String_ { self.__begin_ }
}

impl initializer_list_FlagAndName {
    #[inline]
    pub unsafe fn begin(self) -> *const FlagAndName { self.__begin_ }
}

impl initializer_list_Float32 {
    #[inline]
    pub unsafe fn begin(self) -> *const Float32 { self.__begin_ }
}

impl initializer_list_HeapEntry_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut HeapEntry { self.__begin_ }
}

impl initializer_list_MicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn begin(self) -> *const MicrotaskQueueTestConfig { self.__begin_ }
}

impl initializer_list_MoveAssignable {
    #[inline]
    pub unsafe fn begin(self) -> *const MoveAssignable { self.__begin_ }
}

impl initializer_list_NotAssignable {
    #[inline]
    pub unsafe fn begin(self) -> *const NotAssignable { self.__begin_ }
}

impl initializer_list_NumberFormatSpan {
    #[inline]
    pub unsafe fn begin(self) -> *const NumberFormatSpan { self.__begin_ }
}

impl initializer_list_PropertyCellType {
    #[inline]
    pub unsafe fn begin(self) -> *const PropertyCellType { self.__begin_ }
}

impl initializer_list_PropertyConstness {
    #[inline]
    pub unsafe fn begin(self) -> *const PropertyConstness { self.__begin_ }
}

impl initializer_list_PropertyKind {
    #[inline]
    pub unsafe fn begin(self) -> *const PropertyKind { self.__begin_ }
}

impl initializer_list_RegListBase_Register {
    #[inline]
    pub unsafe fn begin(self) -> *const RegListBase_Register { self.__begin_ }
}

impl initializer_list_RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn begin(self) -> *const RegListBase_XMMRegister { self.__begin_ }
}

impl initializer_list_RoundingMode {
    #[inline]
    pub unsafe fn begin(self) -> *const RoundingMode { self.__begin_ }
}

impl initializer_list_FunctionId {
    #[inline]
    pub unsafe fn begin(self) -> *const Runtime_FunctionId { self.__begin_ }
}

impl initializer_list_SaveFPRegsMode {
    #[inline]
    pub unsafe fn begin(self) -> *const SaveFPRegsMode { self.__begin_ }
}

impl initializer_list_FunctionSig_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut FunctionSig { self.__begin_ }
}

impl initializer_list_24ea {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut SignatureBuilder_8166 { self.__begin_ }
}

impl initializer_list_SnapshotSpace {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotSpace { self.__begin_ }
}

impl initializer_list_Trivial {
    #[inline]
    pub unsafe fn begin(self) -> *const Trivial { self.__begin_ }
}

impl initializer_list_AllocatedOperand {
    #[inline]
    pub unsafe fn begin(self) -> *const AllocatedOperand { self.__begin_ }
}

impl initializer_list_ConstantOperand {
    #[inline]
    pub unsafe fn begin(self) -> *const ConstantOperand { self.__begin_ }
}

impl initializer_list_InstructionOperand {
    #[inline]
    pub unsafe fn begin(self) -> *const InstructionOperand { self.__begin_ }
}

impl initializer_list_WriteBarrierKind {
    #[inline]
    pub unsafe fn begin(self) -> *const WriteBarrierKind { self.__begin_ }
}

impl initializer_list_Kind {
    #[inline]
    pub unsafe fn begin(self) -> *const ComparisonOp_Kind { self.__begin_ }
}

impl initializer_list_Float32Type {
    #[inline]
    pub unsafe fn begin(self) -> *const Float32Type { self.__begin_ }
}

impl initializer_list_Float64Type {
    #[inline]
    pub unsafe fn begin(self) -> *const Float64Type { self.__begin_ }
}

impl std__initializer_list_Snapshot_6f237 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_bool_KeyData_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_fd8be {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_i32_Snapshot { self.__begin_ }
}

impl initializer_list_V_Word32 {
    #[inline]
    pub unsafe fn begin(self) -> *const V_Word32 { self.__begin_ }
}

impl initializer_list_Word32Type {
    #[inline]
    pub unsafe fn begin(self) -> *const Word32Type { self.__begin_ }
}

impl initializer_list_Word64Type {
    #[inline]
    pub unsafe fn begin(self) -> *const Word64Type { self.__begin_ }
}

impl initializer_list_UpdateDirectionCheck {
    #[inline]
    pub unsafe fn begin(self) -> *const UpdateDirectionCheck { self.__begin_ }
}

impl initializer_list_Mode {
    #[inline]
    pub unsafe fn begin(self) -> *const CaseFolding_Mode { self.__begin_ }
}

impl initializer_list_Flag {
    #[inline]
    pub unsafe fn begin(self) -> *const Flag { self.__begin_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Node { self.__begin_ }
}

impl initializer_list_BreakPoint {
    #[inline]
    pub unsafe fn begin(self) -> *const BreakHandler_BreakPoint { self.__begin_ }
}

impl initializer_list_BreakpointValues {
    #[inline]
    pub unsafe fn begin(self) -> *const CollectValuesBreakHandler_BreakpointValues { self.__begin_ }
}

impl initializer_list_DebugSideTableEntry {
    #[inline]
    pub unsafe fn begin(self) -> *const DebugSideTableEntry { self.__begin_ }
}

impl initializer_list_AddressType {
    #[inline]
    pub unsafe fn begin(self) -> *const AddressType { self.__begin_ }
}

impl initializer_list_CompileType {
    #[inline]
    pub unsafe fn begin(self) -> *const CompileType { self.__begin_ }
}

impl std__initializer_list_Value_51392 {
    #[inline]
    pub unsafe fn begin(self) -> *const DebugSideTable_Entry_Value { self.__begin_ }
}

impl initializer_list_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn begin(self) -> *const FuzzExtMulPairwiseTree { self.__begin_ }
}

impl initializer_list_IndependentHeapType {
    #[inline]
    pub unsafe fn begin(self) -> *const IndependentHeapType { self.__begin_ }
}

impl initializer_list_Nullability {
    #[inline]
    pub unsafe fn begin(self) -> *const Nullability { self.__begin_ }
}

impl initializer_list_TrapHandlerStyle {
    #[inline]
    pub unsafe fn begin(self) -> *const TrapHandlerStyle { self.__begin_ }
}

impl initializer_list_WasmCodeRange {
    #[inline]
    pub unsafe fn begin(self) -> *const WasmCodeRange { self.__begin_ }
}

impl initializer_list_WasmModule_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut WasmModule { self.__begin_ }
}

impl std__initializer_list_CycleKind_ee2e7 {
    #[inline]
    pub unsafe fn end(self) -> *const CodeGeneratorTest_GapMoveCycleMixedGpRep_Test_TestBody_CycleKind {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_CycleKind_3163b {
    #[inline]
    pub unsafe fn end(self) -> *const CodeGeneratorTest_GapMoveCycleMixedRep_Test_TestBody_CycleKind {
        self.__begin_.add(self.__size_)
    }
}

impl initializer_list_GenerationLimit {
    #[inline]
    pub unsafe fn end(self) -> *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_Value_a2e39 {
    #[inline]
    pub unsafe fn end(self) -> *const Value { self.__begin_.add(self.__size_) }
}

impl initializer_list_OldLimit {
    #[inline]
    pub unsafe fn end(self) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit {
        self.__begin_.add(self.__size_)
    }
}

impl initializer_list_StringType {
    #[inline]
    pub unsafe fn end(self) -> *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_StringType {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_TestCase_c6583 {
    #[inline]
    pub unsafe fn end(self) -> *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_TestCase_a04d9 {
    #[inline]
    pub unsafe fn end(self) -> *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_TestCase_94462 {
    #[inline]
    pub unsafe fn end(self) -> *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
        self.__begin_.add(self.__size_)
    }
}

impl std__initializer_list_TestCase_027be {
    #[inline]
    pub unsafe fn end(self) -> *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
        self.__begin_.add(self.__size_)
    }
}

impl initializer_list_WhichSideString {
    #[inline]
    pub unsafe fn end(self) -> *const InterpreterTest_InterpreterMixedComparisons_Test_TestBody_WhichSideString {
        self.__begin_.add(self.__size_)
    }
}

impl initializer_list_YoungLimit {
    #[inline]
    pub unsafe fn end(self) -> *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit {
        self.__begin_.add(self.__size_)
    }
}

impl initializer_list_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const u8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_d56c {
    #[inline]
    pub unsafe fn end(self) -> *const *const SnapshotSourceScopeData { self.__begin_.add(self.__size_) }
}

impl initializer_list_CustomSpaceIndex {
    #[inline]
    pub unsafe fn end(self) -> *const CustomSpaceIndex { self.__begin_.add(self.__size_) }
}

impl initializer_list_Edge {
    #[inline]
    pub unsafe fn end(self) -> *const RegexpDFA_Edge { self.__begin_.add(self.__size_) }
}

impl initializer_list_ASTNode {
    #[inline]
    pub unsafe fn end(self) -> *const ASTNode { self.__begin_.add(self.__size_) }
}

impl initializer_list_i16 {
    #[inline]
    pub unsafe fn end(self) -> *const i16 { self.__begin_.add(self.__size_) }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn end(self) -> *const i8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_f64_8 {
    #[inline]
    pub unsafe fn end(self) -> *const array_f64_8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_f32_16 {
    #[inline]
    pub unsafe fn end(self) -> *const array_f32_16 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_f32_8 {
    #[inline]
    pub unsafe fn end(self) -> *const array_f32_8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_i16_16 {
    #[inline]
    pub unsafe fn end(self) -> *const array_i16_16 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_i8_32 {
    #[inline]
    pub unsafe fn end(self) -> *const array_i8_32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_u8_32 {
    #[inline]
    pub unsafe fn end(self) -> *const array_u8_32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_usize_12 {
    #[inline]
    pub unsafe fn end(self) -> *const array_usize_12 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_usize_4 {
    #[inline]
    pub unsafe fn end(self) -> *const array_usize_4 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_usize_8 {
    #[inline]
    pub unsafe fn end(self) -> *const array_usize_8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_array_u16_16 {
    #[inline]
    pub unsafe fn end(self) -> *const array_u16_16 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_i8_ptr_const_i8_ptr { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_i32_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_UseCounterFeature_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_51ba {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_MachineRepresentation_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_ae3b {
    #[inline]
    pub unsafe fn end(self) -> *const pair_const_ShuffleKey_6bb4 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_i32_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_i32_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_string_usize {
    #[inline]
    pub unsafe fn end(self) -> *const pair_string_usize { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_string_ByteSize {
    #[inline]
    pub unsafe fn end(self) -> *const pair_string_ByteSize { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_vector_i32_vector_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_7ed4 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_3bd7 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_ValueType_bool {
    #[inline]
    pub unsafe fn end(self) -> *const pair_ValueType_bool { self.__begin_.add(self.__size_) }
}

impl initializer_list_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_const_i8_ptr_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_i32_i32_vector_u8_bool { self.__begin_.add(self.__size_) }
}

impl initializer_list_vector_string {
    #[inline]
    pub unsafe fn end(self) -> *const vector_string { self.__begin_.add(self.__size_) }
}

impl initializer_list_DefaultExportKind {
    #[inline]
    pub unsafe fn end(self) -> *const DefaultExportKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_DriverActionKind {
    #[inline]
    pub unsafe fn end(self) -> *const DriverActionKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_EdgeKind {
    #[inline]
    pub unsafe fn end(self) -> *const EdgeKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_OpKind {
    #[inline]
    pub unsafe fn end(self) -> *const OpKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_SyntheticModuleKind {
    #[inline]
    pub unsafe fn end(self) -> *const SyntheticModuleKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_ThenSettleKind {
    #[inline]
    pub unsafe fn end(self) -> *const ThenSettleKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_WrapperKind {
    #[inline]
    pub unsafe fn end(self) -> *const WrapperKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_Local_Context {
    #[inline]
    pub unsafe fn end(self) -> *const Local_Context { self.__begin_.add(self.__size_) }
}

impl initializer_list_Local_String_ {
    #[inline]
    pub unsafe fn end(self) -> *const Local_String_ { self.__begin_.add(self.__size_) }
}

impl initializer_list_NonTrivial_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const NonTrivial_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_ExpectedVLQBase64Result {
    #[inline]
    pub unsafe fn end(self) -> *const ExpectedVLQBase64Result { self.__begin_.add(self.__size_) }
}

impl initializer_list_SharedFlag {
    #[inline]
    pub unsafe fn end(self) -> *const SharedFlag { self.__begin_.add(self.__size_) }
}

impl initializer_list_Location {
    #[inline]
    pub unsafe fn end(self) -> *const Location { self.__begin_.add(self.__size_) }
}

impl initializer_list_ScopeType {
    #[inline]
    pub unsafe fn end(self) -> *const ScopeIterator_ScopeType { self.__begin_.add(self.__size_) }
}

impl initializer_list_ObjectRequest {
    #[inline]
    pub unsafe fn end(self) -> *const InnerPointerResolutionTest_ObjectRequest { self.__begin_.add(self.__size_) }
}

impl initializer_list_CopyAssignable {
    #[inline]
    pub unsafe fn end(self) -> *const CopyAssignable { self.__begin_.add(self.__size_) }
}

impl initializer_list_CpuFeature {
    #[inline]
    pub unsafe fn end(self) -> *const CpuFeature { self.__begin_.add(self.__size_) }
}

impl initializer_list_FlagAndName {
    #[inline]
    pub unsafe fn end(self) -> *const FlagAndName { self.__begin_.add(self.__size_) }
}

impl initializer_list_Float32 {
    #[inline]
    pub unsafe fn end(self) -> *const Float32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_HeapEntry_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut HeapEntry { self.__begin_.add(self.__size_) }
}

impl initializer_list_MachineType {
    #[inline]
    pub unsafe fn end(self) -> *const MachineType { self.__begin_.add(self.__size_) }
}

impl initializer_list_MicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn end(self) -> *const MicrotaskQueueTestConfig { self.__begin_.add(self.__size_) }
}

impl initializer_list_MoveAssignable {
    #[inline]
    pub unsafe fn end(self) -> *const MoveAssignable { self.__begin_.add(self.__size_) }
}

impl initializer_list_NotAssignable {
    #[inline]
    pub unsafe fn end(self) -> *const NotAssignable { self.__begin_.add(self.__size_) }
}

impl initializer_list_NumberFormatSpan {
    #[inline]
    pub unsafe fn end(self) -> *const NumberFormatSpan { self.__begin_.add(self.__size_) }
}

impl initializer_list_PropertyCellType {
    #[inline]
    pub unsafe fn end(self) -> *const PropertyCellType { self.__begin_.add(self.__size_) }
}

impl initializer_list_PropertyConstness {
    #[inline]
    pub unsafe fn end(self) -> *const PropertyConstness { self.__begin_.add(self.__size_) }
}

impl initializer_list_PropertyKind {
    #[inline]
    pub unsafe fn end(self) -> *const PropertyKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_RegListBase_Register {
    #[inline]
    pub unsafe fn end(self) -> *const RegListBase_Register { self.__begin_.add(self.__size_) }
}

impl initializer_list_RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn end(self) -> *const RegListBase_XMMRegister { self.__begin_.add(self.__size_) }
}

impl initializer_list_RoundingMode {
    #[inline]
    pub unsafe fn end(self) -> *const RoundingMode { self.__begin_.add(self.__size_) }
}

impl initializer_list_FunctionId {
    #[inline]
    pub unsafe fn end(self) -> *const Runtime_FunctionId { self.__begin_.add(self.__size_) }
}

impl initializer_list_SaveFPRegsMode {
    #[inline]
    pub unsafe fn end(self) -> *const SaveFPRegsMode { self.__begin_.add(self.__size_) }
}

impl initializer_list_FunctionSig_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut FunctionSig { self.__begin_.add(self.__size_) }
}

impl initializer_list_24ea {
    #[inline]
    pub unsafe fn end(self) -> *const *mut SignatureBuilder_8166 { self.__begin_.add(self.__size_) }
}

impl initializer_list_SnapshotSpace {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotSpace { self.__begin_.add(self.__size_) }
}

impl initializer_list_Trivial {
    #[inline]
    pub unsafe fn end(self) -> *const Trivial { self.__begin_.add(self.__size_) }
}

impl initializer_list_AllocatedOperand {
    #[inline]
    pub unsafe fn end(self) -> *const AllocatedOperand { self.__begin_.add(self.__size_) }
}

impl initializer_list_ConstantOperand {
    #[inline]
    pub unsafe fn end(self) -> *const ConstantOperand { self.__begin_.add(self.__size_) }
}

impl initializer_list_InstructionOperand {
    #[inline]
    pub unsafe fn end(self) -> *const InstructionOperand { self.__begin_.add(self.__size_) }
}

impl initializer_list_WriteBarrierKind {
    #[inline]
    pub unsafe fn end(self) -> *const WriteBarrierKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_Kind {
    #[inline]
    pub unsafe fn end(self) -> *const ComparisonOp_Kind { self.__begin_.add(self.__size_) }
}

impl initializer_list_Float32Type {
    #[inline]
    pub unsafe fn end(self) -> *const Float32Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_Float64Type {
    #[inline]
    pub unsafe fn end(self) -> *const Float64Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_Word32Type {
    #[inline]
    pub unsafe fn end(self) -> *const Word32Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_Word64Type {
    #[inline]
    pub unsafe fn end(self) -> *const Word64Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_UpdateDirectionCheck {
    #[inline]
    pub unsafe fn end(self) -> *const UpdateDirectionCheck { self.__begin_.add(self.__size_) }
}

impl initializer_list_Mode {
    #[inline]
    pub unsafe fn end(self) -> *const CaseFolding_Mode { self.__begin_.add(self.__size_) }
}

impl initializer_list_Flag {
    #[inline]
    pub unsafe fn end(self) -> *const Flag { self.__begin_.add(self.__size_) }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Node { self.__begin_.add(self.__size_) }
}

impl initializer_list_BreakPoint {
    #[inline]
    pub unsafe fn end(self) -> *const BreakHandler_BreakPoint { self.__begin_.add(self.__size_) }
}

impl initializer_list_BreakpointValues {
    #[inline]
    pub unsafe fn end(self) -> *const CollectValuesBreakHandler_BreakpointValues { self.__begin_.add(self.__size_) }
}

impl initializer_list_DebugSideTableEntry {
    #[inline]
    pub unsafe fn end(self) -> *const DebugSideTableEntry { self.__begin_.add(self.__size_) }
}

impl initializer_list_AddressType {
    #[inline]
    pub unsafe fn end(self) -> *const AddressType { self.__begin_.add(self.__size_) }
}

impl initializer_list_CompileType {
    #[inline]
    pub unsafe fn end(self) -> *const CompileType { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_Value_51392 {
    #[inline]
    pub unsafe fn end(self) -> *const DebugSideTable_Entry_Value { self.__begin_.add(self.__size_) }
}

impl initializer_list_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn end(self) -> *const FuzzExtMulPairwiseTree { self.__begin_.add(self.__size_) }
}

impl initializer_list_IndependentHeapType {
    #[inline]
    pub unsafe fn end(self) -> *const IndependentHeapType { self.__begin_.add(self.__size_) }
}

impl initializer_list_Nullability {
    #[inline]
    pub unsafe fn end(self) -> *const Nullability { self.__begin_.add(self.__size_) }
}

impl initializer_list_TrapHandlerStyle {
    #[inline]
    pub unsafe fn end(self) -> *const TrapHandlerStyle { self.__begin_.add(self.__size_) }
}

impl initializer_list_WasmCodeRange {
    #[inline]
    pub unsafe fn end(self) -> *const WasmCodeRange { self.__begin_.add(self.__size_) }
}

impl initializer_list_WasmModule_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut WasmModule { self.__begin_.add(self.__size_) }
}

impl initializer_list_void_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut rt::c_void { self.__begin_.add(self.__size_) }
}
