// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::include::v8_local_handle::LocalVector_Value;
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
use crate::src::compiler::backend::register_allocator::{UseIntervalVector, UsePositionVector};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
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
    DirectHandleSmallVector_Object_8, DirectHandleVector_Object, DirectHandle_Object, MapHandles,
};
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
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
pub unsafe fn size_array_i8_128(__c: *const array_i8_128) -> usize { array_i8_128::size(__c) }

#[inline]
pub unsafe fn size_array_DirectHandle_Object_1(__c: array_DirectHandle_Object_1) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_DirectHandle_Object_2(__c: array_DirectHandle_Object_2) -> usize { __c.size() }

#[inline]
pub unsafe fn size_07b8(__c: array_MaybeRegisterRepresentation_0) -> usize { __c.size() }

#[inline]
pub unsafe fn size_b991(__c: array_MaybeRegisterRepresentation_1) -> usize { __c.size() }

#[inline]
pub unsafe fn size_be6c(__c: array_MaybeRegisterRepresentation_2) -> usize { __c.size() }

#[inline]
pub unsafe fn size_62f5(__c: array_MaybeRegisterRepresentation_3) -> usize { __c.size() }

#[inline]
pub unsafe fn size_6109(__c: array_MaybeRegisterRepresentation_4) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_RegisterRepresentation_0(__c: array_RegisterRepresentation_0) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_RegisterRepresentation_1(__c: array_RegisterRepresentation_1) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_RegisterRepresentation_2(__c: array_RegisterRepresentation_2) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_RegisterRepresentation_3(__c: array_RegisterRepresentation_3) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_member_108(__c: *const array_member_108) -> usize { array_member_108::size(__c) }

#[inline]
pub unsafe fn size_array_member_111(__c: *const array_member_111) -> usize { array_member_111::size(__c) }

#[inline]
pub unsafe fn size_array_member_112(__c: *const array_member_112) -> usize { array_member_112::size(__c) }

#[inline]
pub unsafe fn size_array_member_122(__c: *const array_member_122) -> usize { array_member_122::size(__c) }

#[inline]
pub unsafe fn size_array_member_140(__c: *const array_member_140) -> usize { array_member_140::size(__c) }

#[inline]
pub unsafe fn size_array_member_154(__c: *const array_member_154) -> usize { array_member_154::size(__c) }

#[inline]
pub unsafe fn size_array_member_42(__c: *const array_member_42) -> usize { array_member_42::size(__c) }

#[inline]
pub unsafe fn size_array_member_43(__c: *const array_member_43) -> usize { array_member_43::size(__c) }

#[inline]
pub unsafe fn size_array_member_44(__c: *const array_member_44) -> usize { array_member_44::size(__c) }

#[inline]
pub unsafe fn size_array_member_45(__c: *const array_member_45) -> usize { array_member_45::size(__c) }

#[inline]
pub unsafe fn size_array_member_48(__c: *const array_member_48) -> usize { array_member_48::size(__c) }

#[inline]
pub unsafe fn size_array_member_51(__c: *const array_member_51) -> usize { array_member_51::size(__c) }

#[inline]
pub unsafe fn size_array_member_56(__c: *const array_member_56) -> usize { array_member_56::size(__c) }

#[inline]
pub unsafe fn size_array_member_94(__c: *const array_member_94) -> usize { array_member_94::size(__c) }

#[inline]
pub unsafe fn size_array_member_95(__c: *const array_member_95) -> usize { array_member_95::size(__c) }

#[inline]
pub unsafe fn size_span_const_u8(__c: span_const_u8) -> usize { __c.size() }

#[inline]
pub unsafe fn size_string(__c: *const string) -> usize { string::size(__c) }

#[inline]
pub unsafe fn size_string_view(__c: string_view) -> usize { __c.__Cr_size_const_ed89c() }

#[inline]
pub unsafe fn size_vector_f64(__c: *const vector_f64) -> usize { vector_f64::size(__c) }

#[inline]
pub unsafe fn size_vector_f32(__c: *const vector_f32) -> usize { vector_f32::size(__c) }

#[inline]
pub unsafe fn size_vector_i32(__c: *const vector_i32) -> usize { vector_i32::size(__c) }

#[inline]
pub unsafe fn size_vector_u8(__c: *const vector_u8) -> usize { vector_u8::size(__c) }

#[inline]
pub unsafe fn size_vector_u32(__c: *const vector_u32) -> usize { vector_u32::size(__c) }

#[inline]
pub unsafe fn size_vector_usize(__c: *const vector_usize) -> usize { vector_usize::__Cr_size_const_9a6d6(__c) }

#[inline]
pub unsafe fn size_vector_u16(__c: *const __Cr_vector_u16_afb8d) -> usize { __Cr_vector_u16_afb8d::size(__c) }

#[inline]
pub unsafe fn size_vector_VirtualMemory(__c: *const vector_VirtualMemory) -> usize { vector_VirtualMemory::size(__c) }

#[inline]
pub unsafe fn size_vector_UnpublishedWasmCode(__c: *const vector_UnpublishedWasmCode) -> usize {
    vector_UnpublishedWasmCode::size(__c)
}

#[inline]
pub unsafe fn size_vector_ValueType(__c: *const vector_ValueType) -> usize { vector_ValueType::size(__c) }

#[inline]
pub unsafe fn size_vector_WasmCode_ptr(__c: *const vector_WasmCode_ptr) -> usize { vector_WasmCode_ptr::size(__c) }

#[inline]
pub unsafe fn size_vector_WasmCompilationResult(__c: *const vector_WasmCompilationResult) -> usize {
    vector_WasmCompilationResult::size(__c)
}

#[inline]
pub unsafe fn size_vector_WasmCompilationUnit(__c: *const vector_WasmCompilationUnit) -> usize {
    vector_WasmCompilationUnit::size(__c)
}

#[inline]
pub unsafe fn size_vector_WellKnownImport(__c: *const vector_WellKnownImport) -> usize {
    vector_WellKnownImport::size(__c)
}

#[inline]
pub unsafe fn size_LocalVector_Value(__c: *const LocalVector_Value) -> usize { LocalVector_Value::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_bool_8(__c: *const SmallVector_bool_8) -> usize { SmallVector_bool_8::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_f64_16(__c: *const SmallVector_f64_16) -> usize { SmallVector_f64_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_f32_16(__c: *const SmallVector_f32_16) -> usize { SmallVector_f32_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_32(__c: *const SmallVector_u8_32) -> usize { SmallVector_u8_32::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u32_16(__c: *const SmallVector_u32_16) -> usize { SmallVector_u32_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u32_8(__c: *const SmallVector_u32_8) -> usize { SmallVector_u32_8::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_usize_16(__c: *const SmallVector_usize_16) -> usize { SmallVector_usize_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_usize_8(__c: *const SmallVector_usize_8) -> usize { SmallVector_usize_8::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_UseCounterFeature_26(__c: *const SmallVector_UseCounterFeature_26) -> usize {
    SmallVector_UseCounterFeature_26::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_UseCounterFeature_8(__c: *const SmallVector_UseCounterFeature_8) -> usize {
    SmallVector_UseCounterFeature_8::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Handle_Map_8(__c: *const SmallVector_Handle_Map_8) -> usize {
    SmallVector_Handle_Map_8::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Label_ptr_64(__c: *const SmallVector_Label_ptr_64) -> usize {
    SmallVector_Label_ptr_64::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_MachineType_32(__c: *const SmallVector_MachineType_32) -> usize {
    SmallVector_MachineType_32::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_MapRef_3(__c: *const SmallVector_MapRef_3) -> usize { SmallVector_MapRef_3::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_Node_ptr_1(__c: *const SmallVector_Node_ptr_1) -> usize {
    SmallVector_Node_ptr_1::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Node_ptr_16(__c: *const SmallVector_Node_ptr_16) -> usize {
    SmallVector_Node_ptr_16::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Instr_32(__c: *const SmallVector_Instr_32) -> usize { SmallVector_Instr_32::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_OpIndex_1(__c: *const SmallVector_OpIndex_1) -> usize {
    SmallVector_OpIndex_1::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_16(__c: *const SmallVector_OpIndex_16) -> usize {
    SmallVector_OpIndex_16::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_2(__c: *const SmallVector_OpIndex_2) -> usize {
    SmallVector_OpIndex_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_32(__c: *const SmallVector_OpIndex_32) -> usize {
    SmallVector_OpIndex_32::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_4(__c: *const SmallVector_OpIndex_4) -> usize {
    SmallVector_OpIndex_4::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_64(__c: *const SmallVector_OpIndex_64) -> usize {
    SmallVector_OpIndex_64::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_OpIndex_8(__c: *const SmallVector_OpIndex_8) -> usize {
    SmallVector_OpIndex_8::size(__c)
}

#[inline]
pub unsafe fn size_a400(__c: *const SmallVector_RegisterRepresentation_2) -> usize {
    SmallVector_RegisterRepresentation_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Snapshot_4(__c: *const SmallVector_Snapshot_4) -> usize {
    SmallVector_Snapshot_4::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Snapshot_8(__c: *const SmallVector_Snapshot_8) -> usize {
    SmallVector_Snapshot_8::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Case_16(__c: *const SmallVector_Case_16) -> usize { SmallVector_Case_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_Type_4(__c: *const SmallVector_Type_4) -> usize { SmallVector_Type_4::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_V_BigInt_2(__c: *const SmallVector_V_BigInt_2) -> usize {
    SmallVector_V_BigInt_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Boolean_2(__c: *const SmallVector_V_Boolean_2) -> usize {
    SmallVector_V_Boolean_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_HeapObject_2(__c: *const SmallVector_V_HeapObject_2) -> usize {
    SmallVector_V_HeapObject_2::size(__c)
}

#[inline]
pub unsafe fn size_1b35(__c: *const SmallVector_V_InternalizedString_2) -> usize {
    SmallVector_V_InternalizedString_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Map_2(__c: *const SmallVector_V_Map_2) -> usize { SmallVector_V_Map_2::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_V_Object_16(__c: *const SmallVector_V_Object_16) -> usize {
    SmallVector_V_Object_16::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Object_2(__c: *const SmallVector_V_Object_2) -> usize {
    SmallVector_V_Object_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Smi_2(__c: *const SmallVector_V_Smi_2) -> usize { SmallVector_V_Smi_2::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_V_String__2(__c: *const SmallVector_V_String__2) -> usize {
    SmallVector_V_String__2::size(__c)
}

#[inline]
pub unsafe fn size_8a80(__c: *const SmallVector_8784) -> usize { SmallVector_8784::size(__c) }

#[inline]
pub unsafe fn size_a49d(__c: *const SmallVector_V_Union_HeapNumber_Undefined_2) -> usize {
    SmallVector_V_Union_HeapNumber_Undefined_2::size(__c)
}

#[inline]
pub unsafe fn size_451a(__c: *const SmallVector_223d) -> usize { SmallVector_223d::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_V_Number_2(__c: *const SmallVector_V_Number_2) -> usize {
    SmallVector_V_Number_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_WasmFuncRef_2(__c: *const SmallVector_V_WasmFuncRef_2) -> usize {
    SmallVector_V_WasmFuncRef_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Any_8(__c: *const SmallVector_V_Any_8) -> usize { SmallVector_V_Any_8::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_V_Float64_2(__c: *const SmallVector_V_Float64_2) -> usize {
    SmallVector_V_Float64_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Word32_2(__c: *const SmallVector_V_Word32_2) -> usize {
    SmallVector_V_Word32_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_V_Word64_2(__c: *const SmallVector_V_Word64_2) -> usize {
    SmallVector_V_Word64_2::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_ValueNode_ptr_16(__c: *const SmallVector_ValueNode_ptr_16) -> usize {
    SmallVector_ValueNode_ptr_16::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_ValueType_32(__c: *const SmallVector_ValueType_32) -> usize {
    SmallVector_ValueType_32::size(__c)
}

#[inline]
pub unsafe fn size_UniqueArray_const_u8(__c: *const UniqueArray_const_u8) -> usize { UniqueArray_const_u8::size(__c) }

#[inline]
pub unsafe fn size_UniqueArray_const_WasmCodeRange(__c: *const UniqueArray_const_WasmCodeRange) -> usize {
    UniqueArray_const_WasmCodeRange::size(__c)
}

#[inline]
pub unsafe fn size_UniqueArray_u32(__c: *const UniqueArray_u32) -> usize { UniqueArray_u32::size(__c) }

#[inline]
pub unsafe fn size_UniqueArray_WasmDeoptEntry(__c: *const UniqueArray_WasmDeoptEntry) -> usize {
    UniqueArray_WasmDeoptEntry::size(__c)
}

#[inline]
pub unsafe fn size_Vector_const_i32(__c: Vector_const_i32) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_const_u8(__c: Vector_const_u8) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_const_u16(__c: Vector_const_u16) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_const_WasmCodeRange(__c: Vector_const_WasmCodeRange) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_const_WellKnownImport(__c: Vector_const_WellKnownImport) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_u8(__c: Vector_u8) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_OpIndex(__c: Vector_OpIndex) -> usize { __c.size() }

#[inline]
pub unsafe fn size_Vector_ValueNode_ptr(__c: Vector_ValueNode_ptr) -> usize { __c.size() }

#[inline]
pub unsafe fn size_ResizableBuffer_u8(__c: *const ResizableBuffer_u8) -> usize { ResizableBuffer_u8::size(__c) }

#[inline]
pub unsafe fn size_MapHandles(__c: *const MapHandles) -> usize { MapHandles::size(__c) }

#[inline]
pub unsafe fn size_DirectHandleSmallVector_Object_8(__c: *const DirectHandleSmallVector_Object_8) -> usize {
    DirectHandleSmallVector_Object_8::size(__c)
}

#[inline]
pub unsafe fn size_DirectHandleVector_Object(__c: *const DirectHandleVector_Object) -> usize {
    DirectHandleVector_Object::size(__c)
}

#[inline]
pub unsafe fn size_SmallZoneVector_MapRef_4(__c: *const SmallZoneVector_MapRef_4) -> usize {
    SmallVector_MapRef_4_ZoneAllocator_MapRef::size(__c as *const SmallVector_MapRef_4_ZoneAllocator_MapRef)
}

#[inline]
pub unsafe fn size_SmallZoneVector_MapRef_8(__c: *const SmallZoneVector_MapRef_8) -> usize {
    SmallVector_MapRef_8_ZoneAllocator_MapRef::size(__c as *const SmallVector_MapRef_8_ZoneAllocator_MapRef)
}

#[inline]
pub unsafe fn size_SmallZoneVector_OpIndex_16(__c: *const SmallZoneVector_OpIndex_16) -> usize {
    SmallVector_OpIndex_16_ZoneAllocator_OpIndex::size(__c as *const SmallVector_OpIndex_16_ZoneAllocator_OpIndex)
}

#[inline]
pub unsafe fn size_SmallZoneVector_OpIndex_4(__c: *const SmallZoneVector_OpIndex_4) -> usize {
    SmallVector_OpIndex_4_ZoneAllocator_OpIndex::size(__c as *const SmallVector_OpIndex_4_ZoneAllocator_OpIndex)
}

#[inline]
pub unsafe fn size_IntVector(__c: *const IntVector) -> usize { IntVector::size(__c) }

#[inline]
pub unsafe fn size_ZoneVector_u8(__c: *const ZoneVector_u8) -> usize { ZoneVector_u8::size(__c) }

#[inline]
pub unsafe fn size_ZoneVector_u32(__c: *const ZoneVector_u32) -> usize { ZoneVector_u32::size(__c) }

#[inline]
pub unsafe fn size_ZoneVector_WasmInliningPosition(__c: *const ZoneVector_WasmInliningPosition) -> usize {
    ZoneVector_WasmInliningPosition::size(__c)
}

#[inline]
pub unsafe fn size_ZoneVector_LoopInfo(__c: *const internal_ZoneVector_LoopInfo_d2fd3) -> usize {
    internal_ZoneVector_LoopInfo_d2fd3::size(__c)
}

#[inline]
pub unsafe fn size_ZoneVector_MapRef(__c: *const ZoneVector_MapRef) -> usize { ZoneVector_MapRef::size(__c) }

#[inline]
pub unsafe fn size_ZoneVector_UseInterval(__c: *const ZoneVector_UseInterval) -> usize {
    ZoneVector_UseInterval::size(__c)
}

#[inline]
pub unsafe fn size_e101(__c: *const ZoneVector_MaybeRegisterRepresentation) -> usize {
    ZoneVector_MaybeRegisterRepresentation::size(__c)
}

#[inline]
pub unsafe fn size_ZoneVector_OpIndex(__c: *const ZoneVector_OpIndex) -> usize { ZoneVector_OpIndex::size(__c) }

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d7fab(
    __c: *const internal_ZoneVector_Snapshot_1d13f,
) -> usize {
    internal_ZoneVector_Snapshot_1d13f::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_79311(
    __c: *const internal_ZoneVector_Snapshot_a3397,
) -> usize {
    internal_ZoneVector_Snapshot_a3397::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_230b7(
    __c: *const internal_ZoneVector_Snapshot_e0308,
) -> usize {
    internal_ZoneVector_Snapshot_e0308::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_3d540(
    __c: *const internal_ZoneVector_Snapshot_c8fb9,
) -> usize {
    internal_ZoneVector_Snapshot_c8fb9::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_1ea27(
    __c: *const internal_ZoneVector_Snapshot_9a288,
) -> usize {
    internal_ZoneVector_Snapshot_9a288::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_6b787(
    __c: *const internal_ZoneVector_Snapshot_67270,
) -> usize {
    internal_ZoneVector_Snapshot_67270::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_c5e22(
    __c: *const internal_ZoneVector_Snapshot_5999f,
) -> usize {
    internal_ZoneVector_Snapshot_5999f::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_ab13b(
    __c: *const internal_ZoneVector_Snapshot_59d5b,
) -> usize {
    internal_ZoneVector_Snapshot_59d5b::size(__c)
}

#[inline]
pub unsafe fn __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d146d(
    __c: *const internal_ZoneVector_Snapshot_cde86,
) -> usize {
    internal_ZoneVector_Snapshot_cde86::size(__c)
}

#[inline]
pub unsafe fn size_4f55(__c: *const ZoneVector_TrappingInstructionData) -> usize {
    ZoneVector_TrappingInstructionData::size(__c)
}

#[inline]
pub unsafe fn size_UseIntervalVector(__c: *const UseIntervalVector) -> usize { UseIntervalVector::size(__c) }

#[inline]
pub unsafe fn size_UsePositionVector(__c: *const UsePositionVector) -> usize { UsePositionVector::size(__c) }

#[inline]
pub unsafe fn size_ZoneBuffer(__c: *const ZoneBuffer) -> usize { ZoneBuffer::size(__c) }

#[inline]
pub unsafe fn size_u8_16(p1: *const [u8; 16]) -> usize { 16 }

#[inline]
pub unsafe fn size_u8_17(p1: *const [u8; 17]) -> usize { 17 }

#[inline]
pub unsafe fn size_DirectHandle_Object_1(p1: *const [DirectHandle_Object; 1]) -> usize { 1 }

#[inline]
pub unsafe fn size_DirectHandle_Object_2(p1: *const [DirectHandle_Object; 2]) -> usize { 2 }

#[inline]
pub unsafe fn size_DirectHandle_Object_3(p1: *const [DirectHandle_Object; 3]) -> usize { 3 }

#[inline]
pub unsafe fn size_DirectHandle_Object_4(p1: *const [DirectHandle_Object; 4]) -> usize { 4 }

#[inline]
pub unsafe fn size_OpIndex_2(p1: *const [OpIndex; 2]) -> usize { 2 }

#[inline]
pub unsafe fn size_OpIndex_3(p1: *const [OpIndex; 3]) -> usize { 3 }

#[inline]
pub unsafe fn size_OpIndex_4(p1: *const [OpIndex; 4]) -> usize { 4 }

#[inline]
pub unsafe fn size_OpIndex_5(p1: *const [OpIndex; 5]) -> usize { 5 }

#[inline]
pub unsafe fn size_OpIndex_6(p1: *const [OpIndex; 6]) -> usize { 6 }

#[inline]
pub unsafe fn size_OpIndex_7(p1: *const [OpIndex; 7]) -> usize { 7 }

#[inline]
pub unsafe fn size_RegisterRepresentation_1(p1: *const [RegisterRepresentation; 1]) -> usize { 1 }

#[inline]
pub unsafe fn size_ValueType_1(p1: *const [ValueType; 1]) -> usize { 1 }

#[inline]
pub unsafe fn size_ValueType_2(p1: *const [ValueType; 2]) -> usize { 2 }
