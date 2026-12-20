// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{LocalVector_Value, Local_Value};
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__iterator::data::{
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_11301,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_32983,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_36711,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_753a4,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_7d021,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_97384,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_9f094,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_c2540,
    __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_f45cd, data_01b8, data_1357, data_3271, data_32e8,
    data_3c6f, data_9bf1, data_9d1e, data_DirectHandleSmallVector_Object_8, data_DirectHandleVector_Object,
    data_DirectHandle_Object_1, data_DirectHandle_Object_2, data_DirectHandle_Object_3, data_DirectHandle_Object_4,
    data_IntVector, data_LocalVector_Value, data_MapHandles, data_OpIndex_2, data_OpIndex_3, data_OpIndex_4,
    data_OpIndex_5, data_OpIndex_6, data_OpIndex_7, data_ResizableBuffer_u8, data_SmallVector_Case_16,
    data_SmallVector_Handle_Map_8, data_SmallVector_Handle_Map_8_31, data_SmallVector_Instr_32,
    data_SmallVector_Label_ptr_64, data_SmallVector_MachineType_32, data_SmallVector_MapRef_3,
    data_SmallVector_Node_ptr_1, data_SmallVector_Node_ptr_16, data_SmallVector_OpIndex_1, data_SmallVector_OpIndex_16,
    data_SmallVector_OpIndex_2, data_SmallVector_OpIndex_32, data_SmallVector_OpIndex_4, data_SmallVector_OpIndex_64,
    data_SmallVector_OpIndex_8, data_SmallVector_Snapshot_4, data_SmallVector_Snapshot_8, data_SmallVector_Type_4,
    data_SmallVector_UseCounterFeature_26, data_SmallVector_UseCounterFeature_8, data_SmallVector_V_Any_8,
    data_SmallVector_V_BigInt_2, data_SmallVector_V_Boolean_2, data_SmallVector_V_Float64_2,
    data_SmallVector_V_HeapObject_2, data_SmallVector_V_Map_2, data_SmallVector_V_Number_2,
    data_SmallVector_V_Object_16, data_SmallVector_V_Object_2, data_SmallVector_V_Smi_2, data_SmallVector_V_String__2,
    data_SmallVector_V_WasmFuncRef_2, data_SmallVector_V_Word32_2, data_SmallVector_V_Word64_2,
    data_SmallVector_ValueNode_ptr_16, data_SmallVector_ValueType_32, data_SmallVector_bool_8, data_SmallVector_f32_16,
    data_SmallVector_f64_16, data_SmallVector_u32_16, data_SmallVector_u32_16_31, data_SmallVector_u32_8,
    data_SmallVector_u8_32, data_SmallVector_usize_16, data_SmallVector_usize_16_31, data_SmallVector_usize_8,
    data_SmallZoneVector_MapRef_4, data_SmallZoneVector_MapRef_8, data_SmallZoneVector_OpIndex_16,
    data_SmallZoneVector_OpIndex_4, data_UniqueArray_WasmDeoptEntry, data_UniqueArray_const_WasmCodeRange,
    data_UniqueArray_const_u8, data_UniqueArray_u32, data_UseIntervalVector, data_UsePositionVector,
    data_Vector_OpIndex, data_Vector_ValueNode_ptr, data_Vector_const_OpIndex, data_Vector_const_WellKnownImport,
    data_ZoneVector_LoopInfo, data_ZoneVector_MapRef, data_ZoneVector_MapRef_31, data_ZoneVector_OpIndex,
    data_ZoneVector_OpIndex_31, data_ZoneVector_UseInterval, data_ZoneVector_WasmInliningPosition, data_ZoneVector_u32,
    data_ZoneVector_u8, data_a8a1, data_aa0b, data_aeef, data_array_DirectHandle_Object_1,
    data_array_DirectHandle_Object_2, data_array_RegisterRepresentation_0, data_array_RegisterRepresentation_1,
    data_array_RegisterRepresentation_2, data_array_RegisterRepresentation_3, data_array_i8_128, data_array_member_108,
    data_array_member_111, data_array_member_112, data_array_member_122, data_array_member_140, data_array_member_154,
    data_array_member_42, data_array_member_43, data_array_member_44, data_array_member_45, data_array_member_48,
    data_array_member_51, data_array_member_56, data_array_member_94, data_array_member_95, data_b9dd,
    data_const_RegisterRepresentation_1, data_const_ValueType_1, data_const_ValueType_2, data_const_u8_16,
    data_const_u8_17, data_d622, data_f21f, data_span_const_u8, data_string, data_string_31, data_string_view,
    data_vector_UnpublishedWasmCode, data_vector_ValueType, data_vector_VirtualMemory, data_vector_WasmCode_ptr,
    data_vector_WasmCode_ptr_31, data_vector_WasmCompilationResult, data_vector_WasmCompilationUnit,
    data_vector_WellKnownImport, data_vector_WellKnownImport_31, data_vector_f32, data_vector_f64, data_vector_i32,
    data_vector_u16, data_vector_u32, data_vector_u8, data_vector_usize,
};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::ast::ast::{Expression, ObjectLiteralProperty, Statement};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::algorithm::Copy__const_OpIndex_ptr_OpIndex_ptr;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    SmallVector_223d, SmallVector_8784, SmallVector_Case_16, SmallVector_Handle_Map_8, SmallVector_Instr_32,
    SmallVector_Label_ptr_64, SmallVector_MachineType_32, SmallVector_MapRef_3, SmallVector_Node_ptr_1,
    SmallVector_Node_ptr_16, SmallVector_OpIndex_1, SmallVector_OpIndex_16, SmallVector_OpIndex_2,
    SmallVector_OpIndex_32, SmallVector_OpIndex_4, SmallVector_OpIndex_64, SmallVector_OpIndex_8,
    SmallVector_RegisterRepresentation_2, SmallVector_Snapshot_4, SmallVector_Snapshot_8, SmallVector_Type_4,
    SmallVector_UseCounterFeature_26, SmallVector_UseCounterFeature_8, SmallVector_V_Any_8, SmallVector_V_BigInt_2,
    SmallVector_V_Boolean_2, SmallVector_V_Float64_2, SmallVector_V_HeapObject_2, SmallVector_V_InternalizedString_2,
    SmallVector_V_Map_2, SmallVector_V_Number_2, SmallVector_V_Object_16, SmallVector_V_Object_2, SmallVector_V_Smi_2,
    SmallVector_V_String__2, SmallVector_V_Union_HeapNumber_Undefined_2, SmallVector_V_WasmFuncRef_2,
    SmallVector_V_Word32_2, SmallVector_V_Word64_2, SmallVector_ValueNode_ptr_16, SmallVector_ValueType_32,
    SmallVector_bool_8, SmallVector_f32_16, SmallVector_f64_16, SmallVector_u32_16, SmallVector_u32_8,
    SmallVector_u8_32, SmallVector_usize_16, SmallVector_usize_8,
};
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::unique_array::{
    UniqueArray_WasmDeoptEntry, UniqueArray_const_WasmCodeRange, UniqueArray_const_u8, UniqueArray_u32,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::WasmInliningPosition;
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, UseInterval, UseIntervalVector, UsePosition, UsePositionVector,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Float64, V_HeapObject, V_InternalizedString, V_Map, V_Number,
    V_Object, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef,
    V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
use crate::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
};
use crate::src::compiler::turboshaft::operations::{EffectHandler, SwitchOp_Case};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_LogEntry, FieldValuesTable_Snapshot, SnapshotTable_8e6a_LogEntry, SnapshotTable_8e6a_Snapshot,
    SnapshotTable_MapMaskAndOr_LogEntry, SnapshotTable_MapMaskAndOr_Snapshot,
    SnapshotTable_OpIndex_VariableData_LogEntry, SnapshotTable_OpIndex_VariableData_Snapshot,
    SnapshotTable_Type_LogEntry, SnapshotTable_Type_Snapshot, SnapshotTable_ValueNode_ptr_LogEntry,
    SnapshotTable_ValueNode_ptr_Snapshot, SnapshotTable_ValueType_LogEntry, SnapshotTable_ValueType_Snapshot,
    SnapshotTable_bool_LogEntry, SnapshotTable_bool_Snapshot, SnapshotTable_const_ValueNode_ptr_LogEntry,
    SnapshotTable_const_ValueNode_ptr_Snapshot, turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
    turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3, turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0cb1_Entry, ValueNumberingReducer_0d5c_Entry, ValueNumberingReducer_22df_Entry,
    ValueNumberingReducer_40e2_Entry, ValueNumberingReducer_490a_Entry, ValueNumberingReducer_5545_Entry,
    ValueNumberingReducer_584f_Entry, ValueNumberingReducer_5969_Entry, ValueNumberingReducer_5f26_Entry,
    ValueNumberingReducer_60ea_Entry, ValueNumberingReducer_6aca_Entry, ValueNumberingReducer_6f0a_Entry,
    ValueNumberingReducer_8925_Entry, ValueNumberingReducer_d082_Entry, ValueNumberingReducer_d617_Entry,
    ValueNumberingReducer_dc90_Entry, ValueNumberingReducer_ed69_Entry, ValueNumberingReducer_ee82_Entry,
    ValueNumberingReducer_eec5_Entry,
};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::Value;
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::copies::lib::__algorithm::equal::{
    equal_777b, equal_Instr_ptr_Instr_ptr, equal_MachineType_ptr_MachineType_ptr, equal_b95a,
    equal_const_u8_ptr_const_u8_ptr, equal_u32_ptr_u32_ptr, equal_u8_ptr_const_u8_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_1611c,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_18db0,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_232b0,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_2befe,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_35e61,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_5076d,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_64b4c,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_67443,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_74ff3,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_8ab2c,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_a8bd8, __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    __Cr_reverse_iterator_LogEntry_ptr_562bf, __Cr_reverse_iterator_LogEntry_ptr_6a734,
    __Cr_reverse_iterator_LogEntry_ptr_6c167, __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    __Cr_reverse_iterator_LogEntry_ptr_9e59e, __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    __Cr_reverse_iterator_LogEntry_ptr_b48ea, __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    __Cr_reverse_iterator_LogEntry_ptr_da5d8, __Cr_reverse_iterator_LogEntry_ptr_db257,
    make_reverse_iterator_const_OpIndex_ptr, make_reverse_iterator_const_ValueType_ptr,
    reverse_iterator_const_OpIndex_ptr, reverse_iterator_const_ValueType_ptr,
};
use crate::src::copies::lib::__iterator::size::{
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_1ea27,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_230b7,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_3d540,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_6b787,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_79311,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_ab13b,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_c5e22,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d146d,
    __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d7fab, size_07b8, size_1b35, size_451a, size_4f55,
    size_6109, size_62f5, size_8a80, size_DirectHandleSmallVector_Object_8, size_DirectHandleVector_Object,
    size_DirectHandle_Object_1, size_DirectHandle_Object_2, size_DirectHandle_Object_3, size_DirectHandle_Object_4,
    size_IntVector, size_LocalVector_Value, size_MapHandles, size_OpIndex_2, size_OpIndex_3, size_OpIndex_4,
    size_OpIndex_5, size_OpIndex_6, size_OpIndex_7, size_RegisterRepresentation_1, size_ResizableBuffer_u8,
    size_SmallVector_Case_16, size_SmallVector_Handle_Map_8, size_SmallVector_Instr_32, size_SmallVector_Label_ptr_64,
    size_SmallVector_MachineType_32, size_SmallVector_MapRef_3, size_SmallVector_Node_ptr_1,
    size_SmallVector_Node_ptr_16, size_SmallVector_OpIndex_1, size_SmallVector_OpIndex_16, size_SmallVector_OpIndex_2,
    size_SmallVector_OpIndex_32, size_SmallVector_OpIndex_4, size_SmallVector_OpIndex_64, size_SmallVector_OpIndex_8,
    size_SmallVector_Snapshot_4, size_SmallVector_Snapshot_8, size_SmallVector_Type_4,
    size_SmallVector_UseCounterFeature_26, size_SmallVector_UseCounterFeature_8, size_SmallVector_V_Any_8,
    size_SmallVector_V_BigInt_2, size_SmallVector_V_Boolean_2, size_SmallVector_V_Float64_2,
    size_SmallVector_V_HeapObject_2, size_SmallVector_V_Map_2, size_SmallVector_V_Number_2,
    size_SmallVector_V_Object_16, size_SmallVector_V_Object_2, size_SmallVector_V_Smi_2, size_SmallVector_V_String__2,
    size_SmallVector_V_WasmFuncRef_2, size_SmallVector_V_Word32_2, size_SmallVector_V_Word64_2,
    size_SmallVector_ValueNode_ptr_16, size_SmallVector_ValueType_32, size_SmallVector_bool_8, size_SmallVector_f32_16,
    size_SmallVector_f64_16, size_SmallVector_u32_16, size_SmallVector_u32_8, size_SmallVector_u8_32,
    size_SmallVector_usize_16, size_SmallVector_usize_8, size_SmallZoneVector_MapRef_4, size_SmallZoneVector_MapRef_8,
    size_SmallZoneVector_OpIndex_16, size_SmallZoneVector_OpIndex_4, size_UniqueArray_WasmDeoptEntry,
    size_UniqueArray_const_WasmCodeRange, size_UniqueArray_const_u8, size_UniqueArray_u32, size_UseIntervalVector,
    size_UsePositionVector, size_ValueType_1, size_ValueType_2, size_Vector_OpIndex, size_Vector_ValueNode_ptr,
    size_Vector_const_OpIndex, size_Vector_const_WellKnownImport, size_ZoneVector_LoopInfo, size_ZoneVector_MapRef,
    size_ZoneVector_OpIndex, size_ZoneVector_UseInterval, size_ZoneVector_WasmInliningPosition, size_ZoneVector_u32,
    size_ZoneVector_u8, size_a400, size_a49d, size_array_DirectHandle_Object_1, size_array_DirectHandle_Object_2,
    size_array_RegisterRepresentation_0, size_array_RegisterRepresentation_1, size_array_RegisterRepresentation_2,
    size_array_RegisterRepresentation_3, size_array_i8_128, size_array_member_108, size_array_member_111,
    size_array_member_112, size_array_member_122, size_array_member_140, size_array_member_154, size_array_member_42,
    size_array_member_43, size_array_member_44, size_array_member_45, size_array_member_48, size_array_member_51,
    size_array_member_56, size_array_member_94, size_array_member_95, size_b991, size_be6c, size_e101,
    size_span_const_u8, size_string, size_string_view, size_u8_16, size_u8_17, size_vector_UnpublishedWasmCode,
    size_vector_ValueType, size_vector_VirtualMemory, size_vector_WasmCode_ptr, size_vector_WasmCompilationResult,
    size_vector_WasmCompilationUnit, size_vector_WellKnownImport, size_vector_f32, size_vector_f64, size_vector_i32,
    size_vector_u16, size_vector_u32, size_vector_u8, size_vector_usize,
};
use crate::src::copies::lib::__utility::pair::pair_ValueNode_ptr_InputLocation;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_UnpublishedWasmCode, vector_ValueType, vector_VirtualMemory, vector_WasmCode_ptr,
    vector_WasmCompilationResult, vector_WasmCompilationUnit, vector_WellKnownImport, vector_f32, vector_f64,
    vector_i32, vector_u32, vector_u8,
};
use crate::src::copies::lib::array::{
    array_DirectHandle_Object_1, array_DirectHandle_Object_2, array_LifetimePosition_32,
    array_MaybeRegisterRepresentation_0, array_MaybeRegisterRepresentation_1, array_MaybeRegisterRepresentation_2,
    array_MaybeRegisterRepresentation_3, array_MaybeRegisterRepresentation_4, array_RegisterRepresentation_0,
    array_RegisterRepresentation_1, array_RegisterRepresentation_2, array_RegisterRepresentation_3, array_i8_100,
    array_i8_128, array_member_108, array_member_111, array_member_112, array_member_122, array_member_140,
    array_member_154, array_member_42, array_member_43, array_member_44, array_member_45, array_member_48,
    array_member_51, array_member_56, array_member_94, array_member_95,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_DirectHandle_Object, initializer_list_MapRef, initializer_list_OpIndex,
    initializer_list_UseCounterFeature, initializer_list_V_Any, initializer_list_ValueBase_FullValidationTag,
    initializer_list_ValueBase_NoValidationTag, initializer_list_ValueNode_ptr, initializer_list_ValueType,
    initializer_list_bool, initializer_list_const_ValueNode_ptr, initializer_list_f32, initializer_list_f64,
    initializer_list_u32, initializer_list_usize, std__initializer_list_Snapshot_0004d,
    std__initializer_list_Snapshot_25195, std__initializer_list_Snapshot_5658b, std__initializer_list_Snapshot_7f4a8,
    std__initializer_list_Snapshot_947fb, std__initializer_list_Snapshot_a381a, std__initializer_list_Snapshot_a8170,
    std__initializer_list_Snapshot_cb2d3, std__initializer_list_Snapshot_e85c6, std__initializer_list_Value_08770,
    std__initializer_list_Value_e173b,
};
use crate::src::copies::lib::span::{
    __Cr_span_CatchCase_9162d, __Cr_span_CatchCase_c9cf0, __Cr_span_Entry_01e6b, __Cr_span_Entry_13f87,
    __Cr_span_Entry_20f95, __Cr_span_Entry_2690a, __Cr_span_Entry_292b3, __Cr_span_Entry_2bb64, __Cr_span_Entry_3412b,
    __Cr_span_Entry_36977, __Cr_span_Entry_40701, __Cr_span_Entry_4d23f, __Cr_span_Entry_611b6, __Cr_span_Entry_6c445,
    __Cr_span_Entry_6e1ff, __Cr_span_Entry_7ec11, __Cr_span_Entry_8538d, __Cr_span_Entry_99cde, __Cr_span_Entry_a674f,
    __Cr_span_Entry_ace6a, __Cr_span_Entry_c25dd, __Cr_span_Entry_c304d, __Cr_span_Entry_c88a3, __Cr_span_Entry_d6a6e,
    __Cr_span_LastInputIndex_22c5e, __Cr_span_LastInputIndex_c837c, __Cr_span_LogEntry_04333, __Cr_span_LogEntry_06de9,
    __Cr_span_LogEntry_4e3fc, __Cr_span_LogEntry_524cf, __Cr_span_LogEntry_65127, __Cr_span_LogEntry_8bfde,
    __Cr_span_LogEntry_92a96, __Cr_span_LogEntry_a28c0, __Cr_span_LogEntry_bf4df, __Cr_span_LogEntry_cbac6,
    __Cr_span_LogEntry_d1b1c, __Cr_span_Snapshot_09cc1, __Cr_span_Snapshot_25613, __Cr_span_Snapshot_2565c,
    __Cr_span_Snapshot_2e24b, __Cr_span_Snapshot_30603, __Cr_span_Snapshot_4d395, __Cr_span_Snapshot_5da88,
    __Cr_span_Snapshot_81775, __Cr_span_Snapshot_a76ea, __Cr_span_Snapshot_e3dd7, __Cr_span_Snapshot_ed584,
    __Cr_span_Value_3240a, __Cr_span_Value_96650, __Cr_span_Value_a8f94, __Cr_span_Value_e75bb,
    __Cr_span_const_AstRawString_ptr_c2b93, __Cr_span_const_AstRawString_ptr_c6b1c, __Cr_span_const_Snapshot_2ee18,
    __Cr_span_const_Snapshot_6377f, __Cr_span_const_Snapshot_73a51, __Cr_span_const_Snapshot_9bb75,
    __Cr_span_const_Snapshot_a8ff6, __Cr_span_const_Snapshot_bb8c1, __Cr_span_const_Snapshot_bdf5d,
    __Cr_span_const_Snapshot_caab5, __Cr_span_const_Snapshot_e7664, __Cr_span_const_Snapshot_f18bf,
    __Cr_span_const_Snapshot_f416d, __Cr_span_const_Type_c2d33, __Cr_span_const_Value_0da5d,
    __Cr_span_const_Value_b04b2, span_2ee4, span_467b, span_48f6, span_5f51, span_Block, span_BlockState,
    span_Block_ptr, span_CallSiteFeedback, span_CanonicalType, span_Case, span_CharacterRange, span_ContextScopeInfo,
    span_DirectHandle_InternalizedString, span_DirectHandle_Map, span_DirectHandle_Object, span_DirectHandle_String_,
    span_EffectHandler, span_Flag, span_HAMT_ValueNode_ptr_Range, span_Handle_Map, span_HandlerCase,
    span_InliningTree_ptr, span_Instr, span_Instruction, span_Label_ptr, span_LifetimePosition, span_LiftoffVarState,
    span_Local_Value, span_LoopInfo, span_MachineType, span_MapRef, span_MaybeRegisterRepresentation, span_Node_ptr,
    span_ObjectData_ptr, span_OpIndex, span_PreparseDataBuilder_ptr, span_RegisterRepresentation,
    span_TrappingInstructionData, span_Tree_ptr, span_Type, span_UnpublishedWasmCode, span_UseCounterFeature,
    span_UsePosition_ptr, span_V_Any, span_V_BigInt, span_V_Boolean, span_V_Float64, span_V_HeapObject,
    span_V_InternalizedString, span_V_Map, span_V_Number, span_V_Object, span_V_Smi, span_V_String_,
    span_V_Union_HeapNumber_Undefined, span_V_Union_Smi_HeapNumber_Undefined, span_V_WasmFuncRef, span_V_Word32,
    span_V_Word64, span_ValueBase_FullValidationTag, span_ValueBase_NoValidationTag, span_ValueNode_ptr,
    span_ValueType, span_Vector_InliningTree_ptr, span_VirtualMemory, span_WasmCode_ptr, span_WasmCompilationResult,
    span_WasmCompilationUnit, span_WasmDeoptEntry, span_WasmInliningPosition, span_WasmValue, span_WellKnownImport,
    span_a8a6, span_ab9c, span_b3a8, span_bool, span_c866, span_const_CanonicalType, span_const_CanonicalValueType,
    span_const_CharacterRange, span_const_DirectHandle_AccessorInfo, span_const_DirectHandle_Map,
    span_const_DirectHandle_Object, span_const_DirectHandle_Script, span_const_DirectHandle_String_,
    span_const_Expression_ptr, span_const_Field, span_const_Handle_Map, span_const_Instr, span_const_Instruction,
    span_const_Label_ptr, span_const_LifetimePosition, span_const_LiftoffVarState, span_const_LoopInfo,
    span_const_MachineType, span_const_MapMaskAndOr, span_const_MapRef, span_const_ObjectLiteralProperty_ptr,
    span_const_OpIndex, span_const_ParallelRegisterMoveTuple, span_const_PreparseDataBuilder_ptr,
    span_const_RegisterRepresentation, span_const_Statement_ptr, span_const_StoreObservability,
    span_const_TrappingInstructionData, span_const_Tree_ptr, span_const_UseCounterFeature, span_const_UseInterval,
    span_const_V_Any, span_const_ValueBase_NoValidationTag, span_const_ValueKind, span_const_ValueNode_ptr,
    span_const_ValueType, span_const_WasmCodeRange, span_const_WasmCode_ptr, span_const_WellKnownImport,
    span_const_bool, span_const_f32, span_const_f64, span_const_i32, span_const_i8, span_const_member, span_const_u16,
    span_const_u32, span_const_u8, span_const_usize, span_i32, span_pair_ValueNode_ptr_InputLocation, span_u16,
    span_u32, span_u8, span_usize,
};
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleSmallVector_Object_8, DirectHandleVector_Object, DirectHandle_AccessorInfo,
    DirectHandle_ExposedTrustedObject, DirectHandle_FunctionTemplateInfo, DirectHandle_InstructionStream,
    DirectHandle_InterceptorInfo, DirectHandle_InternalizedString, DirectHandle_Map, DirectHandle_Object,
    DirectHandle_Script, DirectHandle_String_, Handle_Map, MapHandles,
};
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_ir::{Field, ValueNode};
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_LastInputIndex, NfaInterpreter_u8_LastInputIndex,
};
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler_ParallelRegisterMoveTuple;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    CatchCase, HandlerCase, ValueBase_FullValidationTag, ValueBase_NoValidationTag,
};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::BodyGen_CatchCase;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::value_type::{CanonicalValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::wasm::wasm_value::WasmValue;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_bool {
    pub span_: span_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_i8 {
    pub span_: span_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_bool {
    pub span_: span_const_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_i8 {
    pub span_: span_const_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_f64 {
    pub span_: span_const_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_f32 {
    pub span_: span_const_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_i32 {
    pub span_: span_const_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_u8 {
    pub span_: span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_u32 {
    pub span_: span_const_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_usize {
    pub span_: span_const_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_u16 {
    pub span_: span_const_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_UseCounterFeature {
    pub span_: span_const_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_AstRawString_ptr_98f7f {
    pub span_: __Cr_span_const_AstRawString_ptr_c2b93,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_AstRawString_ptr_20537 {
    pub span_: __Cr_span_const_AstRawString_ptr_c6b1c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_DirectHandle_AccessorInfo {
    pub span_: span_const_DirectHandle_AccessorInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_4064 {
    pub span_: span_ab9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_91c8 {
    pub span_: span_c866,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_0add {
    pub span_: span_2ee4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_3445 {
    pub span_: span_5f51,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_DirectHandle_Map {
    pub span_: span_const_DirectHandle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_DirectHandle_Object {
    pub span_: span_const_DirectHandle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_DirectHandle_Script {
    pub span_: span_const_DirectHandle_Script,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_DirectHandle_String_ {
    pub span_: span_const_DirectHandle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Handle_Map {
    pub span_: span_const_Handle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_MachineType {
    pub span_: span_const_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_LifetimePosition {
    pub span_: span_const_LifetimePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_LoopInfo {
    pub span_: span_const_LoopInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_MapRef {
    pub span_: span_const_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_UseInterval {
    pub span_: span_const_UseInterval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Instr {
    pub span_: span_const_Instr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_MapMaskAndOr {
    pub span_: span_const_MapMaskAndOr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_561c {
    pub span_: span_a8a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_OpIndex {
    pub span_: span_const_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_RegisterRepresentation {
    pub span_: span_const_RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_16db9 {
    pub span_: __Cr_span_const_Snapshot_6377f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_08047 {
    pub span_: __Cr_span_const_Snapshot_e7664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_413f4 {
    pub span_: __Cr_span_const_Snapshot_bdf5d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_e95c6 {
    pub span_: __Cr_span_const_Snapshot_bb8c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_d349a {
    pub span_: __Cr_span_const_Snapshot_f18bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_c0b00 {
    pub span_: __Cr_span_const_Snapshot_f416d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_7996d {
    pub span_: __Cr_span_const_Snapshot_caab5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_dcefe {
    pub span_: __Cr_span_const_Snapshot_9bb75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_f9634 {
    pub span_: __Cr_span_const_Snapshot_73a51,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_df2df {
    pub span_: __Cr_span_const_Snapshot_2ee18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_215e4 {
    pub span_: __Cr_span_const_Snapshot_a8ff6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_StoreObservability {
    pub span_: span_const_StoreObservability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Type {
    pub span_: __Cr_span_const_Type_c2d33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_V_Any {
    pub span_: span_const_V_Any,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Value_91c72 {
    pub span_: __Cr_span_const_Value_b04b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Field {
    pub span_: span_const_Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_CharacterRange {
    pub span_: span_const_CharacterRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Instruction {
    pub span_: span_const_Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_TrappingInstructionData {
    pub span_: span_const_TrappingInstructionData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Value_fc72b {
    pub span_: __Cr_span_const_Value_0da5d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_CanonicalValueType {
    pub span_: span_const_CanonicalValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ParallelRegisterMoveTuple {
    pub span_: span_const_ParallelRegisterMoveTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_LiftoffVarState {
    pub span_: span_const_LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_CanonicalType {
    pub span_: span_const_CanonicalType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_013e {
    pub span_: span_48f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ValueBase_NoValidationTag {
    pub span_: span_const_ValueBase_NoValidationTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ValueKind {
    pub span_: span_const_ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ValueType {
    pub span_: span_const_ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_WasmCodeRange {
    pub span_: span_const_WasmCodeRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_WellKnownImport {
    pub span_: span_const_WellKnownImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_i32 {
    pub span_: span_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_pair_ValueNode_ptr_InputLocation {
    pub span_: span_pair_ValueNode_ptr_InputLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_u8 {
    pub span_: span_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_u32 {
    pub span_: span_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_usize {
    pub span_: span_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_u16 {
    pub span_: span_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_UseCounterFeature {
    pub span_: span_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Local_Value {
    pub span_: span_Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_f5a2 {
    pub span_: span_467b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Vector_InliningTree_ptr {
    pub span_: span_Vector_InliningTree_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_DirectHandle_InternalizedString {
    pub span_: span_DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_DirectHandle_Map {
    pub span_: span_DirectHandle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_DirectHandle_Object {
    pub span_: span_DirectHandle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_DirectHandle_String_ {
    pub span_: span_DirectHandle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Expression_ptr {
    pub span_: span_const_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Flag {
    pub span_: span_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Handle_Map {
    pub span_: span_Handle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Label_ptr {
    pub span_: span_Label_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Label_ptr {
    pub span_: span_const_Label_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_MachineType {
    pub span_: span_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ObjectLiteralProperty_ptr {
    pub span_: span_const_ObjectLiteralProperty_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_PreparseDataBuilder_ptr {
    pub span_: span_PreparseDataBuilder_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_PreparseDataBuilder_ptr {
    pub span_: span_const_PreparseDataBuilder_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Statement_ptr {
    pub span_: span_const_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_VirtualMemory {
    pub span_: span_VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmInliningPosition {
    pub span_: span_WasmInliningPosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_LifetimePosition {
    pub span_: span_LifetimePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_LoopInfo {
    pub span_: span_LoopInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_MapRef {
    pub span_: span_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Node_ptr {
    pub span_: span_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ObjectData_ptr {
    pub span_: span_ObjectData_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_UsePosition_ptr {
    pub span_: span_UsePosition_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Block_ptr {
    pub span_: span_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Block {
    pub span_: span_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_EffectHandler {
    pub span_: span_EffectHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Instr {
    pub span_: span_Instr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_92af1 {
    pub span_: __Cr_span_Entry_a674f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_65b36 {
    pub span_: __Cr_span_Entry_611b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_a1274 {
    pub span_: __Cr_span_Entry_4d23f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_MaybeRegisterRepresentation {
    pub span_: span_MaybeRegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_OpIndex {
    pub span_: span_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_RegisterRepresentation {
    pub span_: span_RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_7f1f9 {
    pub span_: __Cr_span_LogEntry_cbac6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_39308 {
    pub span_: __Cr_span_Snapshot_2e24b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_4080d {
    pub span_: __Cr_span_LogEntry_92a96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_e525a {
    pub span_: __Cr_span_Snapshot_e3dd7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_77ca8 {
    pub span_: __Cr_span_LogEntry_524cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_4ef60 {
    pub span_: __Cr_span_Snapshot_09cc1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_004ae {
    pub span_: __Cr_span_LogEntry_bf4df,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_3fbed {
    pub span_: __Cr_span_Snapshot_25613,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_f0939 {
    pub span_: __Cr_span_LogEntry_8bfde,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_76ed7 {
    pub span_: __Cr_span_Snapshot_ed584,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_e5094 {
    pub span_: __Cr_span_LogEntry_65127,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_d45b5 {
    pub span_: __Cr_span_Snapshot_30603,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_7e473 {
    pub span_: __Cr_span_LogEntry_4e3fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_d75dc {
    pub span_: __Cr_span_Snapshot_a76ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_09994 {
    pub span_: __Cr_span_LogEntry_04333,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_cdd58 {
    pub span_: __Cr_span_Snapshot_81775,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_c2350 {
    pub span_: __Cr_span_LogEntry_d1b1c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_ce224 {
    pub span_: __Cr_span_Snapshot_4d395,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_bf215 {
    pub span_: __Cr_span_LogEntry_06de9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_169c0 {
    pub span_: __Cr_span_Snapshot_5da88,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_1c4ff {
    pub span_: __Cr_span_LogEntry_a28c0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Snapshot_8b07d {
    pub span_: __Cr_span_Snapshot_2565c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Case {
    pub span_: span_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Type {
    pub span_: span_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_BigInt {
    pub span_: span_V_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Boolean {
    pub span_: span_V_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_HeapObject {
    pub span_: span_V_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_InternalizedString {
    pub span_: span_V_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Map {
    pub span_: span_V_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Object {
    pub span_: span_V_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Smi {
    pub span_: span_V_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_String_ {
    pub span_: span_V_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_3e2f {
    pub span_: span_b3a8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Union_HeapNumber_Undefined {
    pub span_: span_V_Union_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Union_Smi_HeapNumber_Undefined {
    pub span_: span_V_Union_Smi_HeapNumber_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Number {
    pub span_: span_V_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_WasmFuncRef {
    pub span_: span_V_WasmFuncRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Any {
    pub span_: span_V_Any,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Float64 {
    pub span_: span_V_Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Word32 {
    pub span_: span_V_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_V_Word64 {
    pub span_: span_V_Word64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_18560 {
    pub span_: __Cr_span_Entry_6c445,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_99d9a {
    pub span_: __Cr_span_Entry_6e1ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_8c49e {
    pub span_: __Cr_span_Entry_20f95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_07d57 {
    pub span_: __Cr_span_Entry_99cde,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_7417c {
    pub span_: __Cr_span_Entry_292b3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_28f3a {
    pub span_: __Cr_span_Entry_8538d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_ade58 {
    pub span_: __Cr_span_Entry_c304d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_f64bf {
    pub span_: __Cr_span_Entry_40701,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_b3aa8 {
    pub span_: __Cr_span_Entry_2690a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_e8d22 {
    pub span_: __Cr_span_Entry_3412b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_7d762 {
    pub span_: __Cr_span_Entry_d6a6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_ff835 {
    pub span_: __Cr_span_Entry_c25dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_db2a8 {
    pub span_: __Cr_span_Entry_2bb64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_ec614 {
    pub span_: __Cr_span_Entry_7ec11,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_d1a7b {
    pub span_: __Cr_span_Entry_01e6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_44e44 {
    pub span_: __Cr_span_Entry_36977,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_6a04b {
    pub span_: __Cr_span_Entry_13f87,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_6d489 {
    pub span_: __Cr_span_Entry_c88a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_f4f25 {
    pub span_: __Cr_span_Entry_ace6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Value_2efc9 {
    pub span_: __Cr_span_Value_3240a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ContextScopeInfo {
    pub span_: span_ContextScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_HAMT_ValueNode_ptr_Range {
    pub span_: span_HAMT_ValueNode_ptr_Range,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_BlockState {
    pub span_: span_BlockState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ValueNode_ptr {
    pub span_: span_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_ValueNode_ptr {
    pub span_: span_const_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LastInputIndex_04601 {
    pub span_: __Cr_span_LastInputIndex_c837c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LastInputIndex_d4056 {
    pub span_: __Cr_span_LastInputIndex_22c5e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_CharacterRange {
    pub span_: span_CharacterRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Instruction {
    pub span_: span_Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Tree_ptr {
    pub span_: span_Tree_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Tree_ptr {
    pub span_: span_const_Tree_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_TrappingInstructionData {
    pub span_: span_TrappingInstructionData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Value_747de {
    pub span_: __Cr_span_Value_e75bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_CallSiteFeedback {
    pub span_: span_CallSiteFeedback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_CatchCase_d7e83 {
    pub span_: __Cr_span_CatchCase_c9cf0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Value_b8867 {
    pub span_: __Cr_span_Value_a8f94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Value_4f451 {
    pub span_: __Cr_span_Value_96650,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_HandlerCase {
    pub span_: span_HandlerCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_InliningTree_ptr {
    pub span_: span_InliningTree_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_LiftoffVarState {
    pub span_: span_LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_CanonicalType {
    pub span_: span_CanonicalType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_UnpublishedWasmCode {
    pub span_: span_UnpublishedWasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ValueBase_FullValidationTag {
    pub span_: span_ValueBase_FullValidationTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ValueBase_NoValidationTag {
    pub span_: span_ValueBase_NoValidationTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_ValueType {
    pub span_: span_ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmCode_ptr {
    pub span_: span_WasmCode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_WasmCode_ptr {
    pub span_: span_const_WasmCode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmCompilationResult {
    pub span_: span_WasmCompilationResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmCompilationUnit {
    pub span_: span_WasmCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmDeoptEntry {
    pub span_: span_WasmDeoptEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WasmValue {
    pub span_: span_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_WellKnownImport {
    pub span_: span_WellKnownImport,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_CatchCase_6ada0 {
    pub span_: __Cr_span_CatchCase_9162d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_member {
    pub span_: span_const_member,
}

impl Vector_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_bool::new() } }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_i32::new() } }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_u8::new() } }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_u16::new() } }
}

impl Vector_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_DirectHandle_Object::new() } }
}

impl Vector_const_LoopInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_LoopInfo::new() } }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_a8a6::new() } }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_OpIndex::new() } }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_RegisterRepresentation::new() } }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_CanonicalValueType::new() } }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_ValueType::new() } }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_WasmCodeRange::new() } }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_i32::new() } }
}

impl Vector_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_pair_ValueNode_ptr_InputLocation::new() } }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_u8::new() } }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_Vector_InliningTree_ptr::new() } }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_DirectHandle_Object::new() } }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_PreparseDataBuilder_ptr::new() } }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_UsePosition_ptr::new() } }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_Block_ptr::new() } }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_EffectHandler::new() } }
}

impl base_Vector_Entry_92af1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_Entry_a674f::new() } }
}

impl base_Vector_Entry_65b36 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_Entry_611b6::new() } }
}

impl base_Vector_Entry_a1274 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_Entry_4d23f::new() } }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_OpIndex::new() } }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_ValueNode_ptr::new() } }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_const_ValueNode_ptr::new() } }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_CatchCase_c9cf0::new() } }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_InliningTree_ptr::new() } }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_ValueType::new() } }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_WasmCompilationUnit::new() } }
}

impl Vector_bool {
    #[inline]
    pub unsafe fn new_bool_ptr(data: *mut bool, length: usize) -> Self {
        Self { span_: span_bool::new_bool_ptr(data, length) }
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn new_i8_ptr(data: *mut i8, length: usize) -> Self { Self { span_: span_i8::new_i8_ptr(data, length) } }
}

impl Vector_const_bool {
    #[inline]
    pub unsafe fn new(data: *const bool, length: usize) -> Self {
        Self { span_: span_const_bool::new_const_bool_ptr(data, length) }
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        Self { span_: span_const_i8::new_const_i8_ptr(data, length) }
    }
}

impl Vector_const_f64 {
    #[inline]
    pub unsafe fn new(data: *const f64, length: usize) -> Self {
        Self { span_: span_const_f64::new_const_f64_ptr(data, length) }
    }
}

impl Vector_const_f32 {
    #[inline]
    pub unsafe fn new(data: *const f32, length: usize) -> Self {
        Self { span_: span_const_f32::new_const_f32_ptr(data, length) }
    }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn new_i32_ptr(data: *const i32, length: usize) -> Self {
        Self { span_: span_const_i32::new_const_i32_ptr(data, length) }
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn new_u8_ptr(data: *const u8, length: usize) -> Self {
        Self { span_: span_const_u8::new_const_u8_ptr(data, length) }
    }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn new(data: *const u32, length: usize) -> Self {
        Self { span_: span_const_u32::new_const_u32_ptr(data, length) }
    }
}

impl Vector_const_usize {
    #[inline]
    pub unsafe fn new(data: *const usize, length: usize) -> Self {
        Self { span_: span_const_usize::new_const_usize_ptr(data, length) }
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn new_u16_ptr(data: *const u16, length: usize) -> Self {
        Self { span_: span_const_u16::new_const_u16_ptr(data, length) }
    }
}

impl Vector_const_UseCounterFeature {
    #[inline]
    pub unsafe fn new(data: *const Isolate_UseCounterFeature, length: usize) -> Self {
        Self { span_: span_const_UseCounterFeature::new_const_UseCounterFeature_ptr(data, length) }
    }
}

impl base_Vector_const_AstRawString_ptr_98f7f {
    #[inline]
    pub unsafe fn new(data: *mut *const AstRawString, length: usize) -> Self {
        Self { span_: __Cr_span_const_AstRawString_ptr_c2b93::new_AstRawString_ptr_ptr(data, length) }
    }
}

impl base_Vector_const_AstRawString_ptr_20537 {
    #[inline]
    pub unsafe fn new(data: *const *const AstRawString, length: usize) -> Self {
        Self { span_: __Cr_span_const_AstRawString_ptr_c6b1c::new_const_AstRawString_ptr_ptr(data, length) }
    }
}

impl Vector_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_AccessorInfo, length: usize) -> Self {
        Self { span_: span_const_DirectHandle_AccessorInfo::new_ae6f(data, length) }
    }
}

impl Vector_4064 {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_ExposedTrustedObject, length: usize) -> Self {
        Self { span_: span_ab9c::new_20df(data, length) }
    }
}

impl Vector_91c8 {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_FunctionTemplateInfo, length: usize) -> Self {
        Self { span_: span_c866::new_80fa(data, length) }
    }
}

impl Vector_0add {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_InstructionStream, length: usize) -> Self {
        Self { span_: span_2ee4::new_b108(data, length) }
    }
}

impl Vector_3445 {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_InterceptorInfo, length: usize) -> Self {
        Self { span_: span_5f51::new_9621(data, length) }
    }
}

impl Vector_const_DirectHandle_Map {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_Map, length: usize) -> Self {
        Self { span_: span_const_DirectHandle_Map::new_const_DirectHandle_Map_ptr(data, length) }
    }
}

impl Vector_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn new_DirectHandle_Object_ptr(data: *const DirectHandle_Object, length: usize) -> Self {
        Self { span_: span_const_DirectHandle_Object::new_const_DirectHandle_Object_ptr(data, length) }
    }
}

impl Vector_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_Script, length: usize) -> Self {
        Self { span_: span_const_DirectHandle_Script::new_const_DirectHandle_Script_ptr(data, length) }
    }
}

impl Vector_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn new(data: *const DirectHandle_String_, length: usize) -> Self {
        Self { span_: span_const_DirectHandle_String_::new_const_DirectHandle_String__ptr(data, length) }
    }
}

impl Vector_const_Handle_Map {
    #[inline]
    pub unsafe fn new(data: *const Handle_Map, length: usize) -> Self {
        Self { span_: span_const_Handle_Map::new_const_Handle_Map_ptr(data, length) }
    }
}

impl Vector_const_MachineType {
    #[inline]
    pub unsafe fn new(data: *const MachineType, length: usize) -> Self {
        Self { span_: span_const_MachineType::new_const_MachineType_ptr(data, length) }
    }
}

impl Vector_const_LoopInfo {
    #[inline]
    pub unsafe fn new_LoopInfo_ptr(data: *const LoopInfo, length: usize) -> Self {
        Self { span_: span_const_LoopInfo::new_const_LoopInfo_ptr(data, length) }
    }
}

impl Vector_const_MapRef {
    #[inline]
    pub unsafe fn new(data: *const MapRef, length: usize) -> Self {
        Self { span_: span_const_MapRef::new_const_MapRef_ptr(data, length) }
    }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn new(data: *const UseInterval, length: usize) -> Self {
        Self { span_: span_const_UseInterval::new_const_UseInterval_ptr(data, length) }
    }
}

impl Vector_const_Instr {
    #[inline]
    pub unsafe fn new(data: *const FrameStateData_Instr, length: usize) -> Self {
        Self { span_: span_const_Instr::new_const_Instr_ptr(data, length) }
    }
}

impl Vector_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn new(data: *const MapMaskAndOr, length: usize) -> Self {
        Self { span_: span_const_MapMaskAndOr::new_const_MapMaskAndOr_ptr(data, length) }
    }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn new_MaybeRegisterRepresentation_ptr(data: *const MaybeRegisterRepresentation, length: usize) -> Self {
        Self { span_: span_a8a6::new_cee6(data, length) }
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ptr(data: *const OpIndex, length: usize) -> Self {
        Self { span_: span_const_OpIndex::new_const_OpIndex_ptr(data, length) }
    }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn new_RegisterRepresentation_ptr(data: *const RegisterRepresentation, length: usize) -> Self {
        Self { span_: span_const_RegisterRepresentation::new_const_RegisterRepresentation_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_bool_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_6377f::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_const_ValueNode_ptr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_e7664::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_MapMaskAndOr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_bdf5d::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn new(data: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_bb8c1::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_OpIndex_VariableData_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_f18bf::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn new(data: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_f416d::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_8e6a_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_caab5::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_Type_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_9bb75::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_ValueNode_ptr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_73a51::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn new(data: *const FieldValuesTable_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_2ee18::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_ValueType_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_a8ff6::new_const_Snapshot_ptr(data, length) }
    }
}

impl Vector_const_StoreObservability {
    #[inline]
    pub unsafe fn new(data: *const StoreObservability, length: usize) -> Self {
        Self { span_: span_const_StoreObservability::new_const_StoreObservability_ptr(data, length) }
    }
}

impl Vector_const_Type {
    #[inline]
    pub unsafe fn new(data: *const Type, length: usize) -> Self {
        Self { span_: __Cr_span_const_Type_c2d33::new_const_Type_ptr(data, length) }
    }
}

impl Vector_const_V_Any {
    #[inline]
    pub unsafe fn new(data: *const V_Any, length: usize) -> Self {
        Self { span_: span_const_V_Any::new_const_V_Any_ptr(data, length) }
    }
}

impl base_Vector_const_Value_91c72 {
    #[inline]
    pub unsafe fn new(data: *const Value, length: usize) -> Self {
        Self { span_: __Cr_span_const_Value_b04b2::new_const_Value_ptr(data, length) }
    }
}

impl Vector_const_CharacterRange {
    #[inline]
    pub unsafe fn new(data: *const CharacterRange, length: usize) -> Self {
        Self { span_: span_const_CharacterRange::new_const_CharacterRange_ptr(data, length) }
    }
}

impl Vector_const_Instruction {
    #[inline]
    pub unsafe fn new(data: *const Instruction, length: usize) -> Self {
        Self { span_: span_const_Instruction::new_const_Instruction_ptr(data, length) }
    }
}

impl Vector_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn new(data: *const TrappingInstructionData, length: usize) -> Self {
        Self { span_: span_const_TrappingInstructionData::new_ab3c(data, length) }
    }
}

impl base_Vector_const_Value_fc72b {
    #[inline]
    pub unsafe fn new(data: *const crate::src::wasm::turboshaft_graph_interface::Value, length: usize) -> Self {
        Self { span_: __Cr_span_const_Value_0da5d::new_const_Value_ptr(data, length) }
    }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn new_CanonicalValueType_ptr(data: *const CanonicalValueType, length: usize) -> Self {
        Self { span_: span_const_CanonicalValueType::new_const_CanonicalValueType_ptr(data, length) }
    }
}

impl Vector_const_LiftoffVarState {
    #[inline]
    pub unsafe fn new(data: *const LiftoffVarState, length: usize) -> Self {
        Self { span_: span_const_LiftoffVarState::new_const_LiftoffVarState_ptr(data, length) }
    }
}

impl Vector_const_CanonicalType {
    #[inline]
    pub unsafe fn new(data: *const TypeCanonicalizer_CanonicalType, length: usize) -> Self {
        Self { span_: span_const_CanonicalType::new_const_CanonicalType_ptr(data, length) }
    }
}

impl Vector_013e {
    #[inline]
    pub unsafe fn new(data: *const ValueBase_FullValidationTag, length: usize) -> Self {
        Self { span_: span_48f6::new_4494(data, length) }
    }
}

impl Vector_const_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn new(data: *const ValueBase_NoValidationTag, length: usize) -> Self {
        Self { span_: span_const_ValueBase_NoValidationTag::new_6f32(data, length) }
    }
}

impl Vector_const_ValueKind {
    #[inline]
    pub unsafe fn new(data: *const ValueKind, length: usize) -> Self {
        Self { span_: span_const_ValueKind::new_const_ValueKind_ptr(data, length) }
    }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn new_ValueType_ptr(data: *const ValueType, length: usize) -> Self {
        Self { span_: span_const_ValueType::new_const_ValueType_ptr(data, length) }
    }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn new_WasmCodeRange_ptr(data: *const WasmCodeRange, length: usize) -> Self {
        Self { span_: span_const_WasmCodeRange::new_const_WasmCodeRange_ptr(data, length) }
    }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn new(data: *const WellKnownImport, length: usize) -> Self {
        Self { span_: span_const_WellKnownImport::new_const_WellKnownImport_ptr(data, length) }
    }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn new_i32_ptr(data: *mut i32, length: usize) -> Self {
        Self { span_: span_i32::new_i32_ptr(data, length) }
    }
}

impl Vector_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn new_pair_ValueNode_ptr_InputLocation_ptr(
        data: *mut pair_ValueNode_ptr_InputLocation,
        length: usize,
    ) -> Self {
        Self { span_: span_pair_ValueNode_ptr_InputLocation::new_ab05(data, length) }
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn new_u8_ptr(data: *mut u8, length: usize) -> Self { Self { span_: span_u8::new_u8_ptr(data, length) } }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn new(data: *mut u32, length: usize) -> Self { Self { span_: span_u32::new_u32_ptr(data, length) } }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn new(data: *mut usize, length: usize) -> Self {
        Self { span_: span_usize::new_usize_ptr(data, length) }
    }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn new(data: *mut u16, length: usize) -> Self { Self { span_: span_u16::new_u16_ptr(data, length) } }
}

impl Vector_UseCounterFeature {
    #[inline]
    pub unsafe fn new(data: *mut Isolate_UseCounterFeature, length: usize) -> Self {
        Self { span_: span_UseCounterFeature::new_UseCounterFeature_ptr(data, length) }
    }
}

impl Vector_Local_Value {
    #[inline]
    pub unsafe fn new(data: *mut Local_Value, length: usize) -> Self {
        Self { span_: span_Local_Value::new_Local_Value_ptr(data, length) }
    }
}

impl Vector_f5a2 {
    #[inline]
    pub unsafe fn new(data: *mut ThreadedListBase_LessEqualConstraint_EmptyBase, length: usize) -> Self {
        Self { span_: span_467b::new_df2a(data, length) }
    }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new_Vector_InliningTree_ptr_ptr(data: *mut Vector_InliningTree_ptr, length: usize) -> Self {
        Self { span_: span_Vector_InliningTree_ptr::new_Vector_InliningTree_ptr_ptr(data, length) }
    }
}

impl Vector_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn new(data: *mut DirectHandle_InternalizedString, length: usize) -> Self {
        Self { span_: span_DirectHandle_InternalizedString::new_a974(data, length) }
    }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn new(data: *mut DirectHandle_Map, length: usize) -> Self {
        Self { span_: span_DirectHandle_Map::new_DirectHandle_Map_ptr(data, length) }
    }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn new_DirectHandle_Object_ptr(data: *mut DirectHandle_Object, length: usize) -> Self {
        Self { span_: span_DirectHandle_Object::new_DirectHandle_Object_ptr(data, length) }
    }
}

impl Vector_DirectHandle_String_ {
    #[inline]
    pub unsafe fn new(data: *mut DirectHandle_String_, length: usize) -> Self {
        Self { span_: span_DirectHandle_String_::new_DirectHandle_String__ptr(data, length) }
    }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut Expression, length: usize) -> Self {
        Self { span_: span_const_Expression_ptr::new_const_Expression_ptr_ptr(data, length) }
    }
}

impl Vector_Flag {
    #[inline]
    pub unsafe fn new(data: *mut Flag, length: usize) -> Self { Self { span_: span_Flag::new_Flag_ptr(data, length) } }
}

impl Vector_Handle_Map {
    #[inline]
    pub unsafe fn new(data: *mut Handle_Map, length: usize) -> Self {
        Self { span_: span_Handle_Map::new_Handle_Map_ptr(data, length) }
    }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut Label, length: usize) -> Self {
        Self { span_: span_Label_ptr::new_Label_ptr_ptr(data, length) }
    }
}

impl Vector_const_Label_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut Label, length: usize) -> Self {
        Self { span_: span_const_Label_ptr::new_const_Label_ptr_ptr(data, length) }
    }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn new(data: *mut MachineType, length: usize) -> Self {
        Self { span_: span_MachineType::new_MachineType_ptr(data, length) }
    }
}

impl Vector_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut ObjectLiteralProperty, length: usize) -> Self {
        Self { span_: span_const_ObjectLiteralProperty_ptr::new_e438(data, length) }
    }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new_PreparseDataBuilder_ptr_ptr(data: *mut *mut PreparseDataBuilder, length: usize) -> Self {
        Self { span_: span_PreparseDataBuilder_ptr::new_PreparseDataBuilder_ptr_ptr(data, length) }
    }
}

impl Vector_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut PreparseDataBuilder, length: usize) -> Self {
        Self { span_: span_const_PreparseDataBuilder_ptr::new_59ff(data, length) }
    }
}

impl Vector_const_Statement_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut Statement, length: usize) -> Self {
        Self { span_: span_const_Statement_ptr::new_const_Statement_ptr_ptr(data, length) }
    }
}

impl Vector_VirtualMemory {
    #[inline]
    pub unsafe fn new(data: *mut VirtualMemory, length: usize) -> Self {
        Self { span_: span_VirtualMemory::new_VirtualMemory_ptr(data, length) }
    }
}

impl Vector_WasmInliningPosition {
    #[inline]
    pub unsafe fn new(data: *mut WasmInliningPosition, length: usize) -> Self {
        Self { span_: span_WasmInliningPosition::new_WasmInliningPosition_ptr(data, length) }
    }
}

impl Vector_LoopInfo {
    #[inline]
    pub unsafe fn new(data: *mut LoopInfo, length: usize) -> Self {
        Self { span_: span_LoopInfo::new_LoopInfo_ptr(data, length) }
    }
}

impl Vector_MapRef {
    #[inline]
    pub unsafe fn new(data: *mut MapRef, length: usize) -> Self {
        Self { span_: span_MapRef::new_MapRef_ptr(data, length) }
    }
}

impl Vector_Node_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut Node, length: usize) -> Self {
        Self { span_: span_Node_ptr::new_Node_ptr_ptr(data, length) }
    }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut ObjectData, length: usize) -> Self {
        Self { span_: span_ObjectData_ptr::new_ObjectData_ptr_ptr(data, length) }
    }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn new_UsePosition_ptr_ptr(data: *mut *mut UsePosition, length: usize) -> Self {
        Self { span_: span_UsePosition_ptr::new_UsePosition_ptr_ptr(data, length) }
    }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn new_Block_ptr_ptr(data: *mut *mut Block, length: usize) -> Self {
        Self { span_: span_Block_ptr::new_Block_ptr_ptr(data, length) }
    }
}

impl Vector_Block {
    #[inline]
    pub unsafe fn new(data: *mut Block, length: usize) -> Self {
        Self { span_: span_Block::new_Block_ptr(data, length) }
    }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn new_EffectHandler_ptr(data: *mut EffectHandler, length: usize) -> Self {
        Self { span_: span_EffectHandler::new_EffectHandler_ptr(data, length) }
    }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn new(data: *mut FrameStateData_Instr, length: usize) -> Self {
        Self { span_: span_Instr::new_Instr_ptr(data, length) }
    }
}

impl base_Vector_Entry_92af1 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        data: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
        length: usize,
    ) -> Self {
        Self { span_: __Cr_span_Entry_a674f::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_65b36 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        data: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
        length: usize,
    ) -> Self {
        Self { span_: __Cr_span_Entry_611b6::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_a1274 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        data: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
        length: usize,
    ) -> Self {
        Self { span_: __Cr_span_Entry_4d23f::new_Entry_ptr(data, length) }
    }
}

impl Vector_MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn new(data: *mut MaybeRegisterRepresentation, length: usize) -> Self {
        Self { span_: span_MaybeRegisterRepresentation::new_MaybeRegisterRepresentation_ptr(data, length) }
    }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ptr(data: *mut OpIndex, length: usize) -> Self {
        Self { span_: span_OpIndex::new_OpIndex_ptr(data, length) }
    }
}

impl Vector_RegisterRepresentation {
    #[inline]
    pub unsafe fn new(data: *mut RegisterRepresentation, length: usize) -> Self {
        Self { span_: span_RegisterRepresentation::new_RegisterRepresentation_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_7f1f9 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_bool_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_cbac6::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_39308 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_bool_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_2e24b::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_4080d {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_const_ValueNode_ptr_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_92a96::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_e525a {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_const_ValueNode_ptr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_e3dd7::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_77ca8 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_MapMaskAndOr_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_524cf::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_4ef60 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_MapMaskAndOr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_09cc1::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_004ae {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_bf4df::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_3fbed {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_25613::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_f0939 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_OpIndex_VariableData_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_8bfde::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_76ed7 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_OpIndex_VariableData_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_ed584::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_e5094 {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_65127::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_d45b5 {
    #[inline]
    pub unsafe fn new(data: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_30603::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_7e473 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_8e6a_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_4e3fc::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_d75dc {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_8e6a_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_a76ea::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_09994 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_Type_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_04333::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_cdd58 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_Type_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_81775::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_c2350 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueNode_ptr_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_d1b1c::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_ce224 {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueNode_ptr_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_4d395::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_bf215 {
    #[inline]
    pub unsafe fn new(data: *mut FieldValuesTable_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_06de9::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_169c0 {
    #[inline]
    pub unsafe fn new(data: *mut FieldValuesTable_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_5da88::new_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_1c4ff {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueType_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_a28c0::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Snapshot_8b07d {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_ValueType_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_Snapshot_2565c::new_Snapshot_ptr(data, length) }
    }
}

impl Vector_Case {
    #[inline]
    pub unsafe fn new(data: *mut SwitchOp_Case, length: usize) -> Self {
        Self { span_: span_Case::new_Case_ptr(data, length) }
    }
}

impl Vector_Type {
    #[inline]
    pub unsafe fn new(data: *mut Type, length: usize) -> Self { Self { span_: span_Type::new_Type_ptr(data, length) } }
}

impl Vector_V_BigInt {
    #[inline]
    pub unsafe fn new(data: *mut V_BigInt, length: usize) -> Self {
        Self { span_: span_V_BigInt::new_V_BigInt_ptr(data, length) }
    }
}

impl Vector_V_Boolean {
    #[inline]
    pub unsafe fn new(data: *mut V_Boolean, length: usize) -> Self {
        Self { span_: span_V_Boolean::new_V_Boolean_ptr(data, length) }
    }
}

impl Vector_V_HeapObject {
    #[inline]
    pub unsafe fn new(data: *mut V_HeapObject, length: usize) -> Self {
        Self { span_: span_V_HeapObject::new_V_HeapObject_ptr(data, length) }
    }
}

impl Vector_V_InternalizedString {
    #[inline]
    pub unsafe fn new(data: *mut V_InternalizedString, length: usize) -> Self {
        Self { span_: span_V_InternalizedString::new_V_InternalizedString_ptr(data, length) }
    }
}

impl Vector_V_Map {
    #[inline]
    pub unsafe fn new(data: *mut V_Map, length: usize) -> Self {
        Self { span_: span_V_Map::new_V_Map_ptr(data, length) }
    }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn new(data: *mut V_Object, length: usize) -> Self {
        Self { span_: span_V_Object::new_V_Object_ptr(data, length) }
    }
}

impl Vector_V_Smi {
    #[inline]
    pub unsafe fn new(data: *mut V_Smi, length: usize) -> Self {
        Self { span_: span_V_Smi::new_V_Smi_ptr(data, length) }
    }
}

impl Vector_V_String_ {
    #[inline]
    pub unsafe fn new(data: *mut V_String_, length: usize) -> Self {
        Self { span_: span_V_String_::new_V_String__ptr(data, length) }
    }
}

impl Vector_3e2f {
    #[inline]
    pub unsafe fn new(data: *mut V_4d42, length: usize) -> Self { Self { span_: span_b3a8::new_8b03(data, length) } }
}

impl Vector_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new(data: *mut V_Union_HeapNumber_Undefined, length: usize) -> Self {
        Self { span_: span_V_Union_HeapNumber_Undefined::new_V_Union_HeapNumber_Undefined_ptr(data, length) }
    }
}

impl Vector_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new(data: *mut V_Union_Smi_HeapNumber_Undefined, length: usize) -> Self {
        Self { span_: span_V_Union_Smi_HeapNumber_Undefined::new_3de8(data, length) }
    }
}

impl Vector_V_Number {
    #[inline]
    pub unsafe fn new(data: *mut V_Number, length: usize) -> Self {
        Self { span_: span_V_Number::new_V_Number_ptr(data, length) }
    }
}

impl Vector_V_WasmFuncRef {
    #[inline]
    pub unsafe fn new(data: *mut V_WasmFuncRef, length: usize) -> Self {
        Self { span_: span_V_WasmFuncRef::new_V_WasmFuncRef_ptr(data, length) }
    }
}

impl Vector_V_Any {
    #[inline]
    pub unsafe fn new(data: *mut V_Any, length: usize) -> Self {
        Self { span_: span_V_Any::new_V_Any_ptr(data, length) }
    }
}

impl Vector_V_Float64 {
    #[inline]
    pub unsafe fn new(data: *mut V_Float64, length: usize) -> Self {
        Self { span_: span_V_Float64::new_V_Float64_ptr(data, length) }
    }
}

impl Vector_V_Word32 {
    #[inline]
    pub unsafe fn new(data: *mut V_Word32, length: usize) -> Self {
        Self { span_: span_V_Word32::new_V_Word32_ptr(data, length) }
    }
}

impl Vector_V_Word64 {
    #[inline]
    pub unsafe fn new(data: *mut V_Word64, length: usize) -> Self {
        Self { span_: span_V_Word64::new_V_Word64_ptr(data, length) }
    }
}

impl base_Vector_Entry_18560 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_ee82_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_6c445::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_99d9a {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_ed69_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_6e1ff::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_8c49e {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_d617_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_20f95::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_07d57 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_584f_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_99cde::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_7417c {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_490a_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_292b3::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_28f3a {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_60ea_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_8538d::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_ade58 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_22df_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_c304d::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_f64bf {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_5969_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_40701::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_b3aa8 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_d082_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_2690a::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_e8d22 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_6aca_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_3412b::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_7d762 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_dc90_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_d6a6e::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_ff835 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_6f0a_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_c25dd::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_db2a8 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_eec5_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_2bb64::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_ec614 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_8925_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_7ec11::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_d1a7b {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_5545_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_01e6b::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_44e44 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_5f26_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_36977::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_6a04b {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_0d5c_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_13f87::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_6d489 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_0cb1_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_c88a3::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_f4f25 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_40e2_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_ace6a::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Value_2efc9 {
    #[inline]
    pub unsafe fn new(data: *mut Value, length: usize) -> Self {
        Self { span_: __Cr_span_Value_3240a::new_Value_ptr(data, length) }
    }
}

impl Vector_ContextScopeInfo {
    #[inline]
    pub unsafe fn new(data: *mut ContextScopeInfo, length: usize) -> Self {
        Self { span_: span_ContextScopeInfo::new_ContextScopeInfo_ptr(data, length) }
    }
}

impl Vector_HAMT_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn new(data: *mut HAMT_ValueNode_ptr_Range, length: usize) -> Self {
        Self { span_: span_HAMT_ValueNode_ptr_Range::new_HAMT_ValueNode_ptr_Range_ptr(data, length) }
    }
}

impl Vector_BlockState {
    #[inline]
    pub unsafe fn new(data: *mut NodeRanges_BlockState, length: usize) -> Self {
        Self { span_: span_BlockState::new_BlockState_ptr(data, length) }
    }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_ValueNode_ptr_ptr(data: *mut *mut ValueNode, length: usize) -> Self {
        Self { span_: span_ValueNode_ptr::new_ValueNode_ptr_ptr(data, length) }
    }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_ValueNode_ptr_ptr(data: *const *mut ValueNode, length: usize) -> Self {
        Self { span_: span_const_ValueNode_ptr::new_const_ValueNode_ptr_ptr(data, length) }
    }
}

impl base_Vector_LastInputIndex_04601 {
    #[inline]
    pub unsafe fn new(data: *mut NfaInterpreter_u8_LastInputIndex, length: usize) -> Self {
        Self { span_: __Cr_span_LastInputIndex_c837c::new_LastInputIndex_ptr(data, length) }
    }
}

impl base_Vector_LastInputIndex_d4056 {
    #[inline]
    pub unsafe fn new(data: *mut NfaInterpreter_u16_LastInputIndex, length: usize) -> Self {
        Self { span_: __Cr_span_LastInputIndex_22c5e::new_LastInputIndex_ptr(data, length) }
    }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn new(data: *mut CharacterRange, length: usize) -> Self {
        Self { span_: span_CharacterRange::new_CharacterRange_ptr(data, length) }
    }
}

impl Vector_Instruction {
    #[inline]
    pub unsafe fn new(data: *mut Instruction, length: usize) -> Self {
        Self { span_: span_Instruction::new_Instruction_ptr(data, length) }
    }
}

impl Vector_Tree_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut Tree, length: usize) -> Self {
        Self { span_: span_Tree_ptr::new_Tree_ptr_ptr(data, length) }
    }
}

impl Vector_const_Tree_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut Tree, length: usize) -> Self {
        Self { span_: span_const_Tree_ptr::new_const_Tree_ptr_ptr(data, length) }
    }
}

impl Vector_TrappingInstructionData {
    #[inline]
    pub unsafe fn new(data: *mut TrappingInstructionData, length: usize) -> Self {
        Self { span_: span_TrappingInstructionData::new_TrappingInstructionData_ptr(data, length) }
    }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn new(data: *mut crate::src::wasm::turboshaft_graph_interface::Value, length: usize) -> Self {
        Self { span_: __Cr_span_Value_e75bb::new_Value_ptr(data, length) }
    }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn new_CatchCase_ptr(data: *mut CatchCase, length: usize) -> Self {
        Self { span_: __Cr_span_CatchCase_c9cf0::new_CatchCase_ptr(data, length) }
    }
}

impl base_Vector_Value_b8867 {
    #[inline]
    pub unsafe fn new(data: *mut ConstantExpressionInterface_Value, length: usize) -> Self {
        Self { span_: __Cr_span_Value_a8f94::new_Value_ptr(data, length) }
    }
}

impl Vector_HandlerCase {
    #[inline]
    pub unsafe fn new(data: *mut HandlerCase, length: usize) -> Self {
        Self { span_: span_HandlerCase::new_HandlerCase_ptr(data, length) }
    }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new_InliningTree_ptr_ptr(data: *mut *mut InliningTree, length: usize) -> Self {
        Self { span_: span_InliningTree_ptr::new_InliningTree_ptr_ptr(data, length) }
    }
}

impl Vector_LiftoffVarState {
    #[inline]
    pub unsafe fn new(data: *mut LiftoffVarState, length: usize) -> Self {
        Self { span_: span_LiftoffVarState::new_LiftoffVarState_ptr(data, length) }
    }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn new(data: *mut TypeCanonicalizer_CanonicalType, length: usize) -> Self {
        Self { span_: span_CanonicalType::new_CanonicalType_ptr(data, length) }
    }
}

impl Vector_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn new(data: *mut UnpublishedWasmCode, length: usize) -> Self {
        Self { span_: span_UnpublishedWasmCode::new_UnpublishedWasmCode_ptr(data, length) }
    }
}

impl Vector_ValueBase_FullValidationTag {
    #[inline]
    pub unsafe fn new(data: *mut ValueBase_FullValidationTag, length: usize) -> Self {
        Self { span_: span_ValueBase_FullValidationTag::new_ValueBase_FullValidationTag_ptr(data, length) }
    }
}

impl Vector_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn new(data: *mut ValueBase_NoValidationTag, length: usize) -> Self {
        Self { span_: span_ValueBase_NoValidationTag::new_ValueBase_NoValidationTag_ptr(data, length) }
    }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn new_ValueType_ptr(data: *mut ValueType, length: usize) -> Self {
        Self { span_: span_ValueType::new_ValueType_ptr(data, length) }
    }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut WasmCode, length: usize) -> Self {
        Self { span_: span_WasmCode_ptr::new_WasmCode_ptr_ptr(data, length) }
    }
}

impl Vector_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn new(data: *const *mut WasmCode, length: usize) -> Self {
        Self { span_: span_const_WasmCode_ptr::new_const_WasmCode_ptr_ptr(data, length) }
    }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn new(data: *mut WasmCompilationResult, length: usize) -> Self {
        Self { span_: span_WasmCompilationResult::new_WasmCompilationResult_ptr(data, length) }
    }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn new_WasmCompilationUnit_ptr(data: *mut WasmCompilationUnit, length: usize) -> Self {
        Self { span_: span_WasmCompilationUnit::new_WasmCompilationUnit_ptr(data, length) }
    }
}

impl Vector_WasmDeoptEntry {
    #[inline]
    pub unsafe fn new(data: *mut WasmDeoptEntry, length: usize) -> Self {
        Self { span_: span_WasmDeoptEntry::new_WasmDeoptEntry_ptr(data, length) }
    }
}

impl Vector_WasmValue {
    #[inline]
    pub unsafe fn new(data: *mut WasmValue, length: usize) -> Self {
        Self { span_: span_WasmValue::new_WasmValue_ptr(data, length) }
    }
}

impl Vector_WellKnownImport {
    #[inline]
    pub unsafe fn new(data: *mut WellKnownImport, length: usize) -> Self {
        Self { span_: span_WellKnownImport::new_WellKnownImport_ptr(data, length) }
    }
}

impl base_Vector_CatchCase_6ada0 {
    #[inline]
    pub unsafe fn new(data: *mut BodyGen_CatchCase, length: usize) -> Self {
        Self { span_: __Cr_span_CatchCase_9162d::new_CatchCase_ptr(data, length) }
    }
}

impl Vector_const_member {
    #[inline]
    pub unsafe fn new(data: *const rt::MemberFn, length: usize) -> Self {
        Self { span_: span_const_member::new_const_member_ptr(data, length) }
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn new_i8_18446744073709551615(span: span_i8) -> Self { Self { span_: span } }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn new_const_i8_18446744073709551615(span: span_const_i8) -> Self { Self { span_: span } }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn new_const_u8_18446744073709551615(span: span_const_u8) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn new_u8_18446744073709551615(span: span_u8) -> Self {
        Self { span_: span_const_u8::new_u8_18446744073709551615(span) }
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn new_const_u16_18446744073709551615(span: span_const_u16) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn new_u16_18446744073709551615(span: span_u16) -> Self {
        Self { span_: span_const_u16::new_u16_18446744073709551615(span) }
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn new_const_OpIndex_e692(span: span_const_OpIndex) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn new_const_Snapshot_09cc(span: __Cr_span_const_Snapshot_6377f) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn new_const_Snapshot_d160(span: __Cr_span_const_Snapshot_e7664) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn new_const_Snapshot_42f9(span: __Cr_span_const_Snapshot_bdf5d) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn new_const_Snapshot_a4f7(span: __Cr_span_const_Snapshot_bb8c1) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn new_const_Snapshot_66ee(span: __Cr_span_const_Snapshot_f18bf) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn new_const_Snapshot_7ad8(span: __Cr_span_const_Snapshot_f416d) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn new_const_Snapshot_b2d2(span: __Cr_span_const_Snapshot_caab5) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn new_const_Snapshot_563f(span: __Cr_span_const_Snapshot_9bb75) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn new_const_Snapshot_66fa(span: __Cr_span_const_Snapshot_73a51) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn new_const_Snapshot_a4d4(span: __Cr_span_const_Snapshot_2ee18) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn new_const_Snapshot_034b(span: __Cr_span_const_Snapshot_a8ff6) -> Self { Self { span_: span } }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn new_const_ValueType_01fa(span: span_const_ValueType) -> Self { Self { span_: span } }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn new_u8_18446744073709551615(span: span_u8) -> Self { Self { span_: span } }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn new_u32_18446744073709551615(span: span_u32) -> Self { Self { span_: span } }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_18446744073709551615(span: span_OpIndex) -> Self { Self { span_: span } }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn new_Value_18446744073709551615(span: __Cr_span_Value_e75bb) -> Self { Self { span_: span } }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn new_CallSiteFeedback_4b19(span: span_CallSiteFeedback) -> Self { Self { span_: span } }
}

impl base_Vector_Value_4f451 {
    #[inline]
    pub unsafe fn new_Value_18446744073709551615(span: __Cr_span_Value_96650) -> Self { Self { span_: span } }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn new_ValueType_18446744073709551615(span: span_ValueType) -> Self { Self { span_: span } }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn new_917e(span: span_WasmCompilationResult) -> Self { Self { span_: span } }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn new_i8_100(arr: *mut array_i8_100) -> Self { Self { span_: span_i8::new_i8_100(arr) } }

    #[inline]
    pub unsafe fn new_i8_128(arr: *mut array_i8_128) -> Self { Self { span_: span_i8::new_i8_128(arr) } }
}

impl Vector_const_LifetimePosition {
    #[inline]
    pub unsafe fn new_LifetimePosition_32(arr: *mut array_LifetimePosition_32) -> Self {
        Self { span_: span_const_LifetimePosition::new_LifetimePosition_32(arr) }
    }
}

impl Vector_LifetimePosition {
    #[inline]
    pub unsafe fn new_LifetimePosition_32(arr: *mut array_LifetimePosition_32) -> Self {
        Self { span_: span_LifetimePosition::new_LifetimePosition_32(arr) }
    }
}

impl Vector_const_i8 {
    // Returns a vector using the same backing storage as this one,
    // spanning from and including 'from', to but not including 'to'.
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn SubVector(self, from: usize, to: usize) -> Self { self.subspan(from, to.wrapping_sub(from)) }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn OverwriteWith_const_OpIndex(this: *mut Self, other: Vector_const_OpIndex) {
        Copy__const_OpIndex_ptr_OpIndex_ptr(other.begin(), other.end(), (*this).begin());
    }
}

impl Vector_i8 {
    // Returns the length of the vector. Only use this if you really need an
    // integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl base_Vector_const_AstRawString_ptr_20537 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_Field {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_CharacterRange {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_Instruction {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_Statement_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_BigInt {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Boolean {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_HeapObject {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_InternalizedString {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Map {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Smi {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_String_ {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_3e2f {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Number {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_WasmFuncRef {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Float64 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Word32 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_V_Word64 {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_Tree_ptr {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_HandlerCase {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_i8 {
    // Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_f32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_usize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_AstRawString_ptr_20537 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_V_Any {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Field {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_CharacterRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Instruction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Local_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Flag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Statement_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmInliningPosition {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_92af1 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_65b36 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_a1274 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Case {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_BigInt {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Boolean {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_HeapObject {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_InternalizedString {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Smi {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_3e2f {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Number {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_WasmFuncRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Float64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Word32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_V_Word64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_18560 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_99d9a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_8c49e {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_07d57 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_7417c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_28f3a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_ade58 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_f64bf {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_b3aa8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_e8d22 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_7d762 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_ff835 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_db2a8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_ec614 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_d1a7b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_44e44 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_6a04b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_6d489 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_f4f25 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_BlockState {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_Instruction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_Tree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_TrappingInstructionData {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Value_b8867 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Value_4f451 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_HandlerCase {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmDeoptEntry {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WasmValue {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_WellKnownImport {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_CatchCase_6ada0 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_member {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_i8 {
    // Returns whether or not the vector is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_0add {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_DirectHandle_Map {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_Instr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_bool {
    // Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut bool { self.span_.op_index(index) }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut i8 { self.span_.op_index(index) }
}

impl Vector_const_bool {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const bool { self.span_.op_index(index) }
}

impl Vector_const_f64 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const f64 { self.span_.op_index(index) }
}

impl Vector_const_f32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const f32 { self.span_.op_index(index) }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const i32 { self.span_.op_index(index) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const u8 { self.span_.op_index(index) }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const u32 { self.span_.op_index(index) }
}

impl Vector_const_usize {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const usize { self.span_.op_index(index) }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const u16 { self.span_.op_index(index) }
}

impl Vector_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const DirectHandle_Object { self.span_.op_index(index) }
}

impl Vector_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const DirectHandle_String_ { self.span_.op_index(index) }
}

impl Vector_const_MachineType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const MachineType { self.span_.op_index(index) }
}

impl Vector_const_LifetimePosition {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const LifetimePosition { self.span_.op_index(index) }
}

impl Vector_const_Instr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const FrameStateData_Instr { self.span_.op_index(index) }
}

impl Vector_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const MapMaskAndOr { self.span_.op_index(index) }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const MaybeRegisterRepresentation { self.span_.op_index(index) }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const OpIndex { self.span_.op_index(index) }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const RegisterRepresentation { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_bool_Snapshot { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_MapMaskAndOr_Snapshot {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_8e6a_Snapshot { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_Type_Snapshot { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_ValueNode_ptr_Snapshot {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const FieldValuesTable_Snapshot { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_ValueType_Snapshot { self.span_.op_index(index) }
}

impl Vector_const_StoreObservability {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const StoreObservability { self.span_.op_index(index) }
}

impl Vector_const_Type {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const Type { self.span_.op_index(index) }
}

impl Vector_const_Field {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const Field { self.span_.op_index(index) }
}

impl Vector_const_Instruction {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const Instruction { self.span_.op_index(index) }
}

impl base_Vector_const_Value_fc72b {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const crate::src::wasm::turboshaft_graph_interface::Value {
        self.span_.op_index(index)
    }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const CanonicalValueType { self.span_.op_index(index) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const ValueType { self.span_.op_index(index) }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const WasmCodeRange { self.span_.op_index(index) }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const WellKnownImport { self.span_.op_index(index) }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut i32 { self.span_.op_index(index) }
}

impl Vector_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut pair_ValueNode_ptr_InputLocation { self.span_.op_index(index) }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut u8 { self.span_.op_index(index) }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut u32 { self.span_.op_index(index) }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut usize { self.span_.op_index(index) }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut u16 { self.span_.op_index(index) }
}

impl Vector_f5a2 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
        self.span_.op_index(index)
    }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut Vector_InliningTree_ptr { self.span_.op_index(index) }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut DirectHandle_Map { self.span_.op_index(index) }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut DirectHandle_Object { self.span_.op_index(index) }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const *mut Expression { self.span_.op_index(index) }
}

impl Vector_Flag {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut Flag { self.span_.op_index(index) }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut Label { self.span_.op_index(index) }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut MachineType { self.span_.op_index(index) }
}

impl Vector_WasmInliningPosition {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut WasmInliningPosition { self.span_.op_index(index) }
}

impl Vector_LifetimePosition {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut LifetimePosition { self.span_.op_index(index) }
}

impl Vector_Node_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut Node { self.span_.op_index(index) }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut ObjectData { self.span_.op_index(index) }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut Block { self.span_.op_index(index) }
}

impl Vector_Block {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut Block { self.span_.op_index(index) }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut EffectHandler { self.span_.op_index(index) }
}

impl base_Vector_Entry_92af1 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
        self.span_.op_index(index)
    }
}

impl base_Vector_Entry_65b36 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
        self.span_.op_index(index)
    }
}

impl base_Vector_Entry_a1274 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
        self.span_.op_index(index)
    }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut OpIndex { self.span_.op_index(index) }
}

impl Vector_RegisterRepresentation {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut RegisterRepresentation { self.span_.op_index(index) }
}

impl Vector_Case {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut SwitchOp_Case { self.span_.op_index(index) }
}

impl Vector_Type {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut Type { self.span_.op_index(index) }
}

impl base_Vector_Entry_18560 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_ee82_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_99d9a {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_ed69_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_8c49e {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_d617_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_07d57 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_584f_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_7417c {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_490a_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_28f3a {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_60ea_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_ade58 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_22df_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_f64bf {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_5969_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_b3aa8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_d082_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_e8d22 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_6aca_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_7d762 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_dc90_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_ff835 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_6f0a_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_db2a8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_eec5_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_ec614 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_8925_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_d1a7b {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_5545_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_44e44 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_5f26_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_6a04b {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_0d5c_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_6d489 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_0cb1_Entry { self.span_.op_index(index) }
}

impl base_Vector_Entry_f4f25 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_40e2_Entry { self.span_.op_index(index) }
}

impl Vector_ContextScopeInfo {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ContextScopeInfo { self.span_.op_index(index) }
}

impl Vector_HAMT_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut HAMT_ValueNode_ptr_Range { self.span_.op_index(index) }
}

impl Vector_BlockState {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut NodeRanges_BlockState { self.span_.op_index(index) }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut ValueNode { self.span_.op_index(index) }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const *mut ValueNode { self.span_.op_index(index) }
}

impl base_Vector_LastInputIndex_04601 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut NfaInterpreter_u8_LastInputIndex { self.span_.op_index(index) }
}

impl base_Vector_LastInputIndex_d4056 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut NfaInterpreter_u16_LastInputIndex { self.span_.op_index(index) }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
        self.span_.op_index(index)
    }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut CallSiteFeedback { self.span_.op_index(index) }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut CatchCase { self.span_.op_index(index) }
}

impl Vector_HandlerCase {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut HandlerCase { self.span_.op_index(index) }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut InliningTree { self.span_.op_index(index) }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut TypeCanonicalizer_CanonicalType { self.span_.op_index(index) }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueType { self.span_.op_index(index) }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut WasmCode { self.span_.op_index(index) }
}

impl Vector_WasmValue {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut WasmValue { self.span_.op_index(index) }
}

impl Vector_WellKnownImport {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut WellKnownImport { self.span_.op_index(index) }
}

impl base_Vector_CatchCase_6ada0 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut BodyGen_CatchCase { self.span_.op_index(index) }
}

impl Vector_const_member {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const rt::MemberFn { self.span_.op_index(index) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const u8 { self.op_index(index) }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const u16 { self.op_index(index) }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const RegisterRepresentation { self.op_index(index) }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const usize { self.op_index(index) }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const *mut Expression { self.op_index(index) }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const *mut ObjectData { self.op_index(index) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn front(self) -> *const u8 { self.span_.front() }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn front(self) -> *const UseInterval { self.span_.front() }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn front(self) -> *const OpIndex { self.span_.front() }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_bool_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn front(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 { self.span_.front() }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn front(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 { self.span_.front() }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_8e6a_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_Type_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn front(self) -> *const FieldValuesTable_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_ValueType_Snapshot { self.span_.front() }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn front(self) -> *mut *mut UsePosition { self.span_.front() }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn front(self) -> *mut *mut ValueNode { self.span_.front() }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn back(self) -> *const UseInterval { self.span_.back() }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn back(self) -> *const ValueType { self.span_.back() }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn back(self) -> *mut EffectHandler { self.span_.back() }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn back(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value { self.span_.back() }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn back(self) -> *mut CatchCase { self.span_.back() }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn back(self) -> *mut ValueType { self.span_.back() }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_i8_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_i8_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_u8_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_u16_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_OpIndex_e692(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_09cc(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_d160(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_42f9(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_a4f7(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_66ee(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_7ad8(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_b2d2(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_563f(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_66fa(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_a4d4(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_034b(self.span_.subspan(offset, count))
    }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_ValueType_01fa(self.span_.subspan(offset, count))
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_u8_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_OpIndex_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_Value_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_ValueType_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_917e(self.span_.subspan(offset, count))
    }
}

impl Vector_i8 {
    // Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> *mut i8 { self.span_.data() }
}

impl Vector_const_bool {
    #[inline]
    pub unsafe fn begin(self) -> *const bool { self.span_.data() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn begin(self) -> *const i8 { self.span_.data() }
}

impl Vector_const_f64 {
    #[inline]
    pub unsafe fn begin(self) -> *const f64 { self.span_.data() }
}

impl Vector_const_f32 {
    #[inline]
    pub unsafe fn begin(self) -> *const f32 { self.span_.data() }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const i32 { self.span_.data() }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const u8 { self.span_.data() }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn begin(self) -> *const u32 { self.span_.data() }
}

impl Vector_const_usize {
    #[inline]
    pub unsafe fn begin(self) -> *const usize { self.span_.data() }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *const u16 { self.span_.data() }
}

impl Vector_const_UseCounterFeature {
    #[inline]
    pub unsafe fn begin(self) -> *const Isolate_UseCounterFeature { self.span_.data() }
}

impl base_Vector_const_AstRawString_ptr_20537 {
    #[inline]
    pub unsafe fn begin(self) -> *const *const AstRawString { self.span_.data() }
}

impl Vector_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_AccessorInfo { self.span_.data() }
}

impl Vector_4064 {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_ExposedTrustedObject { self.span_.data() }
}

impl Vector_91c8 {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_FunctionTemplateInfo { self.span_.data() }
}

impl Vector_3445 {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_InterceptorInfo { self.span_.data() }
}

impl Vector_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_Script { self.span_.data() }
}

impl Vector_const_Handle_Map {
    #[inline]
    pub unsafe fn begin(self) -> *const Handle_Map { self.span_.data() }
}

impl Vector_const_LoopInfo {
    #[inline]
    pub unsafe fn begin(self) -> *const LoopInfo { self.span_.data() }
}

impl Vector_const_MapRef {
    #[inline]
    pub unsafe fn begin(self) -> *const MapRef { self.span_.data() }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn begin(self) -> *const UseInterval { self.span_.data() }
}

impl Vector_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn begin(self) -> *const MapMaskAndOr { self.span_.data() }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn begin(self) -> *const MaybeRegisterRepresentation { self.span_.data() }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn begin(self) -> *const OpIndex { self.span_.data() }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn begin(self) -> *const RegisterRepresentation { self.span_.data() }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_bool_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn begin(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 { self.span_.data() }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn begin(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 { self.span_.data() }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_8e6a_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_Type_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn begin(self) -> *const FieldValuesTable_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_ValueType_Snapshot { self.span_.data() }
}

impl Vector_const_StoreObservability {
    #[inline]
    pub unsafe fn begin(self) -> *const StoreObservability { self.span_.data() }
}

impl Vector_const_CharacterRange {
    #[inline]
    pub unsafe fn begin(self) -> *const CharacterRange { self.span_.data() }
}

impl Vector_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn begin(self) -> *const TrappingInstructionData { self.span_.data() }
}

impl base_Vector_const_Value_fc72b {
    #[inline]
    pub unsafe fn begin(self) -> *const crate::src::wasm::turboshaft_graph_interface::Value { self.span_.data() }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn begin(self) -> *const CanonicalValueType { self.span_.data() }
}

impl Vector_const_ParallelRegisterMoveTuple {
    #[inline]
    pub unsafe fn begin(self) -> *const LiftoffAssembler_ParallelRegisterMoveTuple { self.span_.data() }
}

impl Vector_const_LiftoffVarState {
    #[inline]
    pub unsafe fn begin(self) -> *const LiftoffVarState { self.span_.data() }
}

impl Vector_const_CanonicalType {
    #[inline]
    pub unsafe fn begin(self) -> *const TypeCanonicalizer_CanonicalType { self.span_.data() }
}

impl Vector_const_ValueKind {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueKind { self.span_.data() }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueType { self.span_.data() }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn begin(self) -> *const WasmCodeRange { self.span_.data() }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn begin(self) -> *const WellKnownImport { self.span_.data() }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *mut i32 { self.span_.data() }
}

impl Vector_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn begin(self) -> *mut pair_ValueNode_ptr_InputLocation { self.span_.data() }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *mut u8 { self.span_.data() }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn begin(self) -> *mut u32 { self.span_.data() }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn begin(self) -> *mut usize { self.span_.data() }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *mut u16 { self.span_.data() }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut Vector_InliningTree_ptr { self.span_.data() }
}

impl Vector_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn begin(self) -> *mut DirectHandle_InternalizedString { self.span_.data() }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn begin(self) -> *mut DirectHandle_Map { self.span_.data() }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn begin(self) -> *mut DirectHandle_Object { self.span_.data() }
}

impl Vector_const_Expression_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Expression { self.span_.data() }
}

impl Vector_Flag {
    #[inline]
    pub unsafe fn begin(self) -> *mut Flag { self.span_.data() }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut Label { self.span_.data() }
}

impl Vector_const_Label_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Label { self.span_.data() }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn begin(self) -> *mut MachineType { self.span_.data() }
}

impl Vector_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut ObjectLiteralProperty { self.span_.data() }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut PreparseDataBuilder { self.span_.data() }
}

impl Vector_const_Statement_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Statement { self.span_.data() }
}

impl Vector_VirtualMemory {
    #[inline]
    pub unsafe fn begin(self) -> *mut VirtualMemory { self.span_.data() }
}

impl Vector_WasmInliningPosition {
    #[inline]
    pub unsafe fn begin(self) -> *mut WasmInliningPosition { self.span_.data() }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut ObjectData { self.span_.data() }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut UsePosition { self.span_.data() }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut Block { self.span_.data() }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn begin(self) -> *mut EffectHandler { self.span_.data() }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn begin(self) -> *mut FrameStateData_Instr { self.span_.data() }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn begin(self) -> *mut OpIndex { self.span_.data() }
}

impl base_Vector_LogEntry_7f1f9 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_bool_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_4080d {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_77ca8 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_MapMaskAndOr_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_004ae {
    #[inline]
    pub unsafe fn begin(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 { self.span_.data() }
}

impl base_Vector_LogEntry_f0939 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_e5094 {
    #[inline]
    pub unsafe fn begin(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c { self.span_.data() }
}

impl base_Vector_LogEntry_7e473 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_8e6a_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_09994 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_Type_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_c2350 {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_ValueNode_ptr_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_bf215 {
    #[inline]
    pub unsafe fn begin(self) -> *mut FieldValuesTable_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_1c4ff {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_ValueType_LogEntry { self.span_.data() }
}

impl Vector_Case {
    #[inline]
    pub unsafe fn begin(self) -> *mut SwitchOp_Case { self.span_.data() }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn begin(self) -> *mut V_Object { self.span_.data() }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut ValueNode { self.span_.data() }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut ValueNode { self.span_.data() }
}

impl base_Vector_LastInputIndex_04601 {
    #[inline]
    pub unsafe fn begin(self) -> *mut NfaInterpreter_u8_LastInputIndex { self.span_.data() }
}

impl base_Vector_LastInputIndex_d4056 {
    #[inline]
    pub unsafe fn begin(self) -> *mut NfaInterpreter_u16_LastInputIndex { self.span_.data() }
}

impl Vector_Instruction {
    #[inline]
    pub unsafe fn begin(self) -> *mut Instruction { self.span_.data() }
}

impl Vector_const_Tree_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Tree { self.span_.data() }
}

impl Vector_TrappingInstructionData {
    #[inline]
    pub unsafe fn begin(self) -> *mut TrappingInstructionData { self.span_.data() }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn begin(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value { self.span_.data() }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn begin(self) -> *mut CallSiteFeedback { self.span_.data() }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn begin(self) -> *mut CatchCase { self.span_.data() }
}

impl base_Vector_Value_4f451 {
    #[inline]
    pub unsafe fn begin(self) -> *mut DebugSideTable_Entry_Value { self.span_.data() }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut InliningTree { self.span_.data() }
}

impl Vector_LiftoffVarState {
    #[inline]
    pub unsafe fn begin(self) -> *mut LiftoffVarState { self.span_.data() }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn begin(self) -> *mut TypeCanonicalizer_CanonicalType { self.span_.data() }
}

impl Vector_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn begin(self) -> *mut UnpublishedWasmCode { self.span_.data() }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn begin(self) -> *mut ValueType { self.span_.data() }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut WasmCode { self.span_.data() }
}

impl Vector_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut WasmCode { self.span_.data() }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn begin(self) -> *mut WasmCompilationResult { self.span_.data() }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn begin(self) -> *mut WasmCompilationUnit { self.span_.data() }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn cbegin(self) -> *const *mut UsePosition { self.span_.data() }
}

impl Vector_i8 {
    // For consistency with other containers, do also provide a {data} accessor.
    #[inline]
    pub unsafe fn data(self) -> *mut i8 { self.span_.data() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn data(self) -> *const i8 { self.span_.data() }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn data(self) -> *const i32 { self.span_.data() }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { self.span_.data() }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn data(self) -> *const u16 { self.span_.data() }
}

impl Vector_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_Object { self.span_.data() }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn data(self) -> *const MaybeRegisterRepresentation { self.span_.data() }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn data(self) -> *const OpIndex { self.span_.data() }
}

impl Vector_const_V_Any {
    #[inline]
    pub unsafe fn data(self) -> *const V_Any { self.span_.data() }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn data(self) -> *const WasmCodeRange { self.span_.data() }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn data(self) -> *const WellKnownImport { self.span_.data() }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.span_.data() }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn data(self) -> *mut u32 { self.span_.data() }
}

impl Vector_Local_Value {
    #[inline]
    pub unsafe fn data(self) -> *mut Local_Value { self.span_.data() }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn data(self) -> *mut DirectHandle_Map { self.span_.data() }
}

impl Vector_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut PreparseDataBuilder { self.span_.data() }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut Block { self.span_.data() }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn data(self) -> *mut OpIndex { self.span_.data() }
}

impl Vector_V_BigInt {
    #[inline]
    pub unsafe fn data(self) -> *mut V_BigInt { self.span_.data() }
}

impl Vector_V_Boolean {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Boolean { self.span_.data() }
}

impl Vector_V_HeapObject {
    #[inline]
    pub unsafe fn data(self) -> *mut V_HeapObject { self.span_.data() }
}

impl Vector_V_InternalizedString {
    #[inline]
    pub unsafe fn data(self) -> *mut V_InternalizedString { self.span_.data() }
}

impl Vector_V_Map {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Map { self.span_.data() }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Object { self.span_.data() }
}

impl Vector_V_Smi {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Smi { self.span_.data() }
}

impl Vector_V_String_ {
    #[inline]
    pub unsafe fn data(self) -> *mut V_String_ { self.span_.data() }
}

impl Vector_3e2f {
    #[inline]
    pub unsafe fn data(self) -> *mut V_4d42 { self.span_.data() }
}

impl Vector_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Union_HeapNumber_Undefined { self.span_.data() }
}

impl Vector_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Union_Smi_HeapNumber_Undefined { self.span_.data() }
}

impl Vector_V_Number {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Number { self.span_.data() }
}

impl Vector_V_WasmFuncRef {
    #[inline]
    pub unsafe fn data(self) -> *mut V_WasmFuncRef { self.span_.data() }
}

impl Vector_V_Float64 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Float64 { self.span_.data() }
}

impl Vector_V_Word32 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Word32 { self.span_.data() }
}

impl Vector_V_Word64 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Word64 { self.span_.data() }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut ValueNode { self.span_.data() }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn data(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value { self.span_.data() }
}

impl base_Vector_Value_b8867 {
    #[inline]
    pub unsafe fn data(self) -> *mut ConstantExpressionInterface_Value { self.span_.data() }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn data(self) -> *mut ValueType { self.span_.data() }
}

impl Vector_WasmDeoptEntry {
    #[inline]
    pub unsafe fn data(self) -> *mut WasmDeoptEntry { self.span_.data() }
}

impl Vector_i8 {
    // Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> *mut i8 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_bool {
    #[inline]
    pub unsafe fn end(self) -> *const bool { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn end(self) -> *const i8 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_f64 {
    #[inline]
    pub unsafe fn end(self) -> *const f64 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_f32 {
    #[inline]
    pub unsafe fn end(self) -> *const f32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const i32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const u8 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn end(self) -> *const u32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_usize {
    #[inline]
    pub unsafe fn end(self) -> *const usize { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn end(self) -> *const u16 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_UseCounterFeature {
    #[inline]
    pub unsafe fn end(self) -> *const Isolate_UseCounterFeature { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn end(self) -> *const DirectHandle_AccessorInfo { self.span_.data().add(self.span_.size()) }
}

impl Vector_4064 {
    #[inline]
    pub unsafe fn end(self) -> *const DirectHandle_ExposedTrustedObject { self.span_.data().add(self.span_.size()) }
}

impl Vector_91c8 {
    #[inline]
    pub unsafe fn end(self) -> *const DirectHandle_FunctionTemplateInfo { self.span_.data().add(self.span_.size()) }
}

impl Vector_3445 {
    #[inline]
    pub unsafe fn end(self) -> *const DirectHandle_InterceptorInfo { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn end(self) -> *const DirectHandle_Script { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_Handle_Map {
    #[inline]
    pub unsafe fn end(self) -> *const Handle_Map { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_LoopInfo {
    #[inline]
    pub unsafe fn end(self) -> *const LoopInfo { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_MapRef {
    #[inline]
    pub unsafe fn end(self) -> *const MapRef { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_UseInterval {
    #[inline]
    pub unsafe fn end(self) -> *const UseInterval { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn end(self) -> *const MapMaskAndOr { self.span_.data().add(self.span_.size()) }
}

impl Vector_561c {
    #[inline]
    pub unsafe fn end(self) -> *const MaybeRegisterRepresentation { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn end(self) -> *const OpIndex { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn end(self) -> *const RegisterRepresentation { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_16db9 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_bool_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_08047 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_const_Snapshot_413f4 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_e95c6 {
    #[inline]
    pub unsafe fn end(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_const_Snapshot_d349a {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_const_Snapshot_c0b00 {
    #[inline]
    pub unsafe fn end(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_const_Snapshot_7996d {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_8e6a_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_dcefe {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_Type_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_f9634 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_df2df {
    #[inline]
    pub unsafe fn end(self) -> *const FieldValuesTable_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_215e4 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_ValueType_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_StoreObservability {
    #[inline]
    pub unsafe fn end(self) -> *const StoreObservability { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn end(self) -> *const TrappingInstructionData { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Value_fc72b {
    #[inline]
    pub unsafe fn end(self) -> *const crate::src::wasm::turboshaft_graph_interface::Value {
        self.span_.data().add(self.span_.size())
    }
}

impl Vector_const_CanonicalValueType {
    #[inline]
    pub unsafe fn end(self) -> *const CanonicalValueType { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_ParallelRegisterMoveTuple {
    #[inline]
    pub unsafe fn end(self) -> *const LiftoffAssembler_ParallelRegisterMoveTuple {
        self.span_.data().add(self.span_.size())
    }
}

impl Vector_const_LiftoffVarState {
    #[inline]
    pub unsafe fn end(self) -> *const LiftoffVarState { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_CanonicalType {
    #[inline]
    pub unsafe fn end(self) -> *const TypeCanonicalizer_CanonicalType { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_ValueKind {
    #[inline]
    pub unsafe fn end(self) -> *const ValueKind { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn end(self) -> *const ValueType { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_WasmCodeRange {
    #[inline]
    pub unsafe fn end(self) -> *const WasmCodeRange { self.span_.data().add(self.span_.size()) }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn end(self) -> *mut i32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn end(self) -> *mut pair_ValueNode_ptr_InputLocation { self.span_.data().add(self.span_.size()) }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn end(self) -> *mut u8 { self.span_.data().add(self.span_.size()) }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn end(self) -> *mut u32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn end(self) -> *mut usize { self.span_.data().add(self.span_.size()) }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn end(self) -> *mut u16 { self.span_.data().add(self.span_.size()) }
}

impl Vector_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut Vector_InliningTree_ptr { self.span_.data().add(self.span_.size()) }
}

impl Vector_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn end(self) -> *mut DirectHandle_InternalizedString { self.span_.data().add(self.span_.size()) }
}

impl Vector_DirectHandle_Map {
    #[inline]
    pub unsafe fn end(self) -> *mut DirectHandle_Map { self.span_.data().add(self.span_.size()) }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn end(self) -> *mut DirectHandle_Object { self.span_.data().add(self.span_.size()) }
}

impl Vector_Flag {
    #[inline]
    pub unsafe fn end(self) -> *mut Flag { self.span_.data().add(self.span_.size()) }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut Label { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_Label_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Label { self.span_.data().add(self.span_.size()) }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn end(self) -> *mut MachineType { self.span_.data().add(self.span_.size()) }
}

impl Vector_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut PreparseDataBuilder { self.span_.data().add(self.span_.size()) }
}

impl Vector_VirtualMemory {
    #[inline]
    pub unsafe fn end(self) -> *mut VirtualMemory { self.span_.data().add(self.span_.size()) }
}

impl Vector_WasmInliningPosition {
    #[inline]
    pub unsafe fn end(self) -> *mut WasmInliningPosition { self.span_.data().add(self.span_.size()) }
}

impl Vector_ObjectData_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut ObjectData { self.span_.data().add(self.span_.size()) }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut UsePosition { self.span_.data().add(self.span_.size()) }
}

impl Vector_Block_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut Block { self.span_.data().add(self.span_.size()) }
}

impl Vector_EffectHandler {
    #[inline]
    pub unsafe fn end(self) -> *mut EffectHandler { self.span_.data().add(self.span_.size()) }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn end(self) -> *mut FrameStateData_Instr { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_7f1f9 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_bool_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_4080d {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_LogEntry_77ca8 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_MapMaskAndOr_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_004ae {
    #[inline]
    pub unsafe fn end(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_LogEntry_f0939 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_LogEntry_e5094 {
    #[inline]
    pub unsafe fn end(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
        self.span_.data().add(self.span_.size())
    }
}

impl base_Vector_LogEntry_7e473 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_8e6a_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_09994 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_Type_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_c2350 {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_ValueNode_ptr_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_bf215 {
    #[inline]
    pub unsafe fn end(self) -> *mut FieldValuesTable_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_1c4ff {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_ValueType_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl Vector_Case {
    #[inline]
    pub unsafe fn end(self) -> *mut SwitchOp_Case { self.span_.data().add(self.span_.size()) }
}

impl Vector_V_Object {
    #[inline]
    pub unsafe fn end(self) -> *mut V_Object { self.span_.data().add(self.span_.size()) }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut ValueNode { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut ValueNode { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LastInputIndex_04601 {
    #[inline]
    pub unsafe fn end(self) -> *mut NfaInterpreter_u8_LastInputIndex { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LastInputIndex_d4056 {
    #[inline]
    pub unsafe fn end(self) -> *mut NfaInterpreter_u16_LastInputIndex { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_Value_747de {
    #[inline]
    pub unsafe fn end(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
        self.span_.data().add(self.span_.size())
    }
}

impl Vector_CallSiteFeedback {
    #[inline]
    pub unsafe fn end(self) -> *mut CallSiteFeedback { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_CatchCase_d7e83 {
    #[inline]
    pub unsafe fn end(self) -> *mut CatchCase { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_Value_4f451 {
    #[inline]
    pub unsafe fn end(self) -> *mut DebugSideTable_Entry_Value { self.span_.data().add(self.span_.size()) }
}

impl Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut InliningTree { self.span_.data().add(self.span_.size()) }
}

impl Vector_LiftoffVarState {
    #[inline]
    pub unsafe fn end(self) -> *mut LiftoffVarState { self.span_.data().add(self.span_.size()) }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn end(self) -> *mut TypeCanonicalizer_CanonicalType { self.span_.data().add(self.span_.size()) }
}

impl Vector_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn end(self) -> *mut UnpublishedWasmCode { self.span_.data().add(self.span_.size()) }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn end(self) -> *mut ValueType { self.span_.data().add(self.span_.size()) }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut WasmCode { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut WasmCode { self.span_.data().add(self.span_.size()) }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn end(self) -> *mut WasmCompilationResult { self.span_.data().add(self.span_.size()) }
}

impl Vector_WasmCompilationUnit {
    #[inline]
    pub unsafe fn end(self) -> *mut WasmCompilationUnit { self.span_.data().add(self.span_.size()) }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn cend(self) -> *const *mut UsePosition { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator_const_OpIndex_ptr {
        make_reverse_iterator_const_OpIndex_ptr(self.end())
    }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator_const_ValueType_ptr {
        make_reverse_iterator_const_ValueType_ptr(self.end())
    }
}

impl base_Vector_LogEntry_7f1f9 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_18db0(self.end())
    }
}

impl base_Vector_LogEntry_4080d {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_2befe(self.end())
    }
}

impl base_Vector_LogEntry_77ca8 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_64b4c(self.end())
    }
}

impl base_Vector_LogEntry_004ae {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_74ff3(self.end())
    }
}

impl base_Vector_LogEntry_f0939 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_5076d(self.end())
    }
}

impl base_Vector_LogEntry_e5094 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_8ab2c(self.end())
    }
}

impl base_Vector_LogEntry_7e473 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_562bf {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_35e61(self.end())
    }
}

impl base_Vector_LogEntry_09994 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_232b0(self.end())
    }
}

impl base_Vector_LogEntry_c2350 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_a8bd8(self.end())
    }
}

impl base_Vector_LogEntry_bf215 {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_67443(self.end())
    }
}

impl base_Vector_LogEntry_1c4ff {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_db257 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_1611c(self.end())
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator_const_OpIndex_ptr {
        make_reverse_iterator_const_OpIndex_ptr(self.begin())
    }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator_const_ValueType_ptr {
        make_reverse_iterator_const_ValueType_ptr(self.begin())
    }
}

impl base_Vector_LogEntry_7f1f9 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_18db0(self.begin())
    }
}

impl base_Vector_LogEntry_4080d {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_2befe(self.begin())
    }
}

impl base_Vector_LogEntry_77ca8 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_64b4c(self.begin())
    }
}

impl base_Vector_LogEntry_004ae {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_74ff3(self.begin())
    }
}

impl base_Vector_LogEntry_f0939 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_5076d(self.begin())
    }
}

impl base_Vector_LogEntry_e5094 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_8ab2c(self.begin())
    }
}

impl base_Vector_LogEntry_7e473 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_562bf {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_35e61(self.begin())
    }
}

impl base_Vector_LogEntry_09994 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_232b0(self.begin())
    }
}

impl base_Vector_LogEntry_c2350 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_a8bd8(self.begin())
    }
}

impl base_Vector_LogEntry_bf215 {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_67443(self.begin())
    }
}

impl base_Vector_LogEntry_1c4ff {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_db257 {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_1611c(self.begin())
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) { (*this).span_ = (*this).span_.first(length); }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) { (*this).span_ = (*this).span_.first(length); }
}

impl Vector_UsePosition_ptr {
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) { (*this).span_ = (*this).span_.first(length); }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_u32 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_MachineType {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_Instr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_WasmCompilationResult {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: usize) -> Self {
        (*this).span_ = (*this).span_.subspan(offset, dynamic_extent);
        *this
    }
}

impl Vector_bool {
    // Implicit conversion from Vector<T> to Vector<const U> if
    // - T* is convertible to const U*, and
    // - U and T have the same size.
    // Note that this conversion is only safe for `*const* U`; writes would
    // violate covariance.
    #[inline]
    pub unsafe fn to_Vector_const_bool_bool(self) -> Vector_const_bool {
        Vector_const_bool::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn to_Vector_const_i8_i8(self) -> Vector_const_i8 {
        Vector_const_i8::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_const_AstRawString_ptr_98f7f {
    #[inline]
    pub unsafe fn to_Vector_const_AstRawString_ptr_const_AstRawString_ptr(
        self,
    ) -> base_Vector_const_AstRawString_ptr_20537 {
        base_Vector_const_AstRawString_ptr_20537::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_const_V_Any {
    #[inline]
    pub unsafe fn to_Vector_const_OpIndex_OpIndex(self) -> Vector_const_OpIndex {
        Vector_const_OpIndex::new_OpIndex_ptr(self.span_.data() as *const OpIndex, self.span_.size())
    }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn to_Vector_const_i32_i32(self) -> Vector_const_i32 {
        Vector_const_i32::new_i32_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn to_Vector_const_u8_u8(self) -> Vector_const_u8 {
        Vector_const_u8::new_u8_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn to_Vector_const_u32_u32(self) -> Vector_const_u32 {
        Vector_const_u32::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_usize {
    #[inline]
    pub unsafe fn to_Vector_const_usize_usize(self) -> Vector_const_usize {
        Vector_const_usize::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn to_Vector_const_u16_u16(self) -> Vector_const_u16 {
        Vector_const_u16::new_u16_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_UseCounterFeature {
    #[inline]
    pub unsafe fn to_Vector_const_UseCounterFeature_UseCounterFeature(self) -> Vector_const_UseCounterFeature {
        Vector_const_UseCounterFeature::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_DirectHandle_Object {
    #[inline]
    pub unsafe fn to_Vector_const_DirectHandle_Object_DirectHandle_Object(self) -> Vector_const_DirectHandle_Object {
        Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_DirectHandle_String_ {
    #[inline]
    pub unsafe fn to_Vector_const_DirectHandle_String__DirectHandle_String_(self) -> Vector_const_DirectHandle_String_ {
        Vector_const_DirectHandle_String_::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Handle_Map {
    #[inline]
    pub unsafe fn to_Vector_const_Handle_Map_Handle_Map(self) -> Vector_const_Handle_Map {
        Vector_const_Handle_Map::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Label_ptr {
    #[inline]
    pub unsafe fn to_Vector_const_Label_ptr_Label_ptr(self) -> Vector_const_Label_ptr {
        Vector_const_Label_ptr::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn to_Vector_const_MachineType_MachineType(self) -> Vector_const_MachineType {
        Vector_const_MachineType::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_LoopInfo {
    #[inline]
    pub unsafe fn to_Vector_const_LoopInfo_LoopInfo(self) -> Vector_const_LoopInfo {
        Vector_const_LoopInfo::new_LoopInfo_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_MapRef {
    #[inline]
    pub unsafe fn to_Vector_const_MapRef_MapRef(self) -> Vector_const_MapRef {
        Vector_const_MapRef::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn to_Vector_const_Instr_Instr(self) -> Vector_const_Instr {
        Vector_const_Instr::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn to_Vector_561c_MaybeRegisterRepresentation(self) -> Vector_561c {
        Vector_561c::new_MaybeRegisterRepresentation_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_OpIndex {
    #[inline]
    pub unsafe fn to_Vector_const_OpIndex_OpIndex(self) -> Vector_const_OpIndex {
        Vector_const_OpIndex::new_OpIndex_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_RegisterRepresentation {
    #[inline]
    pub unsafe fn to_Vector_const_RegisterRepresentation_RegisterRepresentation(
        self,
    ) -> Vector_const_RegisterRepresentation {
        Vector_const_RegisterRepresentation::new_RegisterRepresentation_ptr(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_39308 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_16db9 {
        base_Vector_const_Snapshot_16db9::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_e525a {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_08047 {
        base_Vector_const_Snapshot_08047::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_4ef60 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_413f4 {
        base_Vector_const_Snapshot_413f4::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_3fbed {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_e95c6 {
        base_Vector_const_Snapshot_e95c6::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_76ed7 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_d349a {
        base_Vector_const_Snapshot_d349a::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_d45b5 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_c0b00 {
        base_Vector_const_Snapshot_c0b00::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_d75dc {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_7996d {
        base_Vector_const_Snapshot_7996d::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_cdd58 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_dcefe {
        base_Vector_const_Snapshot_dcefe::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_ce224 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_f9634 {
        base_Vector_const_Snapshot_f9634::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_169c0 {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_df2df {
        base_Vector_const_Snapshot_df2df::new(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_Snapshot_8b07d {
    #[inline]
    pub unsafe fn to_Vector_const_Snapshot_Snapshot(self) -> base_Vector_const_Snapshot_215e4 {
        base_Vector_const_Snapshot_215e4::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_V_Any {
    #[inline]
    pub unsafe fn to_Vector_const_V_Any_V_Any(self) -> Vector_const_V_Any {
        Vector_const_V_Any::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_ValueNode_ptr {
    #[inline]
    pub unsafe fn to_Vector_const_ValueNode_ptr_ValueNode_ptr(self) -> Vector_const_ValueNode_ptr {
        Vector_const_ValueNode_ptr::new_ValueNode_ptr_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn to_Vector_const_CharacterRange_CharacterRange(self) -> Vector_const_CharacterRange {
        Vector_const_CharacterRange::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Instruction {
    #[inline]
    pub unsafe fn to_Vector_const_Instruction_Instruction(self) -> Vector_const_Instruction {
        Vector_const_Instruction::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Tree_ptr {
    #[inline]
    pub unsafe fn to_Vector_const_Tree_ptr_Tree_ptr(self) -> Vector_const_Tree_ptr {
        Vector_const_Tree_ptr::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_CanonicalType {
    #[inline]
    pub unsafe fn to_Vector_const_CanonicalType_CanonicalType(self) -> Vector_const_CanonicalType {
        Vector_const_CanonicalType::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_ValueType {
    #[inline]
    pub unsafe fn to_Vector_const_ValueType_ValueType(self) -> Vector_const_ValueType {
        Vector_const_ValueType::new_ValueType_ptr(self.span_.data(), self.span_.size())
    }
}

impl Vector_WasmCode_ptr {
    #[inline]
    pub unsafe fn to_Vector_const_WasmCode_ptr_WasmCode_ptr(self) -> Vector_const_WasmCode_ptr {
        Vector_const_WasmCode_ptr::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_WellKnownImport {
    #[inline]
    pub unsafe fn to_Vector_const_WellKnownImport_WellKnownImport(self) -> Vector_const_WellKnownImport {
        Vector_const_WellKnownImport::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn cast_const_u8(input: Vector_const_u8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new(input.begin() as *const i8, input.size().wrapping_mul(size_of::<u8>()))
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn base_cast_const_i8_Vector_const_i8_189_3c959(input: Vector_const_i8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *const u8, input.size().wrapping_mul(size_of::<i8>()))
    }

    #[inline]
    pub unsafe fn cast_const_u8(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin(), input.size().wrapping_mul(size_of::<u8>()))
    }

    #[inline]
    pub unsafe fn cast_const_u16(input: Vector_const_u16) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *const u8, input.size().wrapping_mul(size_of::<u16>()))
    }

    #[inline]
    pub unsafe fn cast_const_TrappingInstructionData(input: Vector_const_TrappingInstructionData) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *const u8, input.size().wrapping_mul(size_of::<TrappingInstructionData>()))
    }

    #[inline]
    pub unsafe fn cast_const_WellKnownImport(input: Vector_const_WellKnownImport) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *const u8, input.size().wrapping_mul(size_of::<WellKnownImport>()))
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn cast_const_u8(input: Vector_const_u8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u16_ptr(input.begin() as *const u16, input.size().wrapping_mul(size_of::<u8>()) / size_of::<u16>())
    }

    #[inline]
    pub unsafe fn cast_const_u16(input: Self) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u16_ptr(input.begin(), input.size().wrapping_mul(size_of::<u16>()) / size_of::<u16>())
    }
}

impl Vector_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn cast_const_u8(input: Vector_const_u8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new(
            input.begin() as *const TrappingInstructionData,
            input.size().wrapping_mul(size_of::<u8>()) / size_of::<TrappingInstructionData>(),
        )
    }
}

impl Vector_const_WellKnownImport {
    #[inline]
    pub unsafe fn cast_const_u8(input: Vector_const_u8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new(input.begin() as *const WellKnownImport, input.size().wrapping_mul(size_of::<u8>()))
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn cast_TrappingInstructionData(input: Vector_TrappingInstructionData) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *mut u8, input.size().wrapping_mul(size_of::<TrappingInstructionData>()))
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_const_u8_ptr_const_u8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_const_OpIndex {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { equal_777b(self.begin(), self.end(), other.begin(), other.end()) }
}

impl Vector_const_ValueType {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { equal_b95a(self.begin(), self.end(), other.begin(), other.end()) }
}

impl Vector_u32 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_u32_ptr_u32_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_MachineType {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_MachineType_ptr_MachineType_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_Instr {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_Instr_ptr_Instr_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn op_eq_u8(self, other: Vector_const_u8) -> bool {
        equal_u8_ptr_const_u8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

// OneByteVector is never constexpr because the data pointer is
// {reinterpret_cast}ed.
#[inline]
pub unsafe fn OneByteVector_usize(data: *const i8, length: usize) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(data as *const u8, length)
}

#[inline]
pub unsafe fn OneByteVector(data: *const i8) -> Vector_const_u8 { OneByteVector_usize(data, rt::strlen(data)) }

pub unsafe fn StaticOneByteVector_10(array: *const [i8; 10]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 10 - 1)
}

pub unsafe fn StaticOneByteVector_11(array: *const [i8; 11]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 11 - 1)
}

pub unsafe fn StaticOneByteVector_12(array: *const [i8; 12]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 12 - 1)
}

pub unsafe fn StaticOneByteVector_13(array: *const [i8; 13]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 13 - 1)
}

pub unsafe fn StaticOneByteVector_14(array: *const [i8; 14]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 14 - 1)
}

pub unsafe fn StaticOneByteVector_16(array: *const [i8; 16]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 16 - 1)
}

pub unsafe fn StaticOneByteVector_17(array: *const [i8; 17]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 17 - 1)
}

pub unsafe fn StaticOneByteVector_18(array: *const [i8; 18]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 18 - 1)
}

pub unsafe fn StaticOneByteVector_19(array: *const [i8; 19]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 19 - 1)
}

pub unsafe fn StaticOneByteVector_1(array: *const [i8; 1]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 1 - 1)
}

pub unsafe fn StaticOneByteVector_20(array: *const [i8; 20]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 20 - 1)
}

pub unsafe fn StaticOneByteVector_21(array: *const [i8; 21]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 21 - 1)
}

pub unsafe fn StaticOneByteVector_22(array: *const [i8; 22]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 22 - 1)
}

pub unsafe fn StaticOneByteVector_23(array: *const [i8; 23]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 23 - 1)
}

pub unsafe fn StaticOneByteVector_24(array: *const [i8; 24]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 24 - 1)
}

pub unsafe fn StaticOneByteVector_25(array: *const [i8; 25]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 25 - 1)
}

pub unsafe fn StaticOneByteVector_26(array: *const [i8; 26]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 26 - 1)
}

pub unsafe fn StaticOneByteVector_27(array: *const [i8; 27]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 27 - 1)
}

pub unsafe fn StaticOneByteVector_29(array: *const [i8; 29]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 29 - 1)
}

pub unsafe fn StaticOneByteVector_2(array: *const [i8; 2]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 2 - 1)
}

pub unsafe fn StaticOneByteVector_33(array: *const [i8; 33]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 33 - 1)
}

pub unsafe fn StaticOneByteVector_34(array: *const [i8; 34]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 34 - 1)
}

pub unsafe fn StaticOneByteVector_36(array: *const [i8; 36]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 36 - 1)
}

pub unsafe fn StaticOneByteVector_37(array: *const [i8; 37]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 37 - 1)
}

pub unsafe fn StaticOneByteVector_38(array: *const [i8; 38]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 38 - 1)
}

pub unsafe fn StaticOneByteVector_40(array: *const [i8; 40]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 40 - 1)
}

pub unsafe fn StaticOneByteVector_41(array: *const [i8; 41]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 41 - 1)
}

pub unsafe fn StaticOneByteVector_42(array: *const [i8; 42]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 42 - 1)
}

pub unsafe fn StaticOneByteVector_43(array: *const [i8; 43]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 43 - 1)
}

pub unsafe fn StaticOneByteVector_44(array: *const [i8; 44]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 44 - 1)
}

pub unsafe fn StaticOneByteVector_45(array: *const [i8; 45]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 45 - 1)
}

pub unsafe fn StaticOneByteVector_46(array: *const [i8; 46]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 46 - 1)
}

pub unsafe fn StaticOneByteVector_49(array: *const [i8; 49]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 49 - 1)
}

pub unsafe fn StaticOneByteVector_4(array: *const [i8; 4]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 4 - 1)
}

pub unsafe fn StaticOneByteVector_50(array: *const [i8; 50]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 50 - 1)
}

pub unsafe fn StaticOneByteVector_55(array: *const [i8; 55]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 55 - 1)
}

pub unsafe fn StaticOneByteVector_57(array: *const [i8; 57]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 57 - 1)
}

pub unsafe fn StaticOneByteVector_5(array: *const [i8; 5]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 5 - 1)
}

pub unsafe fn StaticOneByteVector_61(array: *const [i8; 61]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 61 - 1)
}

pub unsafe fn StaticOneByteVector_6(array: *const [i8; 6]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 6 - 1)
}

pub unsafe fn StaticOneByteVector_7(array: *const [i8; 7]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 7 - 1)
}

pub unsafe fn StaticOneByteVector_8(array: *const [i8; 8]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 8 - 1)
}

pub unsafe fn StaticOneByteVector_9(array: *const [i8; 9]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 9 - 1)
}

// For string literals, ArrayVector("foo") returns a vector ['f', 'o', 'o', \0]
// with length 4 and null-termination.
#[inline]
pub unsafe fn ArrayVector_i8_100(arr: *mut [i8; 100]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 100) }

#[inline]
pub unsafe fn ArrayVector_i8_108(arr: *mut [i8; 108]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 108) }

#[inline]
pub unsafe fn ArrayVector_i8_11(arr: *mut [i8; 11]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 11) }

#[inline]
pub unsafe fn ArrayVector_i8_123(arr: *mut [i8; 123]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 123) }

#[inline]
pub unsafe fn ArrayVector_i8_128(arr: *mut [i8; 128]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 128) }

#[inline]
pub unsafe fn ArrayVector_i8_16(arr: *mut [i8; 16]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 16) }

#[inline]
pub unsafe fn ArrayVector_i8_2200(arr: *mut [i8; 2200]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 2200) }

#[inline]
pub unsafe fn ArrayVector_i8_32(arr: *mut [i8; 32]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 32) }

#[inline]
pub unsafe fn ArrayVector_i8_50(arr: *mut [i8; 50]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 50) }

#[inline]
pub unsafe fn ArrayVector_const_i32_1(arr: *const [i32; 1]) -> Vector_const_i32 {
    Vector_const_i32::new_i32_ptr(arr as *const i32, 1)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_256(arr: *const [u8; 256]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 256)
}

#[inline]
pub unsafe fn ArrayVector_const_u16_2(arr: *const [u16; 2]) -> Vector_const_u16 {
    Vector_const_u16::new_u16_ptr(arr as *const u16, 2)
}

#[inline]
pub unsafe fn ArrayVector_u8_5(arr: *mut [u8; 5]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 5) }

#[inline]
pub unsafe fn ArrayVector_u8_8(arr: *mut [u8; 8]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 8) }

#[inline]
pub unsafe fn ArrayVector_Flag_999(arr: *mut [Flag; 999]) -> Vector_Flag { Vector_Flag::new(arr as *mut Flag, 999) }

// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn VectorOf_bool_bool_ptr(start: *mut bool, size: usize) -> Vector_bool {
    Vector_bool::new_bool_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_i8(start: *mut i8, size: usize) -> Vector_i8 { Vector_i8::new_i8_ptr(start, size) }

#[inline]
pub unsafe fn VectorOf_const_bool(start: *const bool, size: usize) -> Vector_const_bool {
    Vector_const_bool::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_i8(start: *const i8, size: usize) -> Vector_const_i8 { Vector_const_i8::new(start, size) }

#[inline]
pub unsafe fn VectorOf_const_f64(start: *const f64, size: usize) -> Vector_const_f64 {
    Vector_const_f64::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_f32(start: *const f32, size: usize) -> Vector_const_f32 {
    Vector_const_f32::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_u8(start: *const u8, size: usize) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_u32(start: *const u32, size: usize) -> Vector_const_u32 {
    Vector_const_u32::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_usize(start: *const usize, size: usize) -> Vector_const_usize {
    Vector_const_usize::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_UseCounterFeature(
    start: *const Isolate_UseCounterFeature,
    size: usize,
) -> Vector_const_UseCounterFeature {
    Vector_const_UseCounterFeature::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_DirectHandle_Object(
    start: *const DirectHandle_Object,
    size: usize,
) -> Vector_const_DirectHandle_Object {
    Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_Handle_Map(start: *const Handle_Map, size: usize) -> Vector_const_Handle_Map {
    Vector_const_Handle_Map::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_MapRef(start: *const MapRef, size: usize) -> Vector_const_MapRef {
    Vector_const_MapRef::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_UseInterval(start: *const UseInterval, size: usize) -> Vector_const_UseInterval {
    Vector_const_UseInterval::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_MapMaskAndOr(start: *const MapMaskAndOr, size: usize) -> Vector_const_MapMaskAndOr {
    Vector_const_MapMaskAndOr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_486a(start: *const MaybeRegisterRepresentation, size: usize) -> Vector_561c {
    Vector_561c::new_MaybeRegisterRepresentation_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_OpIndex(start: *const OpIndex, size: usize) -> Vector_const_OpIndex {
    Vector_const_OpIndex::new_OpIndex_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_RegisterRepresentation(
    start: *const RegisterRepresentation,
    size: usize,
) -> Vector_const_RegisterRepresentation {
    Vector_const_RegisterRepresentation::new_RegisterRepresentation_ptr(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_40ce0(
    start: *const SnapshotTable_bool_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_16db9 {
    base_Vector_const_Snapshot_16db9::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_bd2ac(
    start: *const SnapshotTable_MapMaskAndOr_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_413f4 {
    base_Vector_const_Snapshot_413f4::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_831a4(
    start: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    size: usize,
) -> base_Vector_const_Snapshot_e95c6 {
    base_Vector_const_Snapshot_e95c6::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_5498b(
    start: *const SnapshotTable_OpIndex_VariableData_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_d349a {
    base_Vector_const_Snapshot_d349a::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_b4761(
    start: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
    size: usize,
) -> base_Vector_const_Snapshot_c0b00 {
    base_Vector_const_Snapshot_c0b00::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_74e45(
    start: *const SnapshotTable_8e6a_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_7996d {
    base_Vector_const_Snapshot_7996d::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_fec04(
    start: *const SnapshotTable_ValueNode_ptr_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_f9634 {
    base_Vector_const_Snapshot_f9634::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_73d09(
    start: *const FieldValuesTable_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_df2df {
    base_Vector_const_Snapshot_df2df::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_6f2af(
    start: *const SnapshotTable_ValueType_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_215e4 {
    base_Vector_const_Snapshot_215e4::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_StoreObservability(
    start: *const StoreObservability,
    size: usize,
) -> Vector_const_StoreObservability {
    Vector_const_StoreObservability::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_Type(start: *const Type, size: usize) -> Vector_const_Type {
    Vector_const_Type::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_V_Any(start: *const V_Any, size: usize) -> Vector_const_V_Any {
    Vector_const_V_Any::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Value_Value_ptr_usize_249_ca95a(
    start: *const Value,
    size: usize,
) -> base_Vector_const_Value_91c72 {
    base_Vector_const_Value_91c72::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_TrappingInstructionData(
    start: *const TrappingInstructionData,
    size: usize,
) -> Vector_const_TrappingInstructionData {
    Vector_const_TrappingInstructionData::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Value_Value_ptr_usize_249_49b3a(
    start: *const crate::src::wasm::turboshaft_graph_interface::Value,
    size: usize,
) -> base_Vector_const_Value_fc72b {
    base_Vector_const_Value_fc72b::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_LiftoffVarState(
    start: *const LiftoffVarState,
    size: usize,
) -> Vector_const_LiftoffVarState {
    Vector_const_LiftoffVarState::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_d28e(start: *const ValueBase_FullValidationTag, size: usize) -> Vector_013e {
    Vector_013e::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_ValueBase_NoValidationTag(
    start: *const ValueBase_NoValidationTag,
    size: usize,
) -> Vector_const_ValueBase_NoValidationTag {
    Vector_const_ValueBase_NoValidationTag::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_ValueType(start: *const ValueType, size: usize) -> Vector_const_ValueType {
    Vector_const_ValueType::new_ValueType_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_WasmCodeRange(start: *const WasmCodeRange, size: usize) -> Vector_const_WasmCodeRange {
    Vector_const_WasmCodeRange::new_WasmCodeRange_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_WellKnownImport(
    start: *const WellKnownImport,
    size: usize,
) -> Vector_const_WellKnownImport {
    Vector_const_WellKnownImport::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_i32(start: *mut i32, size: usize) -> Vector_i32 { Vector_i32::new_i32_ptr(start, size) }

#[inline]
pub unsafe fn VectorOf_u8(start: *mut u8, size: usize) -> Vector_u8 { Vector_u8::new_u8_ptr(start, size) }

#[inline]
pub unsafe fn VectorOf_u32_u32_ptr(start: *mut u32, size: usize) -> Vector_u32 { Vector_u32::new(start, size) }

#[inline]
pub unsafe fn VectorOf_usize_usize_ptr(start: *mut usize, size: usize) -> Vector_usize {
    Vector_usize::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_u16(start: *mut u16, size: usize) -> Vector_u16 { Vector_u16::new(start, size) }

#[inline]
pub unsafe fn VectorOf_UseCounterFeature_UseCounterFeature_ptr(
    start: *mut Isolate_UseCounterFeature,
    size: usize,
) -> Vector_UseCounterFeature {
    Vector_UseCounterFeature::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Local_Value(start: *mut Local_Value, size: usize) -> Vector_Local_Value {
    Vector_Local_Value::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_InternalizedString(
    start: *mut DirectHandle_InternalizedString,
    size: usize,
) -> Vector_DirectHandle_InternalizedString {
    Vector_DirectHandle_InternalizedString::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_Map(start: *mut DirectHandle_Map, size: usize) -> Vector_DirectHandle_Map {
    Vector_DirectHandle_Map::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
    start: *mut DirectHandle_Object,
    size: usize,
) -> Vector_DirectHandle_Object {
    Vector_DirectHandle_Object::new_DirectHandle_Object_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_String_(
    start: *mut DirectHandle_String_,
    size: usize,
) -> Vector_DirectHandle_String_ {
    Vector_DirectHandle_String_::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Handle_Map(start: *mut Handle_Map, size: usize) -> Vector_Handle_Map {
    Vector_Handle_Map::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Label_ptr(start: *mut *mut Label, size: usize) -> Vector_Label_ptr {
    Vector_Label_ptr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_MachineType(start: *mut MachineType, size: usize) -> Vector_MachineType {
    Vector_MachineType::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_VirtualMemory(start: *mut VirtualMemory, size: usize) -> Vector_VirtualMemory {
    Vector_VirtualMemory::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_WasmInliningPosition(
    start: *mut WasmInliningPosition,
    size: usize,
) -> Vector_WasmInliningPosition {
    Vector_WasmInliningPosition::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_LoopInfo(start: *mut LoopInfo, size: usize) -> Vector_LoopInfo {
    Vector_LoopInfo::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_MapRef_MapRef_ptr(start: *mut MapRef, size: usize) -> Vector_MapRef {
    Vector_MapRef::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Node_ptr(start: *mut *mut Node, size: usize) -> Vector_Node_ptr {
    Vector_Node_ptr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_UsePosition_ptr(start: *mut *mut UsePosition, size: usize) -> Vector_UsePosition_ptr {
    Vector_UsePosition_ptr::new_UsePosition_ptr_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_Instr(start: *mut FrameStateData_Instr, size: usize) -> Vector_Instr {
    Vector_Instr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_MaybeRegisterRepresentation(
    start: *mut MaybeRegisterRepresentation,
    size: usize,
) -> Vector_MaybeRegisterRepresentation {
    Vector_MaybeRegisterRepresentation::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_OpIndex_OpIndex_ptr(start: *mut OpIndex, size: usize) -> Vector_OpIndex {
    Vector_OpIndex::new_OpIndex_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_RegisterRepresentation(
    start: *mut RegisterRepresentation,
    size: usize,
) -> Vector_RegisterRepresentation {
    Vector_RegisterRepresentation::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_399a2(
    start: *mut SnapshotTable_bool_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_7f1f9 {
    base_Vector_LogEntry_7f1f9::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_4c30c(
    start: *mut SnapshotTable_bool_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_39308 {
    base_Vector_Snapshot_39308::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_241d4(
    start: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_4080d {
    base_Vector_LogEntry_4080d::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_d1316(
    start: *mut SnapshotTable_const_ValueNode_ptr_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_e525a {
    base_Vector_Snapshot_e525a::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_ea7ec(
    start: *mut SnapshotTable_MapMaskAndOr_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_77ca8 {
    base_Vector_LogEntry_77ca8::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_162f3(
    start: *mut SnapshotTable_MapMaskAndOr_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_4ef60 {
    base_Vector_Snapshot_4ef60::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_1bdab(
    start: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
    size: usize,
) -> base_Vector_LogEntry_004ae {
    base_Vector_LogEntry_004ae::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5a47a(
    start: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    size: usize,
) -> base_Vector_Snapshot_3fbed {
    base_Vector_Snapshot_3fbed::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7f0b8(
    start: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_f0939 {
    base_Vector_LogEntry_f0939::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_2bf4b(
    start: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_76ed7 {
    base_Vector_Snapshot_76ed7::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_54852(
    start: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
    size: usize,
) -> base_Vector_LogEntry_e5094 {
    base_Vector_LogEntry_e5094::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5f2f0(
    start: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
    size: usize,
) -> base_Vector_Snapshot_d45b5 {
    base_Vector_Snapshot_d45b5::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_d636e(
    start: *mut SnapshotTable_8e6a_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_7e473 {
    base_Vector_LogEntry_7e473::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_6924f(
    start: *mut SnapshotTable_8e6a_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_d75dc {
    base_Vector_Snapshot_d75dc::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_55405(
    start: *mut SnapshotTable_Type_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_09994 {
    base_Vector_LogEntry_09994::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5b733(
    start: *mut SnapshotTable_Type_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_cdd58 {
    base_Vector_Snapshot_cdd58::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f97dc(
    start: *mut SnapshotTable_ValueNode_ptr_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_c2350 {
    base_Vector_LogEntry_c2350::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_029f9(
    start: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_ce224 {
    base_Vector_Snapshot_ce224::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_7e810(
    start: *mut FieldValuesTable_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_bf215 {
    base_Vector_LogEntry_bf215::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5c4fd(
    start: *mut FieldValuesTable_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_169c0 {
    base_Vector_Snapshot_169c0::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_f4797(
    start: *mut SnapshotTable_ValueType_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_1c4ff {
    base_Vector_LogEntry_1c4ff::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_Snapshot_ptr_usize_249_06376(
    start: *mut SnapshotTable_ValueType_Snapshot,
    size: usize,
) -> base_Vector_Snapshot_8b07d {
    base_Vector_Snapshot_8b07d::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Case(start: *mut SwitchOp_Case, size: usize) -> Vector_Case { Vector_Case::new(start, size) }

#[inline]
pub unsafe fn VectorOf_Type(start: *mut Type, size: usize) -> Vector_Type { Vector_Type::new(start, size) }

#[inline]
pub unsafe fn VectorOf_V_BigInt(start: *mut V_BigInt, size: usize) -> Vector_V_BigInt {
    Vector_V_BigInt::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Boolean(start: *mut V_Boolean, size: usize) -> Vector_V_Boolean {
    Vector_V_Boolean::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_HeapObject(start: *mut V_HeapObject, size: usize) -> Vector_V_HeapObject {
    Vector_V_HeapObject::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_InternalizedString(
    start: *mut V_InternalizedString,
    size: usize,
) -> Vector_V_InternalizedString {
    Vector_V_InternalizedString::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Map(start: *mut V_Map, size: usize) -> Vector_V_Map { Vector_V_Map::new(start, size) }

#[inline]
pub unsafe fn VectorOf_V_Object(start: *mut V_Object, size: usize) -> Vector_V_Object {
    Vector_V_Object::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Smi(start: *mut V_Smi, size: usize) -> Vector_V_Smi { Vector_V_Smi::new(start, size) }

#[inline]
pub unsafe fn VectorOf_V_String_(start: *mut V_String_, size: usize) -> Vector_V_String_ {
    Vector_V_String_::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_b96c(start: *mut V_4d42, size: usize) -> Vector_3e2f { Vector_3e2f::new(start, size) }

#[inline]
pub unsafe fn VectorOf_V_Union_HeapNumber_Undefined(
    start: *mut V_Union_HeapNumber_Undefined,
    size: usize,
) -> Vector_V_Union_HeapNumber_Undefined {
    Vector_V_Union_HeapNumber_Undefined::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Union_Smi_HeapNumber_Undefined(
    start: *mut V_Union_Smi_HeapNumber_Undefined,
    size: usize,
) -> Vector_V_Union_Smi_HeapNumber_Undefined {
    Vector_V_Union_Smi_HeapNumber_Undefined::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Number(start: *mut V_Number, size: usize) -> Vector_V_Number {
    Vector_V_Number::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_WasmFuncRef(start: *mut V_WasmFuncRef, size: usize) -> Vector_V_WasmFuncRef {
    Vector_V_WasmFuncRef::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Any_V_Any_ptr(start: *mut V_Any, size: usize) -> Vector_V_Any {
    Vector_V_Any::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Float64(start: *mut V_Float64, size: usize) -> Vector_V_Float64 {
    Vector_V_Float64::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Word32(start: *mut V_Word32, size: usize) -> Vector_V_Word32 {
    Vector_V_Word32::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_V_Word64(start: *mut V_Word64, size: usize) -> Vector_V_Word64 {
    Vector_V_Word64::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Value_Value_ptr_usize_249_ac5cd(start: *mut Value, size: usize) -> base_Vector_Value_2efc9 {
    base_Vector_Value_2efc9::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_ValueNode_ptr_ValueNode_ptr_ptr(
    start: *mut *mut ValueNode,
    size: usize,
) -> Vector_ValueNode_ptr {
    Vector_ValueNode_ptr::new_ValueNode_ptr_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr(
    start: *const *mut ValueNode,
    size: usize,
) -> Vector_const_ValueNode_ptr {
    Vector_const_ValueNode_ptr::new_ValueNode_ptr_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_Tree_ptr(start: *mut *mut Tree, size: usize) -> Vector_Tree_ptr {
    Vector_Tree_ptr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_TrappingInstructionData(
    start: *mut TrappingInstructionData,
    size: usize,
) -> Vector_TrappingInstructionData {
    Vector_TrappingInstructionData::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Value_Value_ptr_usize_249_cf2fa(
    start: *mut crate::src::wasm::turboshaft_graph_interface::Value,
    size: usize,
) -> base_Vector_Value_747de {
    base_Vector_Value_747de::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_Value_Value_ptr_usize_249_5c2ef(
    start: *mut ConstantExpressionInterface_Value,
    size: usize,
) -> base_Vector_Value_b8867 {
    base_Vector_Value_b8867::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_LiftoffVarState(start: *mut LiftoffVarState, size: usize) -> Vector_LiftoffVarState {
    Vector_LiftoffVarState::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_UnpublishedWasmCode(start: *mut UnpublishedWasmCode, size: usize) -> Vector_UnpublishedWasmCode {
    Vector_UnpublishedWasmCode::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_ValueBase_FullValidationTag_ValueBase_FullValidationTag_ptr(
    start: *mut ValueBase_FullValidationTag,
    size: usize,
) -> Vector_ValueBase_FullValidationTag {
    Vector_ValueBase_FullValidationTag::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_ValueBase_NoValidationTag_ValueBase_NoValidationTag_ptr(
    start: *mut ValueBase_NoValidationTag,
    size: usize,
) -> Vector_ValueBase_NoValidationTag {
    Vector_ValueBase_NoValidationTag::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_ValueType_ValueType_ptr(start: *mut ValueType, size: usize) -> Vector_ValueType {
    Vector_ValueType::new_ValueType_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_WasmCode_ptr(start: *mut *mut WasmCode, size: usize) -> Vector_WasmCode_ptr {
    Vector_WasmCode_ptr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_WasmCode_ptr(start: *const *mut WasmCode, size: usize) -> Vector_const_WasmCode_ptr {
    Vector_const_WasmCode_ptr::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_WasmCompilationResult(
    start: *mut WasmCompilationResult,
    size: usize,
) -> Vector_WasmCompilationResult {
    Vector_WasmCompilationResult::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_WasmCompilationUnit(start: *mut WasmCompilationUnit, size: usize) -> Vector_WasmCompilationUnit {
    Vector_WasmCompilationUnit::new_WasmCompilationUnit_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_WasmDeoptEntry(start: *mut WasmDeoptEntry, size: usize) -> Vector_WasmDeoptEntry {
    Vector_WasmDeoptEntry::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_WellKnownImport(start: *mut WellKnownImport, size: usize) -> Vector_WellKnownImport {
    Vector_WellKnownImport::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_member(start: *const rt::MemberFn, size: usize) -> Vector_const_member {
    Vector_const_member::new(start, size)
}

// Construct a Vector from anything compatible with std::data and std::size (ie,
// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_dd5c(c: array_MaybeRegisterRepresentation_0) -> Vector_561c {
    VectorOf_486a(data_d622(c), size_07b8(c))
}

#[inline]
pub unsafe fn VectorOf_9b0d(c: *const array_MaybeRegisterRepresentation_1) -> Vector_561c {
    VectorOf_486a(data_01b8(c), size_b991(*c))
}

#[inline]
pub unsafe fn VectorOf_2c19(c: *const array_MaybeRegisterRepresentation_2) -> Vector_561c {
    VectorOf_486a(data_32e8(c), size_be6c(*c))
}

#[inline]
pub unsafe fn VectorOf_7219(c: *const array_MaybeRegisterRepresentation_3) -> Vector_561c {
    VectorOf_486a(data_3c6f(c), size_62f5(*c))
}

#[inline]
pub unsafe fn VectorOf_bab4(c: *const array_MaybeRegisterRepresentation_4) -> Vector_561c {
    VectorOf_486a(data_a8a1(c), size_6109(*c))
}

#[inline]
pub unsafe fn VectorOf_d603(c: array_RegisterRepresentation_0) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(
        data_array_RegisterRepresentation_0(c),
        size_array_RegisterRepresentation_0(c),
    )
}

#[inline]
pub unsafe fn VectorOf_f150(c: *const array_RegisterRepresentation_1) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(
        data_array_RegisterRepresentation_1(c),
        size_array_RegisterRepresentation_1(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_a4b7(c: *const array_RegisterRepresentation_2) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(
        data_array_RegisterRepresentation_2(c),
        size_array_RegisterRepresentation_2(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_7031(c: *const array_RegisterRepresentation_3) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(
        data_array_RegisterRepresentation_3(c),
        size_array_RegisterRepresentation_3(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_array_member_108_ref(c: *const array_member_108) -> Vector_const_member {
    VectorOf_const_member(data_array_member_108(c), size_array_member_108(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_111_ref(c: *const array_member_111) -> Vector_const_member {
    VectorOf_const_member(data_array_member_111(c), size_array_member_111(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_112_ref(c: *const array_member_112) -> Vector_const_member {
    VectorOf_const_member(data_array_member_112(c), size_array_member_112(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_122_ref(c: *const array_member_122) -> Vector_const_member {
    VectorOf_const_member(data_array_member_122(c), size_array_member_122(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_140_ref(c: *const array_member_140) -> Vector_const_member {
    VectorOf_const_member(data_array_member_140(c), size_array_member_140(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_154_ref(c: *const array_member_154) -> Vector_const_member {
    VectorOf_const_member(data_array_member_154(c), size_array_member_154(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_42_ref(c: *const array_member_42) -> Vector_const_member {
    VectorOf_const_member(data_array_member_42(c), size_array_member_42(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_43_ref(c: *const array_member_43) -> Vector_const_member {
    VectorOf_const_member(data_array_member_43(c), size_array_member_43(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_44_ref(c: *const array_member_44) -> Vector_const_member {
    VectorOf_const_member(data_array_member_44(c), size_array_member_44(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_45_ref(c: *const array_member_45) -> Vector_const_member {
    VectorOf_const_member(data_array_member_45(c), size_array_member_45(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_48_ref(c: *const array_member_48) -> Vector_const_member {
    VectorOf_const_member(data_array_member_48(c), size_array_member_48(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_51_ref(c: *const array_member_51) -> Vector_const_member {
    VectorOf_const_member(data_array_member_51(c), size_array_member_51(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_56_ref(c: *const array_member_56) -> Vector_const_member {
    VectorOf_const_member(data_array_member_56(c), size_array_member_56(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_94_ref(c: *const array_member_94) -> Vector_const_member {
    VectorOf_const_member(data_array_member_94(c), size_array_member_94(c))
}

#[inline]
pub unsafe fn VectorOf_array_member_95_ref(c: *const array_member_95) -> Vector_const_member {
    VectorOf_const_member(data_array_member_95(c), size_array_member_95(c))
}

#[inline]
pub unsafe fn base_VectorOf_string_ref_string_ref_256_1bdf2(c: *const string) -> Vector_const_i8 {
    VectorOf_const_i8(data_string_31(c), size_string(c))
}

#[inline]
pub unsafe fn VectorOf_string_view_ref(c: string_view) -> Vector_const_i8 {
    VectorOf_const_i8(data_string_view(c), size_string_view(c))
}

#[inline]
pub unsafe fn VectorOf_vector_f64_ref(c: *const vector_f64) -> Vector_const_f64 {
    VectorOf_const_f64(data_vector_f64(c), size_vector_f64(c))
}

#[inline]
pub unsafe fn VectorOf_vector_f32_ref(c: *const vector_f32) -> Vector_const_f32 {
    VectorOf_const_f32(data_vector_f32(c), size_vector_f32(c))
}

#[inline]
pub unsafe fn VectorOf_vector_u32_ref(c: *const vector_u32) -> Vector_const_u32 {
    VectorOf_const_u32(data_vector_u32(c), size_vector_u32(c))
}

#[inline]
pub unsafe fn VectorOf_vector_usize_ref(c: *const vector_usize) -> Vector_const_usize {
    VectorOf_const_usize(data_vector_usize(c), size_vector_usize(c))
}

#[inline]
pub unsafe fn base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_7d734(
    c: *const vector_WasmCode_ptr,
) -> Vector_const_WasmCode_ptr {
    VectorOf_const_WasmCode_ptr(data_vector_WasmCode_ptr_31(c), size_vector_WasmCode_ptr(c))
}

#[inline]
pub unsafe fn base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_04229(
    c: *const vector_WellKnownImport,
) -> Vector_const_WellKnownImport {
    VectorOf_const_WellKnownImport(data_vector_WellKnownImport_31(c), size_vector_WellKnownImport(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_7e037(c: *const [u8; 16]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_16(c), size_u8_16(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_9c595(c: *const [u8; 17]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_17(c), size_u8_17(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_f64_16_ref(c: *const SmallVector_f64_16) -> Vector_const_f64 {
    VectorOf_const_f64(data_SmallVector_f64_16(c), size_SmallVector_f64_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_f32_16_ref(c: *const SmallVector_f32_16) -> Vector_const_f32 {
    VectorOf_const_f32(data_SmallVector_f32_16(c), size_SmallVector_f32_16(c))
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_1768d(
    c: *const SmallVector_u32_16,
) -> Vector_const_u32 {
    VectorOf_const_u32(data_SmallVector_u32_16_31(c), size_SmallVector_u32_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u32_8_ref(c: *const SmallVector_u32_8) -> Vector_const_u32 {
    VectorOf_const_u32(data_SmallVector_u32_8(c), size_SmallVector_u32_8(c))
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_29bdd(
    c: *const SmallVector_usize_16,
) -> Vector_const_usize {
    VectorOf_const_usize(data_SmallVector_usize_16_31(c), size_SmallVector_usize_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_usize_8_ref(c: *const SmallVector_usize_8) -> Vector_const_usize {
    VectorOf_const_usize(data_SmallVector_usize_8(c), size_SmallVector_usize_8(c))
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_Handle_Map_8_ref_SmallVector_Handle_Map_8_ref_256_87f03(
    c: *const SmallVector_Handle_Map_8,
) -> Vector_const_Handle_Map {
    VectorOf_const_Handle_Map(data_SmallVector_Handle_Map_8_31(c), size_SmallVector_Handle_Map_8(c))
}

#[inline]
pub unsafe fn VectorOf_4b45(c: *const UniqueArray_const_WasmCodeRange) -> Vector_const_WasmCodeRange {
    VectorOf_const_WasmCodeRange(data_UniqueArray_const_WasmCodeRange(c), size_UniqueArray_const_WasmCodeRange(c))
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_u32_ref(c: *const UniqueArray_u32) -> Vector_u32 {
    VectorOf_u32_u32_ptr(data_UniqueArray_u32(c), size_UniqueArray_u32(c))
}

#[inline]
pub unsafe fn VectorOf_Vector_const_WellKnownImport_ref(
    c: Vector_const_WellKnownImport,
) -> Vector_const_WellKnownImport {
    VectorOf_const_WellKnownImport(data_Vector_const_WellKnownImport(c), size_Vector_const_WellKnownImport(c))
}

#[inline]
pub unsafe fn VectorOf_Vector_OpIndex_ref(c: Vector_OpIndex) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_Vector_OpIndex(c), size_Vector_OpIndex(c))
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_MapRef_ref_ZoneVector_MapRef_ref_256_e052d(
    c: *const ZoneVector_MapRef,
) -> Vector_const_MapRef {
    VectorOf_const_MapRef(data_ZoneVector_MapRef_31(c), size_ZoneVector_MapRef(c))
}

#[inline]
pub unsafe fn VectorOf_ZoneVector_UseInterval_ref(c: *const ZoneVector_UseInterval) -> Vector_const_UseInterval {
    VectorOf_const_UseInterval(data_ZoneVector_UseInterval(c), size_ZoneVector_UseInterval(c))
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_5c0d5(
    c: *const ZoneVector_OpIndex,
) -> Vector_const_OpIndex {
    VectorOf_const_OpIndex(data_ZoneVector_OpIndex_31(c), size_ZoneVector_OpIndex(c))
}

#[inline]
pub unsafe fn VectorOf_3af6(c: *const ZoneVector_TrappingInstructionData) -> Vector_const_TrappingInstructionData {
    VectorOf_const_TrappingInstructionData(data_f21f(c), size_4f55(c))
}

#[inline]
pub unsafe fn VectorOf_UseIntervalVector_ref(c: *const UseIntervalVector) -> Vector_const_UseInterval {
    VectorOf_const_UseInterval(data_UseIntervalVector(c), size_UseIntervalVector(c))
}

#[inline]
pub unsafe fn VectorOf_RegisterRepresentation_array_ref(
    c: *const [RegisterRepresentation; 1],
) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(data_const_RegisterRepresentation_1(c), size_RegisterRepresentation_1(c))
}

#[inline]
pub unsafe fn base_VectorOf_ValueType_array_ref_ValueType_array_ref_256_f61d7(
    c: *const [ValueType; 1],
) -> Vector_const_ValueType {
    VectorOf_const_ValueType(data_const_ValueType_1(c), size_ValueType_1(c))
}

#[inline]
pub unsafe fn base_VectorOf_ValueType_array_ref_ValueType_array_ref_256_1980b(
    c: *const [ValueType; 2],
) -> Vector_const_ValueType {
    VectorOf_const_ValueType(data_const_ValueType_2(c), size_ValueType_2(c))
}

#[inline]
pub unsafe fn VectorOf_array_i8_128_ref(c: *mut array_i8_128) -> Vector_i8 {
    VectorOf_i8(data_array_i8_128(c), size_array_i8_128(c))
}

#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_1_ref(
    c: *mut array_DirectHandle_Object_1,
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_array_DirectHandle_Object_1(c),
        size_array_DirectHandle_Object_1(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_2_ref(
    c: *mut array_DirectHandle_Object_2,
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_array_DirectHandle_Object_2(c),
        size_array_DirectHandle_Object_2(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_span_const_u8_ref(c: span_const_u8) -> Vector_const_u8 {
    VectorOf_const_u8(data_span_const_u8(c), size_span_const_u8(c))
}

#[inline]
pub unsafe fn base_VectorOf_string_ref_string_ref_256_4704a(c: *mut string) -> Vector_i8 {
    VectorOf_i8(data_string(c), size_string(c))
}

#[inline]
pub unsafe fn VectorOf_vector_i32_ref(c: *mut vector_i32) -> Vector_i32 {
    VectorOf_i32(data_vector_i32(c), size_vector_i32(c))
}

#[inline]
pub unsafe fn VectorOf_vector_u8_ref(c: *mut vector_u8) -> Vector_u8 {
    VectorOf_u8(data_vector_u8(c), size_vector_u8(c))
}

#[inline]
pub unsafe fn VectorOf_vector_u16_ref(c: *mut __Cr_vector_u16_afb8d) -> Vector_u16 {
    VectorOf_u16(data_vector_u16(c), size_vector_u16(c))
}

#[inline]
pub unsafe fn VectorOf_vector_VirtualMemory_ref(c: *mut vector_VirtualMemory) -> Vector_VirtualMemory {
    VectorOf_VirtualMemory(data_vector_VirtualMemory(c), size_vector_VirtualMemory(c))
}

#[inline]
pub unsafe fn VectorOf_vector_UnpublishedWasmCode_ref(
    c: *mut vector_UnpublishedWasmCode,
) -> Vector_UnpublishedWasmCode {
    VectorOf_UnpublishedWasmCode(data_vector_UnpublishedWasmCode(c), size_vector_UnpublishedWasmCode(c))
}

#[inline]
pub unsafe fn VectorOf_vector_ValueType_ref(c: *mut vector_ValueType) -> Vector_ValueType {
    VectorOf_ValueType_ValueType_ptr(data_vector_ValueType(c), size_vector_ValueType(c))
}

#[inline]
pub unsafe fn VectorOf_vector_ValueType(c: *mut vector_ValueType) -> Vector_ValueType {
    VectorOf_ValueType_ValueType_ptr(data_vector_ValueType(c), size_vector_ValueType(c))
}

#[inline]
pub unsafe fn base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_e90ce(
    c: *mut vector_WasmCode_ptr,
) -> Vector_WasmCode_ptr {
    VectorOf_WasmCode_ptr(data_vector_WasmCode_ptr(c), size_vector_WasmCode_ptr(c))
}

#[inline]
pub unsafe fn VectorOf_vector_WasmCompilationResult_ref(
    c: *mut vector_WasmCompilationResult,
) -> Vector_WasmCompilationResult {
    VectorOf_WasmCompilationResult(data_vector_WasmCompilationResult(c), size_vector_WasmCompilationResult(c))
}

#[inline]
pub unsafe fn VectorOf_vector_WasmCompilationUnit_ref(
    c: *mut vector_WasmCompilationUnit,
) -> Vector_WasmCompilationUnit {
    VectorOf_WasmCompilationUnit(data_vector_WasmCompilationUnit(c), size_vector_WasmCompilationUnit(c))
}

#[inline]
pub unsafe fn base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_490ec(
    c: *mut vector_WellKnownImport,
) -> Vector_WellKnownImport {
    VectorOf_WellKnownImport(data_vector_WellKnownImport(c), size_vector_WellKnownImport(c))
}

#[inline]
pub unsafe fn VectorOf_LocalVector_Value_ref(c: *mut LocalVector_Value) -> Vector_Local_Value {
    VectorOf_Local_Value(data_LocalVector_Value(c), size_LocalVector_Value(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_bool_8_ref(c: *mut SmallVector_bool_8) -> Vector_bool {
    VectorOf_bool_bool_ptr(data_SmallVector_bool_8(c), size_SmallVector_bool_8(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_32_ref(c: *mut SmallVector_u8_32) -> Vector_u8 {
    VectorOf_u8(data_SmallVector_u8_32(c), size_SmallVector_u8_32(c))
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_6127c(
    c: *mut SmallVector_u32_16,
) -> Vector_u32 {
    VectorOf_u32_u32_ptr(data_SmallVector_u32_16(c), size_SmallVector_u32_16(c))
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_7ac6f(
    c: *mut SmallVector_usize_16,
) -> Vector_usize {
    VectorOf_usize_usize_ptr(data_SmallVector_usize_16(c), size_SmallVector_usize_16(c))
}

#[inline]
pub unsafe fn VectorOf_cbd8(c: *mut SmallVector_UseCounterFeature_26) -> Vector_UseCounterFeature {
    VectorOf_UseCounterFeature_UseCounterFeature_ptr(
        data_SmallVector_UseCounterFeature_26(c),
        size_SmallVector_UseCounterFeature_26(c),
    )
}

#[inline]
pub unsafe fn VectorOf_bb3b(c: *mut SmallVector_UseCounterFeature_8) -> Vector_UseCounterFeature {
    VectorOf_UseCounterFeature_UseCounterFeature_ptr(
        data_SmallVector_UseCounterFeature_8(c),
        size_SmallVector_UseCounterFeature_8(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_SmallVector_Handle_Map_8_ref_SmallVector_Handle_Map_8_ref_256_0340e(
    c: *mut SmallVector_Handle_Map_8,
) -> Vector_Handle_Map {
    VectorOf_Handle_Map(data_SmallVector_Handle_Map_8(c), size_SmallVector_Handle_Map_8(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Label_ptr_64_ref(c: *mut SmallVector_Label_ptr_64) -> Vector_Label_ptr {
    VectorOf_Label_ptr(data_SmallVector_Label_ptr_64(c), size_SmallVector_Label_ptr_64(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_MachineType_32_ref(c: *mut SmallVector_MachineType_32) -> Vector_MachineType {
    VectorOf_MachineType(data_SmallVector_MachineType_32(c), size_SmallVector_MachineType_32(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_MapRef_3_ref(c: *mut SmallVector_MapRef_3) -> Vector_MapRef {
    VectorOf_MapRef_MapRef_ptr(data_SmallVector_MapRef_3(c), size_SmallVector_MapRef_3(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Node_ptr_1_ref(c: *mut SmallVector_Node_ptr_1) -> Vector_Node_ptr {
    VectorOf_Node_ptr(data_SmallVector_Node_ptr_1(c), size_SmallVector_Node_ptr_1(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Node_ptr_16_ref(c: *mut SmallVector_Node_ptr_16) -> Vector_Node_ptr {
    VectorOf_Node_ptr(data_SmallVector_Node_ptr_16(c), size_SmallVector_Node_ptr_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Instr_32_ref(c: *mut SmallVector_Instr_32) -> Vector_Instr {
    VectorOf_Instr(data_SmallVector_Instr_32(c), size_SmallVector_Instr_32(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_1_ref(c: *mut SmallVector_OpIndex_1) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_1(c), size_SmallVector_OpIndex_1(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_16_ref(c: *mut SmallVector_OpIndex_16) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_16(c), size_SmallVector_OpIndex_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_2_ref(c: *mut SmallVector_OpIndex_2) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_2(c), size_SmallVector_OpIndex_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_32_ref(c: *mut SmallVector_OpIndex_32) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_32(c), size_SmallVector_OpIndex_32(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_4_ref(c: *mut SmallVector_OpIndex_4) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_4(c), size_SmallVector_OpIndex_4(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_64_ref(c: *mut SmallVector_OpIndex_64) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_64(c), size_SmallVector_OpIndex_64(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_OpIndex_8_ref(c: *mut SmallVector_OpIndex_8) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallVector_OpIndex_8(c), size_SmallVector_OpIndex_8(c))
}

#[inline]
pub unsafe fn VectorOf_e655(c: *mut SmallVector_RegisterRepresentation_2) -> Vector_RegisterRepresentation {
    VectorOf_RegisterRepresentation(data_9d1e(c), size_a400(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Snapshot_4_ref(c: *mut SmallVector_Snapshot_4) -> base_Vector_Snapshot_169c0 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5c4fd(data_SmallVector_Snapshot_4(c), size_SmallVector_Snapshot_4(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Snapshot_8_ref(c: *mut SmallVector_Snapshot_8) -> base_Vector_Snapshot_8b07d {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_06376(data_SmallVector_Snapshot_8(c), size_SmallVector_Snapshot_8(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Case_16_ref(c: *mut SmallVector_Case_16) -> Vector_Case {
    VectorOf_Case(data_SmallVector_Case_16(c), size_SmallVector_Case_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Type_4_ref(c: *mut SmallVector_Type_4) -> Vector_Type {
    VectorOf_Type(data_SmallVector_Type_4(c), size_SmallVector_Type_4(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_BigInt_2_ref(c: *mut SmallVector_V_BigInt_2) -> Vector_V_BigInt {
    VectorOf_V_BigInt(data_SmallVector_V_BigInt_2(c), size_SmallVector_V_BigInt_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Boolean_2_ref(c: *mut SmallVector_V_Boolean_2) -> Vector_V_Boolean {
    VectorOf_V_Boolean(data_SmallVector_V_Boolean_2(c), size_SmallVector_V_Boolean_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_HeapObject_2_ref(c: *mut SmallVector_V_HeapObject_2) -> Vector_V_HeapObject {
    VectorOf_V_HeapObject(data_SmallVector_V_HeapObject_2(c), size_SmallVector_V_HeapObject_2(c))
}

#[inline]
pub unsafe fn VectorOf_0849(c: *mut SmallVector_V_InternalizedString_2) -> Vector_V_InternalizedString {
    VectorOf_V_InternalizedString(data_aa0b(c), size_1b35(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Map_2_ref(c: *mut SmallVector_V_Map_2) -> Vector_V_Map {
    VectorOf_V_Map(data_SmallVector_V_Map_2(c), size_SmallVector_V_Map_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Object_16_ref(c: *mut SmallVector_V_Object_16) -> Vector_V_Object {
    VectorOf_V_Object(data_SmallVector_V_Object_16(c), size_SmallVector_V_Object_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Object_2_ref(c: *mut SmallVector_V_Object_2) -> Vector_V_Object {
    VectorOf_V_Object(data_SmallVector_V_Object_2(c), size_SmallVector_V_Object_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Smi_2_ref(c: *mut SmallVector_V_Smi_2) -> Vector_V_Smi {
    VectorOf_V_Smi(data_SmallVector_V_Smi_2(c), size_SmallVector_V_Smi_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_String__2_ref(c: *mut SmallVector_V_String__2) -> Vector_V_String_ {
    VectorOf_V_String_(data_SmallVector_V_String__2(c), size_SmallVector_V_String__2(c))
}

#[inline]
pub unsafe fn VectorOf_a3b2(c: *mut SmallVector_8784) -> Vector_3e2f { VectorOf_b96c(data_9bf1(c), size_8a80(c)) }

#[inline]
pub unsafe fn VectorOf_d4d3(c: *mut SmallVector_V_Union_HeapNumber_Undefined_2) -> Vector_V_Union_HeapNumber_Undefined {
    VectorOf_V_Union_HeapNumber_Undefined(data_1357(c), size_a49d(c))
}

#[inline]
pub unsafe fn VectorOf_04c9(c: *mut SmallVector_223d) -> Vector_V_Union_Smi_HeapNumber_Undefined {
    VectorOf_V_Union_Smi_HeapNumber_Undefined(data_b9dd(c), size_451a(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Number_2_ref(c: *mut SmallVector_V_Number_2) -> Vector_V_Number {
    VectorOf_V_Number(data_SmallVector_V_Number_2(c), size_SmallVector_V_Number_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_WasmFuncRef_2_ref(c: *mut SmallVector_V_WasmFuncRef_2) -> Vector_V_WasmFuncRef {
    VectorOf_V_WasmFuncRef(data_SmallVector_V_WasmFuncRef_2(c), size_SmallVector_V_WasmFuncRef_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Any_8_ref(c: *mut SmallVector_V_Any_8) -> Vector_V_Any {
    VectorOf_V_Any_V_Any_ptr(data_SmallVector_V_Any_8(c), size_SmallVector_V_Any_8(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Float64_2_ref(c: *mut SmallVector_V_Float64_2) -> Vector_V_Float64 {
    VectorOf_V_Float64(data_SmallVector_V_Float64_2(c), size_SmallVector_V_Float64_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Word32_2_ref(c: *mut SmallVector_V_Word32_2) -> Vector_V_Word32 {
    VectorOf_V_Word32(data_SmallVector_V_Word32_2(c), size_SmallVector_V_Word32_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_V_Word64_2_ref(c: *mut SmallVector_V_Word64_2) -> Vector_V_Word64 {
    VectorOf_V_Word64(data_SmallVector_V_Word64_2(c), size_SmallVector_V_Word64_2(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_ValueNode_ptr_16_ref(c: *mut SmallVector_ValueNode_ptr_16) -> Vector_ValueNode_ptr {
    VectorOf_ValueNode_ptr_ValueNode_ptr_ptr(data_SmallVector_ValueNode_ptr_16(c), size_SmallVector_ValueNode_ptr_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_ValueType_32_ref(c: *mut SmallVector_ValueType_32) -> Vector_ValueType {
    VectorOf_ValueType_ValueType_ptr(data_SmallVector_ValueType_32(c), size_SmallVector_ValueType_32(c))
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_const_u8_ref(c: *mut UniqueArray_const_u8) -> Vector_const_u8 {
    VectorOf_const_u8(data_UniqueArray_const_u8(c), size_UniqueArray_const_u8(c))
}

#[inline]
pub unsafe fn VectorOf_UniqueArray_WasmDeoptEntry_ref(c: *mut UniqueArray_WasmDeoptEntry) -> Vector_WasmDeoptEntry {
    VectorOf_WasmDeoptEntry(data_UniqueArray_WasmDeoptEntry(c), size_UniqueArray_WasmDeoptEntry(c))
}

#[inline]
pub unsafe fn VectorOf_Vector_const_OpIndex_ref(c: Vector_const_OpIndex) -> Vector_const_OpIndex {
    VectorOf_const_OpIndex(data_Vector_const_OpIndex(c), size_Vector_const_OpIndex(c))
}

#[inline]
pub unsafe fn VectorOf_Vector_ValueNode_ptr_ref(c: Vector_ValueNode_ptr) -> Vector_ValueNode_ptr {
    VectorOf_ValueNode_ptr_ValueNode_ptr_ptr(data_Vector_ValueNode_ptr(c), size_Vector_ValueNode_ptr(c))
}

#[inline]
pub unsafe fn VectorOf_ResizableBuffer_u8_ref(c: *mut ResizableBuffer_u8) -> Vector_const_u8 {
    VectorOf_const_u8(data_ResizableBuffer_u8(c), size_ResizableBuffer_u8(c))
}

#[inline]
pub unsafe fn base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(
    c: *mut [DirectHandle_Object; 1],
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(data_DirectHandle_Object_1(c), size_DirectHandle_Object_1(c))
}

#[inline]
pub unsafe fn base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
    c: *mut [DirectHandle_Object; 2],
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(data_DirectHandle_Object_2(c), size_DirectHandle_Object_2(c))
}

#[inline]
pub unsafe fn base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(
    c: *mut [DirectHandle_Object; 3],
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(data_DirectHandle_Object_3(c), size_DirectHandle_Object_3(c))
}

#[inline]
pub unsafe fn base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_2ddb6(
    c: *mut [DirectHandle_Object; 4],
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(data_DirectHandle_Object_4(c), size_DirectHandle_Object_4(c))
}

#[inline]
pub unsafe fn VectorOf_MapHandles_ref(c: *mut MapHandles) -> Vector_DirectHandle_Map {
    VectorOf_DirectHandle_Map(data_MapHandles(c), size_MapHandles(c))
}

#[inline]
pub unsafe fn VectorOf_ba73(c: *mut DirectHandleSmallVector_Object_8) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_DirectHandleSmallVector_Object_8(c),
        size_DirectHandleSmallVector_Object_8(c),
    )
}

#[inline]
pub unsafe fn VectorOf_DirectHandleVector_Object_ref(c: *mut DirectHandleVector_Object) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_DirectHandleVector_Object(c),
        size_DirectHandleVector_Object(c),
    )
}

#[inline]
pub unsafe fn VectorOf_SmallZoneVector_MapRef_4_ref(c: *mut SmallZoneVector_MapRef_4) -> Vector_MapRef {
    VectorOf_MapRef_MapRef_ptr(data_SmallZoneVector_MapRef_4(c), size_SmallZoneVector_MapRef_4(c))
}

#[inline]
pub unsafe fn VectorOf_SmallZoneVector_MapRef_8_ref(c: *mut SmallZoneVector_MapRef_8) -> Vector_MapRef {
    VectorOf_MapRef_MapRef_ptr(data_SmallZoneVector_MapRef_8(c), size_SmallZoneVector_MapRef_8(c))
}

#[inline]
pub unsafe fn VectorOf_SmallZoneVector_OpIndex_16_ref(c: *mut SmallZoneVector_OpIndex_16) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallZoneVector_OpIndex_16(c), size_SmallZoneVector_OpIndex_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallZoneVector_OpIndex_4_ref(c: *mut SmallZoneVector_OpIndex_4) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_SmallZoneVector_OpIndex_4(c), size_SmallZoneVector_OpIndex_4(c))
}

#[inline]
pub unsafe fn VectorOf_IntVector_ref(c: *mut IntVector) -> Vector_i32 {
    VectorOf_i32(data_IntVector(c), size_IntVector(c))
}

#[inline]
pub unsafe fn VectorOf_ZoneVector_u8_ref(c: *mut ZoneVector_u8) -> Vector_u8 {
    VectorOf_u8(data_ZoneVector_u8(c), size_ZoneVector_u8(c))
}

#[inline]
pub unsafe fn VectorOf_ZoneVector_u32_ref(c: *mut ZoneVector_u32) -> Vector_u32 {
    VectorOf_u32_u32_ptr(data_ZoneVector_u32(c), size_ZoneVector_u32(c))
}

#[inline]
pub unsafe fn VectorOf_bee2(c: *mut ZoneVector_WasmInliningPosition) -> Vector_WasmInliningPosition {
    VectorOf_WasmInliningPosition(data_ZoneVector_WasmInliningPosition(c), size_ZoneVector_WasmInliningPosition(c))
}

#[inline]
pub unsafe fn VectorOf_ZoneVector_LoopInfo_ref(c: *mut internal_ZoneVector_LoopInfo_d2fd3) -> Vector_LoopInfo {
    VectorOf_LoopInfo(data_ZoneVector_LoopInfo(c), size_ZoneVector_LoopInfo(c))
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_MapRef_ref_ZoneVector_MapRef_ref_256_5ead6(
    c: *mut ZoneVector_MapRef,
) -> Vector_MapRef {
    VectorOf_MapRef_MapRef_ptr(data_ZoneVector_MapRef(c), size_ZoneVector_MapRef(c))
}

#[inline]
pub unsafe fn VectorOf_13e8(c: *mut ZoneVector_MaybeRegisterRepresentation) -> Vector_MaybeRegisterRepresentation {
    VectorOf_MaybeRegisterRepresentation(data_aeef(c), size_e101(c))
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_OpIndex_ref_ZoneVector_OpIndex_ref_256_d6605(
    c: *mut ZoneVector_OpIndex,
) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_ZoneVector_OpIndex(c), size_ZoneVector_OpIndex(c))
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_2c600(
    c: *mut internal_ZoneVector_Snapshot_1d13f,
) -> base_Vector_Snapshot_39308 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_4c30c(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_36711(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d7fab(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_bb944(
    c: *mut internal_ZoneVector_Snapshot_a3397,
) -> base_Vector_Snapshot_e525a {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_d1316(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_f45cd(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_79311(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_e09c5(
    c: *mut internal_ZoneVector_Snapshot_e0308,
) -> base_Vector_Snapshot_4ef60 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_162f3(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_7d021(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_230b7(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_a233b(
    c: *mut internal_ZoneVector_Snapshot_c8fb9,
) -> base_Vector_Snapshot_3fbed {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5a47a(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_32983(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_3d540(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_6db1a(
    c: *mut internal_ZoneVector_Snapshot_9a288,
) -> base_Vector_Snapshot_76ed7 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_2bf4b(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_9f094(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_1ea27(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_44146(
    c: *mut internal_ZoneVector_Snapshot_67270,
) -> base_Vector_Snapshot_d45b5 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5f2f0(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_753a4(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_6b787(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_27cee(
    c: *mut internal_ZoneVector_Snapshot_5999f,
) -> base_Vector_Snapshot_d75dc {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_6924f(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_c2540(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_c5e22(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_8445e(
    c: *mut internal_ZoneVector_Snapshot_59d5b,
) -> base_Vector_Snapshot_cdd58 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_5b733(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_97384(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_ab13b(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_ZoneVector_Snapshot_ref_ZoneVector_Snapshot_ref_256_f5a99(
    c: *mut internal_ZoneVector_Snapshot_cde86,
) -> base_Vector_Snapshot_ce224 {
    base_VectorOf_Snapshot_Snapshot_ptr_usize_249_029f9(
        __Cr_data_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_25_11301(c),
        __Cr_size_ZoneVector_Snapshot_ZoneVector_Snapshot_ref_29_d146d(c),
    )
}

#[inline]
pub unsafe fn VectorOf_0679(c: *mut ZoneVector_TrappingInstructionData) -> Vector_TrappingInstructionData {
    VectorOf_TrappingInstructionData(data_3271(c), size_4f55(c))
}

#[inline]
pub unsafe fn VectorOf_UsePositionVector_ref(c: *mut UsePositionVector) -> Vector_UsePosition_ptr {
    VectorOf_UsePosition_ptr(data_UsePositionVector(c), size_UsePositionVector(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_dcaa9(c: *mut [OpIndex; 2]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_2(c), size_OpIndex_2(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_5ada4(c: *mut [OpIndex; 3]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_3(c), size_OpIndex_3(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_647d3(c: *mut [OpIndex; 4]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_4(c), size_OpIndex_4(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_384e3(c: *mut [OpIndex; 5]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_5(c), size_OpIndex_5(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_43da1(c: *mut [OpIndex; 6]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_6(c), size_OpIndex_6(c))
}

#[inline]
pub unsafe fn base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_36006(c: *mut [OpIndex; 7]) -> Vector_OpIndex {
    VectorOf_OpIndex_OpIndex_ptr(data_OpIndex_7(c), size_OpIndex_7(c))
}

// Construct a Vector from an initializer list. The vector can obviously only be
// used as long as the initializer list is live. Valid uses include direct use
// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_bool(list: initializer_list_bool) -> Vector_const_bool {
    VectorOf_const_bool(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_f64(list: initializer_list_f64) -> Vector_const_f64 {
    VectorOf_const_f64(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_f32(list: initializer_list_f32) -> Vector_const_f32 {
    VectorOf_const_f32(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_u32(list: initializer_list_u32) -> Vector_const_u32 {
    VectorOf_const_u32(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_usize(list: initializer_list_usize) -> Vector_const_usize {
    VectorOf_const_usize(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_UseCounterFeature(list: initializer_list_UseCounterFeature) -> Vector_const_UseCounterFeature {
    VectorOf_const_UseCounterFeature(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_Object(
    list: initializer_list_DirectHandle_Object,
) -> Vector_const_DirectHandle_Object {
    VectorOf_const_DirectHandle_Object(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_MapRef(list: initializer_list_MapRef) -> Vector_const_MapRef {
    VectorOf_const_MapRef(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_OpIndex(list: initializer_list_OpIndex) -> Vector_const_OpIndex {
    VectorOf_const_OpIndex(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_9a745(
    list: std__initializer_list_Snapshot_a381a,
) -> base_Vector_const_Snapshot_16db9 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_40ce0(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_fdf78(
    list: std__initializer_list_Snapshot_947fb,
) -> base_Vector_const_Snapshot_413f4 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_bd2ac(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_6dc1e(
    list: std__initializer_list_Snapshot_0004d,
) -> base_Vector_const_Snapshot_e95c6 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_831a4(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_86f20(
    list: std__initializer_list_Snapshot_cb2d3,
) -> base_Vector_const_Snapshot_d349a {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_5498b(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_9e729(
    list: std__initializer_list_Snapshot_25195,
) -> base_Vector_const_Snapshot_c0b00 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_b4761(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_6ecc5(
    list: std__initializer_list_Snapshot_a8170,
) -> base_Vector_const_Snapshot_7996d {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_74e45(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_4c6c9(
    list: std__initializer_list_Snapshot_7f4a8,
) -> base_Vector_const_Snapshot_f9634 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_fec04(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_2d290(
    list: std__initializer_list_Snapshot_5658b,
) -> base_Vector_const_Snapshot_df2df {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_73d09(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_f39b3(
    list: std__initializer_list_Snapshot_e85c6,
) -> base_Vector_const_Snapshot_215e4 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_6f2af(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_V_Any(list: initializer_list_V_Any) -> Vector_const_V_Any {
    VectorOf_const_V_Any(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Value_initializer_list_Value_265_279dd(
    list: std__initializer_list_Value_08770,
) -> base_Vector_const_Value_91c72 {
    base_VectorOf_const_Value_Value_ptr_usize_249_ca95a(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_ValueNode_ptr(list: initializer_list_ValueNode_ptr) -> Vector_const_ValueNode_ptr {
    VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_const_ValueNode_ptr(list: initializer_list_const_ValueNode_ptr) -> Vector_const_ValueNode_ptr {
    VectorOf_const_ValueNode_ptr_ValueNode_ptr_ptr(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Value_initializer_list_Value_265_e0278(
    list: std__initializer_list_Value_e173b,
) -> base_Vector_const_Value_fc72b {
    base_VectorOf_const_Value_Value_ptr_usize_249_49b3a(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_ValueBase_FullValidationTag(list: initializer_list_ValueBase_FullValidationTag) -> Vector_013e {
    VectorOf_d28e(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_ValueBase_NoValidationTag(
    list: initializer_list_ValueBase_NoValidationTag,
) -> Vector_const_ValueBase_NoValidationTag {
    VectorOf_const_ValueBase_NoValidationTag(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_ValueType(list: initializer_list_ValueType) -> Vector_const_ValueType {
    VectorOf_const_ValueType(list.begin(), list.size())
}
