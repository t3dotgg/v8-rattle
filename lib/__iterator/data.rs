// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{LocalVector_Value, Local_Value};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::small_vector::{
    SmallVector_223d, SmallVector_8784, SmallVector_Case_16, SmallVector_Handle_Map_8, SmallVector_Instr_32,
    SmallVector_Label_ptr_64, SmallVector_MachineType_32, SmallVector_MapRef_3,
    SmallVector_MapRef_4_ZoneAllocator_MapRef, SmallVector_MapRef_8_ZoneAllocator_MapRef, SmallVector_Node_ptr_1,
    SmallVector_Node_ptr_16, SmallVector_OpIndex_1, SmallVector_OpIndex_16,
    SmallVector_OpIndex_16_ZoneAllocator_OpIndex, SmallVector_OpIndex_2, SmallVector_OpIndex_32, SmallVector_OpIndex_4,
    SmallVector_OpIndex_4_ZoneAllocator_OpIndex, SmallVector_OpIndex_64, SmallVector_OpIndex_8,
    SmallVector_RegisterRepresentation_2, SmallVector_Snapshot_4, SmallVector_Snapshot_8, SmallVector_Type_4,
    SmallVector_UseCounterFeature_26, SmallVector_UseCounterFeature_8, SmallVector_V_Any_8, SmallVector_V_BigInt_2,
    SmallVector_V_Boolean_2, SmallVector_V_Float64_2, SmallVector_V_HeapObject_2, SmallVector_V_InternalizedString_2,
    SmallVector_V_Map_2, SmallVector_V_Number_2, SmallVector_V_Object_16, SmallVector_V_Object_2, SmallVector_V_Smi_2,
    SmallVector_V_String__2, SmallVector_V_Union_HeapNumber_Undefined_2, SmallVector_V_WasmFuncRef_2,
    SmallVector_V_Word32_2, SmallVector_V_Word64_2, SmallVector_ValueNode_ptr_16, SmallVector_ValueType_32,
    SmallVector_bool_8, SmallVector_f32_16, SmallVector_f64_16, SmallVector_u32_16, SmallVector_u32_8,
    SmallVector_u8_32, SmallVector_usize_16, SmallVector_usize_8,
};
use crate::src::base::unique_array::{
    UniqueArray_WasmDeoptEntry, UniqueArray_const_WasmCodeRange, UniqueArray_const_u8, UniqueArray_u32,
};
use crate::src::base::vector::{
    Vector_OpIndex, Vector_ValueNode_ptr, Vector_const_OpIndex, Vector_const_WasmCodeRange,
    Vector_const_WellKnownImport, Vector_const_i32, Vector_const_u16, Vector_const_u8, Vector_u8,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::WasmInliningPosition;
use crate::src::compiler::backend::register_allocator::{UseInterval, UseIntervalVector, UsePosition, UsePositionVector};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_Snapshot, SnapshotTable_8e6a_Snapshot, SnapshotTable_MapMaskAndOr_Snapshot,
    SnapshotTable_OpIndex_VariableData_Snapshot, SnapshotTable_Type_Snapshot, SnapshotTable_ValueNode_ptr_Snapshot,
    SnapshotTable_ValueType_Snapshot, SnapshotTable_bool_Snapshot, SnapshotTable_const_ValueNode_ptr_Snapshot,
    turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_UnpublishedWasmCode, vector_ValueType, vector_VirtualMemory, vector_WasmCode_ptr,
    vector_WasmCompilationResult, vector_WasmCompilationUnit, vector_WellKnownImport, vector_f32, vector_f64,
    vector_i32, vector_u32, vector_u8,
};
use crate::src::copies::lib::array::{
    array_DirectHandle_Object_1, array_DirectHandle_Object_2, array_MaybeRegisterRepresentation_0,
    array_MaybeRegisterRepresentation_1, array_MaybeRegisterRepresentation_2, array_MaybeRegisterRepresentation_3,
    array_MaybeRegisterRepresentation_4, array_RegisterRepresentation_0, array_RegisterRepresentation_1,
    array_RegisterRepresentation_2, array_RegisterRepresentation_3, array_i8_128, array_member_108, array_member_111,
    array_member_112, array_member_122, array_member_140, array_member_154, array_member_42, array_member_43,
    array_member_44, array_member_45, array_member_48, array_member_51, array_member_56, array_member_94,
    array_member_95,
};
use crate::src::copies::lib::span::span_const_u8;
use crate::src::handles::handles::{
    DirectHandleSmallVector_Object_8, DirectHandleVector_Object, DirectHandle_Map, DirectHandle_Object, Handle_Map,
    MapHandles,
};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_containers::{
    IntVector, SmallZoneVector_MapRef_4, SmallZoneVector_MapRef_8, SmallZoneVector_OpIndex_16,
    SmallZoneVector_OpIndex_4, ZoneVector_MapRef, ZoneVector_MaybeRegisterRepresentation, ZoneVector_OpIndex,
    ZoneVector_TrappingInstructionData, ZoneVector_UseInterval, ZoneVector_WasmInliningPosition, ZoneVector_u32,
    ZoneVector_u8, internal_ZoneVector_LoopInfo_d2fd3, internal_ZoneVector_Snapshot_1d13f,
    internal_ZoneVector_Snapshot_5999f, internal_ZoneVector_Snapshot_59d5b, internal_ZoneVector_Snapshot_67270,
    internal_ZoneVector_Snapshot_9a288, internal_ZoneVector_Snapshot_a3397, internal_ZoneVector_Snapshot_c8fb9,
    internal_ZoneVector_Snapshot_cde86, internal_ZoneVector_Snapshot_e0308,
};

#[inline]
pub unsafe fn data_array_i8_128(__c: *mut array_i8_128) -> *mut i8 { array_i8_128::data(__c) }

#[inline]
pub unsafe fn data_array_DirectHandle_Object_1(__c: *mut array_DirectHandle_Object_1) -> *mut DirectHandle_Object {
    array_DirectHandle_Object_1::data(__c)
}

#[inline]
pub unsafe fn data_array_DirectHandle_Object_2(__c: *mut array_DirectHandle_Object_2) -> *mut DirectHandle_Object {
    array_DirectHandle_Object_2::data(__c)
}

#[inline]
pub unsafe fn data_span_const_u8(__c: span_const_u8) -> *const u8 { __c.data() }

#[inline]
pub unsafe fn data_string(__c: *mut string) -> *mut i8 { string::data(__c) }

#[inline]
pub unsafe fn data_vector_i32(__c: *mut vector_i32) -> *mut i32 { vector_i32::data(__c) }

#[inline]
pub unsafe fn data_vector_u8(__c: *mut vector_u8) -> *mut u8 { vector_u8::data(__c) }

#[inline]
pub unsafe fn data_vector_u16(__c: *mut __Cr_vector_u16_afb8d) -> *mut u16 { __Cr_vector_u16_afb8d::data(__c) }

#[inline]
pub unsafe fn data_vector_VirtualMemory(__c: *mut vector_VirtualMemory) -> *mut VirtualMemory {
    vector_VirtualMemory::data(__c)
}

#[inline]
pub unsafe fn data_vector_UnpublishedWasmCode(__c: *mut vector_UnpublishedWasmCode) -> *mut UnpublishedWasmCode {
    vector_UnpublishedWasmCode::data(__c)
}

#[inline]
pub unsafe fn data_vector_ValueType(__c: *mut vector_ValueType) -> *mut ValueType { vector_ValueType::data(__c) }

#[inline]
pub unsafe fn data_vector_WasmCode_ptr(__c: *mut vector_WasmCode_ptr) -> *mut *mut WasmCode {
    vector_WasmCode_ptr::data(__c)
}

#[inline]
pub unsafe fn data_vector_WasmCompilationResult(__c: *mut vector_WasmCompilationResult) -> *mut WasmCompilationResult {
    vector_WasmCompilationResult::data(__c)
}

#[inline]
pub unsafe fn data_vector_WasmCompilationUnit(__c: *mut vector_WasmCompilationUnit) -> *mut WasmCompilationUnit {
    vector_WasmCompilationUnit::data(__c)
}

#[inline]
pub unsafe fn data_vector_WellKnownImport(__c: *mut vector_WellKnownImport) -> *mut WellKnownImport {
    vector_WellKnownImport::data(__c)
}

#[inline]
pub unsafe fn data_LocalVector_Value(__c: *mut LocalVector_Value) -> *mut Local_Value { LocalVector_Value::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_bool_8(__c: *mut SmallVector_bool_8) -> *mut bool { SmallVector_bool_8::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_32(__c: *mut SmallVector_u8_32) -> *mut u8 { SmallVector_u8_32::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u32_16(__c: *mut SmallVector_u32_16) -> *mut u32 { SmallVector_u32_16::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_usize_16(__c: *mut SmallVector_usize_16) -> *mut usize {
    SmallVector_usize_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_UseCounterFeature_26(
    __c: *mut SmallVector_UseCounterFeature_26,
) -> *mut Isolate_UseCounterFeature {
    SmallVector_UseCounterFeature_26::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_UseCounterFeature_8(
    __c: *mut SmallVector_UseCounterFeature_8,
) -> *mut Isolate_UseCounterFeature {
    SmallVector_UseCounterFeature_8::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Handle_Map_8(__c: *mut SmallVector_Handle_Map_8) -> *mut Handle_Map {
    SmallVector_Handle_Map_8::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Label_ptr_64(__c: *mut SmallVector_Label_ptr_64) -> *mut *mut Label {
    SmallVector_Label_ptr_64::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_MachineType_32(__c: *mut SmallVector_MachineType_32) -> *mut MachineType {
    SmallVector_MachineType_32::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_MapRef_3(__c: *mut SmallVector_MapRef_3) -> *mut MapRef {
    SmallVector_MapRef_3::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Node_ptr_1(__c: *mut SmallVector_Node_ptr_1) -> *mut *mut Node {
    SmallVector_Node_ptr_1::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Node_ptr_16(__c: *mut SmallVector_Node_ptr_16) -> *mut *mut Node {
    SmallVector_Node_ptr_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Instr_32(__c: *mut SmallVector_Instr_32) -> *mut FrameStateData_Instr {
    SmallVector_Instr_32::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_1(__c: *mut SmallVector_OpIndex_1) -> *mut OpIndex {
    SmallVector_OpIndex_1::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_16(__c: *mut SmallVector_OpIndex_16) -> *mut OpIndex {
    SmallVector_OpIndex_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_2(__c: *mut SmallVector_OpIndex_2) -> *mut OpIndex {
    SmallVector_OpIndex_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_32(__c: *mut SmallVector_OpIndex_32) -> *mut OpIndex {
    SmallVector_OpIndex_32::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_4(__c: *mut SmallVector_OpIndex_4) -> *mut OpIndex {
    SmallVector_OpIndex_4::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_64(__c: *mut SmallVector_OpIndex_64) -> *mut OpIndex {
    SmallVector_OpIndex_64::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_OpIndex_8(__c: *mut SmallVector_OpIndex_8) -> *mut OpIndex {
    SmallVector_OpIndex_8::data(__c)
}

#[inline]
pub unsafe fn data_9d1e(__c: *mut SmallVector_RegisterRepresentation_2) -> *mut RegisterRepresentation {
    SmallVector_RegisterRepresentation_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Snapshot_4(__c: *mut SmallVector_Snapshot_4) -> *mut FieldValuesTable_Snapshot {
    SmallVector_Snapshot_4::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Snapshot_8(__c: *mut SmallVector_Snapshot_8) -> *mut SnapshotTable_ValueType_Snapshot {
    SmallVector_Snapshot_8::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Case_16(__c: *mut SmallVector_Case_16) -> *mut SwitchOp_Case {
    SmallVector_Case_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Type_4(__c: *mut SmallVector_Type_4) -> *mut Type { SmallVector_Type_4::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_V_BigInt_2(__c: *mut SmallVector_V_BigInt_2) -> *mut V_BigInt {
    SmallVector_V_BigInt_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Boolean_2(__c: *mut SmallVector_V_Boolean_2) -> *mut V_Boolean {
    SmallVector_V_Boolean_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_HeapObject_2(__c: *mut SmallVector_V_HeapObject_2) -> *mut V_HeapObject {
    SmallVector_V_HeapObject_2::data(__c)
}

#[inline]
pub unsafe fn data_aa0b(__c: *mut SmallVector_V_InternalizedString_2) -> *mut V_InternalizedString {
    SmallVector_V_InternalizedString_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Map_2(__c: *mut SmallVector_V_Map_2) -> *mut V_Map { SmallVector_V_Map_2::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_V_Object_16(__c: *mut SmallVector_V_Object_16) -> *mut V_Object {
    SmallVector_V_Object_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Object_2(__c: *mut SmallVector_V_Object_2) -> *mut V_Object {
    SmallVector_V_Object_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Smi_2(__c: *mut SmallVector_V_Smi_2) -> *mut V_Smi { SmallVector_V_Smi_2::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_V_String__2(__c: *mut SmallVector_V_String__2) -> *mut V_String_ {
    SmallVector_V_String__2::data(__c)
}

#[inline]
pub unsafe fn data_9bf1(__c: *mut SmallVector_8784) -> *mut V_4d42 { SmallVector_8784::data(__c) }

#[inline]
pub unsafe fn data_1357(__c: *mut SmallVector_V_Union_HeapNumber_Undefined_2) -> *mut V_Union_HeapNumber_Undefined {
    SmallVector_V_Union_HeapNumber_Undefined_2::data(__c)
}

#[inline]
pub unsafe fn data_b9dd(__c: *mut SmallVector_223d) -> *mut V_Union_Smi_HeapNumber_Undefined {
    SmallVector_223d::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Number_2(__c: *mut SmallVector_V_Number_2) -> *mut V_Number {
    SmallVector_V_Number_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_WasmFuncRef_2(__c: *mut SmallVector_V_WasmFuncRef_2) -> *mut V_WasmFuncRef {
    SmallVector_V_WasmFuncRef_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Any_8(__c: *mut SmallVector_V_Any_8) -> *mut V_Any { SmallVector_V_Any_8::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_V_Float64_2(__c: *mut SmallVector_V_Float64_2) -> *mut V_Float64 {
    SmallVector_V_Float64_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Word32_2(__c: *mut SmallVector_V_Word32_2) -> *mut V_Word32 {
    SmallVector_V_Word32_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_V_Word64_2(__c: *mut SmallVector_V_Word64_2) -> *mut V_Word64 {
    SmallVector_V_Word64_2::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_ValueNode_ptr_16(__c: *mut SmallVector_ValueNode_ptr_16) -> *mut *mut ValueNode {
    SmallVector_ValueNode_ptr_16::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_ValueType_32(__c: *mut SmallVector_ValueType_32) -> *mut ValueType {
    SmallVector_ValueType_32::data(__c)
}

#[inline]
pub unsafe fn data_UniqueArray_const_u8(__c: *mut UniqueArray_const_u8) -> *const u8 { UniqueArray_const_u8::data(__c) }

#[inline]
pub unsafe fn data_UniqueArray_WasmDeoptEntry(__c: *mut UniqueArray_WasmDeoptEntry) -> *mut WasmDeoptEntry {
    UniqueArray_WasmDeoptEntry::data(__c)
}

#[inline]
pub unsafe fn data_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> *const OpIndex { __c.data() }

#[inline]
pub unsafe fn data_Vector_ValueNode_ptr(__c: Vector_ValueNode_ptr) -> *mut *mut ValueNode { __c.data() }

#[inline]
pub unsafe fn data_ResizableBuffer_u8(__c: *mut ResizableBuffer_u8) -> *const u8 { ResizableBuffer_u8::data(__c) }

#[inline]
pub unsafe fn data_MapHandles(__c: *mut MapHandles) -> *mut DirectHandle_Map { MapHandles::data(__c) }

#[inline]
pub unsafe fn data_DirectHandleSmallVector_Object_8(
    __c: *mut DirectHandleSmallVector_Object_8,
) -> *mut DirectHandle_Object {
    DirectHandleSmallVector_Object_8::data(__c)
}

#[inline]
pub unsafe fn data_DirectHandleVector_Object(__c: *mut DirectHandleVector_Object) -> *mut DirectHandle_Object {
    DirectHandleVector_Object::data(__c)
}

#[inline]
pub unsafe fn data_SmallZoneVector_MapRef_4(__c: *mut SmallZoneVector_MapRef_4) -> *mut MapRef {
    SmallVector_MapRef_4_ZoneAllocator_MapRef::data(__c as *mut SmallVector_MapRef_4_ZoneAllocator_MapRef)
}

#[inline]
pub unsafe fn data_SmallZoneVector_MapRef_8(__c: *mut SmallZoneVector_MapRef_8) -> *mut MapRef {
    SmallVector_MapRef_8_ZoneAllocator_MapRef::data(__c as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef)
}

#[inline]
pub unsafe fn data_SmallZoneVector_OpIndex_16(__c: *mut SmallZoneVector_OpIndex_16) -> *mut OpIndex {
    SmallVector_OpIndex_16_ZoneAllocator_OpIndex::data(__c as *mut SmallVector_OpIndex_16_ZoneAllocator_OpIndex)
}

#[inline]
pub unsafe fn data_SmallZoneVector_OpIndex_4(__c: *mut SmallZoneVector_OpIndex_4) -> *mut OpIndex {
    SmallVector_OpIndex_4_ZoneAllocator_OpIndex::data(__c as *mut SmallVector_OpIndex_4_ZoneAllocator_OpIndex)
}

#[inline]
pub unsafe fn data_IntVector(__c: *mut IntVector) -> *mut i32 { IntVector::data(__c) }

#[inline]
pub unsafe fn data_ZoneVector_u8(__c: *mut ZoneVector_u8) -> *mut u8 { ZoneVector_u8::data(__c) }

#[inline]
pub unsafe fn data_ZoneVector_u32(__c: *mut ZoneVector_u32) -> *mut u32 { ZoneVector_u32::data(__c) }

#[inline]
pub unsafe fn data_ZoneVector_WasmInliningPosition(
    __c: *mut ZoneVector_WasmInliningPosition,
) -> *mut WasmInliningPosition {
    ZoneVector_WasmInliningPosition::data(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_LoopInfo(__c: *mut internal_ZoneVector_LoopInfo_d2fd3) -> *mut LoopInfo {
    internal_ZoneVector_LoopInfo_d2fd3::data(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_MapRef(__c: *mut ZoneVector_MapRef) -> *mut MapRef { ZoneVector_MapRef::data(__c) }

#[inline]
pub unsafe fn data_aeef(__c: *mut ZoneVector_MaybeRegisterRepresentation) -> *mut MaybeRegisterRepresentation {
    ZoneVector_MaybeRegisterRepresentation::data(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_OpIndex(__c: *mut ZoneVector_OpIndex) -> *mut OpIndex { ZoneVector_OpIndex::data(__c) }

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_36711(
    __c: *mut internal_ZoneVector_Snapshot_1d13f,
) -> *mut SnapshotTable_bool_Snapshot {
    internal_ZoneVector_Snapshot_1d13f::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_f45cd(
    __c: *mut internal_ZoneVector_Snapshot_a3397,
) -> *mut SnapshotTable_const_ValueNode_ptr_Snapshot {
    internal_ZoneVector_Snapshot_a3397::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_7d021(
    __c: *mut internal_ZoneVector_Snapshot_e0308,
) -> *mut SnapshotTable_MapMaskAndOr_Snapshot {
    internal_ZoneVector_Snapshot_e0308::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_32983(
    __c: *mut internal_ZoneVector_Snapshot_c8fb9,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
    internal_ZoneVector_Snapshot_c8fb9::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_9f094(
    __c: *mut internal_ZoneVector_Snapshot_9a288,
) -> *mut SnapshotTable_OpIndex_VariableData_Snapshot {
    internal_ZoneVector_Snapshot_9a288::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_753a4(
    __c: *mut internal_ZoneVector_Snapshot_67270,
) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
    internal_ZoneVector_Snapshot_67270::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_c2540(
    __c: *mut internal_ZoneVector_Snapshot_5999f,
) -> *mut SnapshotTable_8e6a_Snapshot {
    internal_ZoneVector_Snapshot_5999f::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_97384(
    __c: *mut internal_ZoneVector_Snapshot_59d5b,
) -> *mut SnapshotTable_Type_Snapshot {
    internal_ZoneVector_Snapshot_59d5b::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_11301(
    __c: *mut internal_ZoneVector_Snapshot_cde86,
) -> *mut SnapshotTable_ValueNode_ptr_Snapshot {
    internal_ZoneVector_Snapshot_cde86::data(__c)
}

#[inline]
pub unsafe fn data_3271(__c: *mut ZoneVector_TrappingInstructionData) -> *mut TrappingInstructionData {
    ZoneVector_TrappingInstructionData::data(__c)
}

#[inline]
pub unsafe fn data_UsePositionVector(__c: *mut UsePositionVector) -> *mut *mut UsePosition {
    UsePositionVector::data(__c)
}

#[inline]
pub unsafe fn data_d622(__c: array_MaybeRegisterRepresentation_0) -> *const MaybeRegisterRepresentation { __c.data() }

#[inline]
pub unsafe fn data_01b8(__c: *const array_MaybeRegisterRepresentation_1) -> *const MaybeRegisterRepresentation {
    array_MaybeRegisterRepresentation_1::data(__c)
}

#[inline]
pub unsafe fn data_32e8(__c: *const array_MaybeRegisterRepresentation_2) -> *const MaybeRegisterRepresentation {
    array_MaybeRegisterRepresentation_2::data(__c)
}

#[inline]
pub unsafe fn data_3c6f(__c: *const array_MaybeRegisterRepresentation_3) -> *const MaybeRegisterRepresentation {
    array_MaybeRegisterRepresentation_3::data(__c)
}

#[inline]
pub unsafe fn data_a8a1(__c: *const array_MaybeRegisterRepresentation_4) -> *const MaybeRegisterRepresentation {
    array_MaybeRegisterRepresentation_4::data(__c)
}

#[inline]
pub unsafe fn data_array_RegisterRepresentation_0(
    __c: array_RegisterRepresentation_0,
) -> *const RegisterRepresentation {
    __c.data()
}

#[inline]
pub unsafe fn data_array_RegisterRepresentation_1(
    __c: *const array_RegisterRepresentation_1,
) -> *const RegisterRepresentation {
    array_RegisterRepresentation_1::data(__c)
}

#[inline]
pub unsafe fn data_array_RegisterRepresentation_2(
    __c: *const array_RegisterRepresentation_2,
) -> *const RegisterRepresentation {
    array_RegisterRepresentation_2::data(__c)
}

#[inline]
pub unsafe fn data_array_RegisterRepresentation_3(
    __c: *const array_RegisterRepresentation_3,
) -> *const RegisterRepresentation {
    array_RegisterRepresentation_3::data(__c)
}

#[inline]
pub unsafe fn data_array_member_108(__c: *const array_member_108) -> *const rt::MemberFn { array_member_108::data(__c) }

#[inline]
pub unsafe fn data_array_member_111(__c: *const array_member_111) -> *const rt::MemberFn { array_member_111::data(__c) }

#[inline]
pub unsafe fn data_array_member_112(__c: *const array_member_112) -> *const rt::MemberFn { array_member_112::data(__c) }

#[inline]
pub unsafe fn data_array_member_122(__c: *const array_member_122) -> *const rt::MemberFn { array_member_122::data(__c) }

#[inline]
pub unsafe fn data_array_member_140(__c: *const array_member_140) -> *const rt::MemberFn { array_member_140::data(__c) }

#[inline]
pub unsafe fn data_array_member_154(__c: *const array_member_154) -> *const rt::MemberFn { array_member_154::data(__c) }

#[inline]
pub unsafe fn data_array_member_42(__c: *const array_member_42) -> *const rt::MemberFn { array_member_42::data(__c) }

#[inline]
pub unsafe fn data_array_member_43(__c: *const array_member_43) -> *const rt::MemberFn { array_member_43::data(__c) }

#[inline]
pub unsafe fn data_array_member_44(__c: *const array_member_44) -> *const rt::MemberFn { array_member_44::data(__c) }

#[inline]
pub unsafe fn data_array_member_45(__c: *const array_member_45) -> *const rt::MemberFn { array_member_45::data(__c) }

#[inline]
pub unsafe fn data_array_member_48(__c: *const array_member_48) -> *const rt::MemberFn { array_member_48::data(__c) }

#[inline]
pub unsafe fn data_array_member_51(__c: *const array_member_51) -> *const rt::MemberFn { array_member_51::data(__c) }

#[inline]
pub unsafe fn data_array_member_56(__c: *const array_member_56) -> *const rt::MemberFn { array_member_56::data(__c) }

#[inline]
pub unsafe fn data_array_member_94(__c: *const array_member_94) -> *const rt::MemberFn { array_member_94::data(__c) }

#[inline]
pub unsafe fn data_array_member_95(__c: *const array_member_95) -> *const rt::MemberFn { array_member_95::data(__c) }

#[inline]
pub unsafe fn data_span_const_u8_31(__c: span_const_u8) -> *const u8 { __c.data() }

#[inline]
pub unsafe fn data_string_31(__c: *const string) -> *const i8 { string::data_const(__c) }

#[inline]
pub unsafe fn data_string_view(__c: string_view) -> *const i8 { __c.__Cr_data_const_6cc5d() }

#[inline]
pub unsafe fn data_vector_f64(__c: *const vector_f64) -> *const f64 { vector_f64::data_const(__c) }

#[inline]
pub unsafe fn data_vector_f32(__c: *const vector_f32) -> *const f32 { vector_f32::data(__c) }

#[inline]
pub unsafe fn data_vector_u32(__c: *const vector_u32) -> *const u32 { vector_u32::data(__c) }

#[inline]
pub unsafe fn data_vector_usize(__c: *const vector_usize) -> *const usize { vector_usize::data_const(__c) }

#[inline]
pub unsafe fn data_vector_WasmCode_ptr_31(__c: *const vector_WasmCode_ptr) -> *const *mut WasmCode {
    vector_WasmCode_ptr::data_const(__c)
}

#[inline]
pub unsafe fn data_vector_WellKnownImport_31(__c: *const vector_WellKnownImport) -> *const WellKnownImport {
    vector_WellKnownImport::data_const(__c)
}

#[inline]
pub unsafe fn data_SmallVector_f64_16(__c: *const SmallVector_f64_16) -> *const f64 { SmallVector_f64_16::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_f32_16(__c: *const SmallVector_f32_16) -> *const f32 { SmallVector_f32_16::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u32_16_31(__c: *const SmallVector_u32_16) -> *const u32 {
    SmallVector_u32_16::data_const(__c)
}

#[inline]
pub unsafe fn data_SmallVector_u32_8(__c: *const SmallVector_u32_8) -> *const u32 { SmallVector_u32_8::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_usize_16_31(__c: *const SmallVector_usize_16) -> *const usize {
    SmallVector_usize_16::data_const(__c)
}

#[inline]
pub unsafe fn data_SmallVector_usize_8(__c: *const SmallVector_usize_8) -> *const usize {
    SmallVector_usize_8::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Handle_Map_8_31(__c: *const SmallVector_Handle_Map_8) -> *const Handle_Map {
    SmallVector_Handle_Map_8::data_const(__c)
}

#[inline]
pub unsafe fn data_UniqueArray_const_WasmCodeRange(
    __c: *const UniqueArray_const_WasmCodeRange,
) -> *const WasmCodeRange {
    UniqueArray_const_WasmCodeRange::data(__c)
}

#[inline]
pub unsafe fn data_UniqueArray_u32(__c: *const UniqueArray_u32) -> *mut u32 { UniqueArray_u32::data(__c) }

#[inline]
pub unsafe fn data_Vector_const_i32(__c: Vector_const_i32) -> *const i32 { __c.data() }

#[inline]
pub unsafe fn data_Vector_const_u8(__c: Vector_const_u8) -> *const u8 { __c.data() }

#[inline]
pub unsafe fn data_Vector_const_u16(__c: Vector_const_u16) -> *const u16 { __c.data() }

#[inline]
pub unsafe fn data_Vector_const_WasmCodeRange(__c: Vector_const_WasmCodeRange) -> *const WasmCodeRange { __c.data() }

#[inline]
pub unsafe fn data_Vector_const_WellKnownImport(__c: Vector_const_WellKnownImport) -> *const WellKnownImport {
    __c.data()
}

#[inline]
pub unsafe fn data_Vector_u8(__c: Vector_u8) -> *mut u8 { __c.data() }

#[inline]
pub unsafe fn data_Vector_OpIndex(__c: Vector_OpIndex) -> *mut OpIndex { __c.data() }

#[inline]
pub unsafe fn data_ZoneVector_u8_31(__c: *const ZoneVector_u8) -> *const u8 { ZoneVector_u8::data_const(__c) }

#[inline]
pub unsafe fn data_ZoneVector_MapRef_31(__c: *const ZoneVector_MapRef) -> *const MapRef {
    ZoneVector_MapRef::data_const(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_UseInterval(__c: *const ZoneVector_UseInterval) -> *const UseInterval {
    ZoneVector_UseInterval::data(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_OpIndex_31(__c: *const ZoneVector_OpIndex) -> *const OpIndex {
    ZoneVector_OpIndex::data_const(__c)
}

#[inline]
pub unsafe fn data_f21f(__c: *const ZoneVector_TrappingInstructionData) -> *const TrappingInstructionData {
    ZoneVector_TrappingInstructionData::data_const(__c)
}

#[inline]
pub unsafe fn data_UseIntervalVector(__c: *const UseIntervalVector) -> *const UseInterval {
    UseIntervalVector::data(__c)
}

#[inline]
pub unsafe fn data_ZoneBuffer(__c: *const ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__c) }

#[inline]
pub unsafe fn data_const_u8_16(__array: *const [u8; 16]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_17(__array: *const [u8; 17]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_RegisterRepresentation_1(
    __array: *const [RegisterRepresentation; 1],
) -> *const RegisterRepresentation {
    __array as *const RegisterRepresentation
}

#[inline]
pub unsafe fn data_const_ValueType_1(__array: *const [ValueType; 1]) -> *const ValueType { __array as *const ValueType }

#[inline]
pub unsafe fn data_const_ValueType_2(__array: *const [ValueType; 2]) -> *const ValueType { __array as *const ValueType }

#[inline]
pub unsafe fn data_DirectHandle_Object_1(__array: *mut [DirectHandle_Object; 1]) -> *mut DirectHandle_Object {
    __array as *mut DirectHandle_Object
}

#[inline]
pub unsafe fn data_DirectHandle_Object_2(__array: *mut [DirectHandle_Object; 2]) -> *mut DirectHandle_Object {
    __array as *mut DirectHandle_Object
}

#[inline]
pub unsafe fn data_DirectHandle_Object_3(__array: *mut [DirectHandle_Object; 3]) -> *mut DirectHandle_Object {
    __array as *mut DirectHandle_Object
}

#[inline]
pub unsafe fn data_DirectHandle_Object_4(__array: *mut [DirectHandle_Object; 4]) -> *mut DirectHandle_Object {
    __array as *mut DirectHandle_Object
}

#[inline]
pub unsafe fn data_OpIndex_2(__array: *mut [OpIndex; 2]) -> *mut OpIndex { __array as *mut OpIndex }

#[inline]
pub unsafe fn data_OpIndex_3(__array: *mut [OpIndex; 3]) -> *mut OpIndex { __array as *mut OpIndex }

#[inline]
pub unsafe fn data_OpIndex_4(__array: *mut [OpIndex; 4]) -> *mut OpIndex { __array as *mut OpIndex }

#[inline]
pub unsafe fn data_OpIndex_5(__array: *mut [OpIndex; 5]) -> *mut OpIndex { __array as *mut OpIndex }

#[inline]
pub unsafe fn data_OpIndex_6(__array: *mut [OpIndex; 6]) -> *mut OpIndex { __array as *mut OpIndex }

#[inline]
pub unsafe fn data_OpIndex_7(__array: *mut [OpIndex; 7]) -> *mut OpIndex { __array as *mut OpIndex }
