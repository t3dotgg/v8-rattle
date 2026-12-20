// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::{
    LocalVector_Context, LocalVector_Value, Local_Context, Local_String_, Local_Value, MaybeLocal_Value,
};
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__ranges::data::data;
use crate::lib::__ranges::size::size;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::temporal_rs_ArithmeticOverflow;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::src::ast::ast::{Expression, ObjectLiteralProperty, Statement};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::base::vector::{
    Vector_DirectHandle_Map, Vector_InliningTree_ptr, Vector_ValueType, Vector_const_OpIndex, Vector_const_i32,
    Vector_const_i8, Vector_const_u8, Vector_i8, base_Vector_Value_747de, base_Vector_Value_b8867,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::WasmInliningPosition;
use crate::src::compiler::backend::register_allocator::{LifetimePosition, UseInterval, UsePosition};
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
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_961c9, __Cr___wrap_iter_const_Value_ptr_f3f47,
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_769d, __wrap_iter_DirectHandle_Map_ptr,
    __wrap_iter_MaybeLocal_Value_ptr, __wrap_iter_const_Local_Value_ptr, __wrap_iter_const_OpIndex_ptr,
    __wrap_iter_const_ValueType_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_string_view_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr_to_address_CatchCase_CatchCase_ptr_183_6be12, __Cr_to_address_CatchCase_CatchCase_ptr_183_ed6ca,
    __Cr_to_address_Entry_Entry_ptr_183_06c20, __Cr_to_address_Entry_Entry_ptr_183_0e4b1,
    __Cr_to_address_Entry_Entry_ptr_183_0f839, __Cr_to_address_Entry_Entry_ptr_183_19696,
    __Cr_to_address_Entry_Entry_ptr_183_1c053, __Cr_to_address_Entry_Entry_ptr_183_3066a,
    __Cr_to_address_Entry_Entry_ptr_183_35bc6, __Cr_to_address_Entry_Entry_ptr_183_50ece,
    __Cr_to_address_Entry_Entry_ptr_183_53399, __Cr_to_address_Entry_Entry_ptr_183_6cb2f,
    __Cr_to_address_Entry_Entry_ptr_183_7d6e2, __Cr_to_address_Entry_Entry_ptr_183_8d321,
    __Cr_to_address_Entry_Entry_ptr_183_d4835, __Cr_to_address_Entry_Entry_ptr_183_d6b68,
    __Cr_to_address_Entry_Entry_ptr_183_d7c4f, __Cr_to_address_Entry_Entry_ptr_183_dbbd9,
    __Cr_to_address_Entry_Entry_ptr_183_dbe26, __Cr_to_address_Entry_Entry_ptr_183_e12e4,
    __Cr_to_address_Entry_Entry_ptr_183_ed610, __Cr_to_address_Entry_Entry_ptr_183_ed7b9,
    __Cr_to_address_Entry_Entry_ptr_183_fb4ac, __Cr_to_address_Entry_Entry_ptr_183_fbf29,
    __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_c0ec3,
    __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_eb6b2, __Cr_to_address_LogEntry_LogEntry_ptr_183_0133e,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_08e7f, __Cr_to_address_LogEntry_LogEntry_ptr_183_3c8c5,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_53583, __Cr_to_address_LogEntry_LogEntry_ptr_183_5efa0,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_8304b, __Cr_to_address_LogEntry_LogEntry_ptr_183_b053e,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_c4736, __Cr_to_address_LogEntry_LogEntry_ptr_183_c806e,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_cb236, __Cr_to_address_LogEntry_LogEntry_ptr_183_e9de3,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_07158, __Cr_to_address_Snapshot_Snapshot_ptr_183_1278b,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_14c0c, __Cr_to_address_Snapshot_Snapshot_ptr_183_25c0d,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_55a13, __Cr_to_address_Snapshot_Snapshot_ptr_183_6acb8,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_7b176, __Cr_to_address_Snapshot_Snapshot_ptr_183_b592a,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_e786c, __Cr_to_address_Snapshot_Snapshot_ptr_183_f0c2d,
    __Cr_to_address_Snapshot_Snapshot_ptr_183_f9423, __Cr_to_address_Value_Value_ptr_183_00bb2,
    __Cr_to_address_Value_Value_ptr_183_1ba11, __Cr_to_address_Value_Value_ptr_183_69ab0,
    __Cr_to_address_Value_Value_ptr_183_f8cf0, __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_56ad3,
    __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_e25f2,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_14610, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_26eba,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_27f3e, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_3d052,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_4697a, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_62b81,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_72798, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_734ee,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_87bbf, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d8a92,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_e43d5, __Cr_to_address_const_Value_Value_ptr_183_195eb,
    __Cr_to_address_const_Value_Value_ptr_183_870e4, to_address_0ee5, to_address_11ff, to_address_3bde,
    to_address_478a, to_address_8012, to_address_Block, to_address_BlockState, to_address_Block_ptr,
    to_address_CallSiteFeedback, to_address_CanonicalType, to_address_Case, to_address_CharacterRange,
    to_address_ContextScopeInfo, to_address_DirectHandle_InternalizedString, to_address_DirectHandle_Map,
    to_address_DirectHandle_Object, to_address_DirectHandle_String_, to_address_EffectHandler, to_address_Flag,
    to_address_HAMT_ValueNode_ptr_Range, to_address_Handle_Map, to_address_HandlerCase, to_address_InliningTree_ptr,
    to_address_Instr, to_address_Instruction, to_address_Label_ptr, to_address_LiftoffVarState, to_address_Local_Value,
    to_address_LoopInfo, to_address_MachineType, to_address_MapRef, to_address_MaybeRegisterRepresentation,
    to_address_Node_ptr, to_address_ObjectData_ptr, to_address_OpIndex, to_address_PreparseDataBuilder_ptr,
    to_address_RegisterRepresentation, to_address_ScriptData, to_address_ScriptIdAndContext,
    to_address_TrappingInstructionData, to_address_Tree_ptr, to_address_Type, to_address_UnpublishedWasmCode,
    to_address_UseCounterFeature, to_address_UsePosition_ptr, to_address_V_Any, to_address_V_BigInt,
    to_address_V_Boolean, to_address_V_Float64, to_address_V_HeapObject, to_address_V_InternalizedString,
    to_address_V_Map, to_address_V_Number, to_address_V_Object, to_address_V_Smi, to_address_V_String_,
    to_address_V_Union_HeapNumber_Undefined, to_address_V_Union_Smi_HeapNumber_Undefined, to_address_V_WasmFuncRef,
    to_address_V_Word32, to_address_V_Word64, to_address_ValueBase_FullValidationTag,
    to_address_ValueBase_NoValidationTag, to_address_ValueNode_ptr, to_address_ValueType,
    to_address_Vector_InliningTree_ptr, to_address_VirtualMemory, to_address_WasmCode_ptr,
    to_address_WasmCompilationResult, to_address_WasmCompilationUnit, to_address_WasmDeoptEntry,
    to_address_WasmInliningPosition, to_address_WasmValue, to_address_WellKnownImport, to_address_b02c,
    to_address_bool, to_address_c1dd, to_address_cf52, to_address_const_CFunction, to_address_const_CanonicalType,
    to_address_const_CanonicalValueType, to_address_const_CharacterRange, to_address_const_DirectHandle_AccessorInfo,
    to_address_const_DirectHandle_Map, to_address_const_DirectHandle_Object, to_address_const_DirectHandle_Script,
    to_address_const_DirectHandle_String_, to_address_const_Expression_ptr, to_address_const_Handle_Map,
    to_address_const_Instr, to_address_const_Instruction, to_address_const_Label_ptr, to_address_const_LiftoffVarState,
    to_address_const_LoopInfo, to_address_const_MachineType, to_address_const_MapMaskAndOr, to_address_const_MapRef,
    to_address_const_ObjectLiteralProperty_ptr, to_address_const_OpIndex, to_address_const_PreparseDataBuilder_ptr,
    to_address_const_RegisterRepresentation, to_address_const_Statement_ptr, to_address_const_StoreObservability,
    to_address_const_TrappingInstructionData, to_address_const_Tree_ptr, to_address_const_Type,
    to_address_const_UseCounterFeature, to_address_const_UseInterval, to_address_const_V_Any,
    to_address_const_ValueBase_NoValidationTag, to_address_const_ValueKind, to_address_const_ValueNode_ptr,
    to_address_const_ValueType, to_address_const_WasmCodeRange, to_address_const_WasmCode_ptr,
    to_address_const_WellKnownImport, to_address_const_bool, to_address_const_f32, to_address_const_f64,
    to_address_const_i32, to_address_const_i8, to_address_const_member, to_address_const_u16, to_address_const_u32,
    to_address_const_u8, to_address_const_usize, to_address_e198, to_address_i32, to_address_i8,
    to_address_pair_ValueNode_ptr_InputLocation, to_address_u16, to_address_u32, to_address_u8, to_address_usize,
};
use crate::src::copies::lib::__optional::optional::optional_Value;
use crate::src::copies::lib::__utility::pair::pair_ValueNode_ptr_InputLocation;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::copies::lib::array::{
    __Cr_array_RoundingMode_9_0aeab, __Cr_array_RoundingMode_9_5dca4, __Cr_array_Style_3_afd1e,
    __Cr_array_Style_3_c2be5, __Cr_array_Style_3_e52ba, __Cr_array_Style_4_94e84, __Cr_array_Style_4_beb81,
    array_ArithmeticOverflow_2, array_CaseFirst_3, array_CompactDisplay_2, array_CurrencyDisplay_4,
    array_CurrencySign_2, array_DateTimeStyle_4, array_Disambiguation_4, array_DisplayCalendar_4,
    array_DisplayOffset_2, array_DisplayTimeZone_3, array_Display_2, array_Fallback_2, array_FormatMatcherOption_2,
    array_Granularity_3, array_HourCycle_4, array_LanguageDisplay_2, array_LifetimePosition_32, array_Local_String__1,
    array_Local_Value_1, array_MatcherOption_2, array_Notation_4, array_Numeric_2, array_OffsetDisambiguation_4,
    array_RoundingPriority_3, array_Sensitivity_4, array_SignDisplay_5, array_TrailingZeroDisplay_2,
    array_TransitionDirection_2, array_Type_2, array_Type_3, array_Type_4, array_Type_6, array_UnitDisplay_3,
    array_Usage_2, array_UseGrouping_3, array_i8_100, array_i8_128, array_i8_20, array_i8_24, array_i8_256,
    array_i8_28, array_i8_32, array_i8_48, array_i8_50, array_i8_64, array_optional_Value_21, array_string_view_2,
    array_string_view_21, array_string_view_3, array_string_view_4, array_string_view_5, array_string_view_6,
    array_string_view_9,
};
use crate::src::copies::lib::initializer_list::initializer_list_FieldStyle;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleVector_Map, DirectHandle_AccessorInfo, DirectHandle_ExposedTrustedObject,
    DirectHandle_FunctionTemplateInfo, DirectHandle_InstructionStream, DirectHandle_InterceptorInfo,
    DirectHandle_InternalizedString, DirectHandle_Map, DirectHandle_Object, DirectHandle_Script, DirectHandle_String_,
    Handle_Map, MapHandles,
};
use crate::src::maglev::hamt::HAMT_ValueNode_ptr_Range;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_ir::{Field, ValueNode};
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
use crate::src::objects::intl_objects::{
    Intl_CompactDisplay, Intl_MatcherOption, Intl_Notation, Intl_RoundingMode, Intl_RoundingPriority,
    Intl_TrailingZeroDisplay,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator_New_Type;
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
use crate::src::objects::js_date_time_format::{
    FormatMatcherOption, JSDateTimeFormat_DateTimeStyle, JSDateTimeFormat_HourCycle,
};
use crate::src::objects::js_display_names::{
    JSDisplayNames_Fallback, JSDisplayNames_LanguageDisplay, JSDisplayNames_Style, Type,
};
use crate::src::objects::js_duration_format::{
    JSDurationFormat_Display, JSDurationFormat_FieldStyle, JSDurationFormat_Style,
};
use crate::src::objects::js_list_format::{JSListFormat_Style, JSListFormat_Type};
use crate::src::objects::js_number_format::{CurrencyDisplay, CurrencySign, SignDisplay, UnitDisplay, UseGrouping};
use crate::src::objects::js_plural_rules::JSPluralRules_Type;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormat_Numeric, Style};
use crate::src::objects::js_segmenter::JSSegmenter_Granularity;
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_LastInputIndex, NfaInterpreter_u8_LastInputIndex,
};
use crate::src::regexp::regexp_ast::{CharacterRange, Tree};
use crate::src::strings::string_stream::StringStream_FmtElm;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_bool {
    pub __data_: *mut bool,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Type_fab96 {
    pub __data_: *const JSV8BreakIterator_New_Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_bool {
    pub __data_: *const bool,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i8 {
    pub __data_: *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_f64 {
    pub __data_: *const f64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_f32 {
    pub __data_: *const f32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i32 {
    pub __data_: *const i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_optional_Value {
    pub __data_: *const optional_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_string_view {
    pub __data_: *const string_view,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ArithmeticOverflow {
    pub __data_: *const temporal_rs_ArithmeticOverflow,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Disambiguation {
    pub __data_: *const temporal_rs_Disambiguation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DisplayCalendar {
    pub __data_: *const temporal_rs_DisplayCalendar,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DisplayOffset {
    pub __data_: *const temporal_rs_DisplayOffset,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DisplayTimeZone {
    pub __data_: *const temporal_rs_DisplayTimeZone,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_OffsetDisambiguation {
    pub __data_: *const temporal_rs_OffsetDisambiguation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_RoundingMode_86801 {
    pub __data_: *const temporal_rs_RoundingMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_TransitionDirection {
    pub __data_: *const temporal_rs_TransitionDirection,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u8 {
    pub __data_: *const u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u32 {
    pub __data_: *const u32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_usize {
    pub __data_: *const usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u16 {
    pub __data_: *const u16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CFunction {
    pub __data_: *const CFunction,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_UseCounterFeature {
    pub __data_: *const Isolate_UseCounterFeature,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Local_Context {
    pub __data_: *const Local_Context,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Local_String_ {
    pub __data_: *const Local_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Local_Value {
    pub __data_: *const Local_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_887b {
    pub __data_: *const DiscriminatedUnion_f0d8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CaseFirst {
    pub __data_: *const CaseFirst,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CurrencyDisplay {
    pub __data_: *const CurrencyDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CurrencySign {
    pub __data_: *const CurrencySign,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Sensitivity {
    pub __data_: *const Sensitivity,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_SignDisplay {
    pub __data_: *const SignDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Style_90ddf {
    pub __data_: *const Style,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Style_6c534 {
    pub __data_: *const crate::src::objects::js_number_format::Style,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Type_d6991 {
    pub __data_: *const Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_UnitDisplay {
    pub __data_: *const UnitDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Usage {
    pub __data_: *const Usage,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_UseGrouping {
    pub __data_: *const UseGrouping,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_AstRawString_ptr_c2b93 {
    pub __data_: *mut *const AstRawString,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_AstRawString_ptr_c6b1c {
    pub __data_: *const *const AstRawString,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DirectHandle_AccessorInfo {
    pub __data_: *const DirectHandle_AccessorInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ab9c {
    pub __data_: *const DirectHandle_ExposedTrustedObject,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_c866 {
    pub __data_: *const DirectHandle_FunctionTemplateInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_2ee4 {
    pub __data_: *const DirectHandle_InstructionStream,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_5f51 {
    pub __data_: *const DirectHandle_InterceptorInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DirectHandle_Map {
    pub __data_: *const DirectHandle_Map,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DirectHandle_Object {
    pub __data_: *const DirectHandle_Object,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DirectHandle_Script {
    pub __data_: *const DirectHandle_Script,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DirectHandle_String_ {
    pub __data_: *const DirectHandle_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FormatMatcherOption {
    pub __data_: *const FormatMatcherOption,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Handle_Map {
    pub __data_: *const Handle_Map,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CompactDisplay {
    pub __data_: *const Intl_CompactDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_MatcherOption {
    pub __data_: *const Intl_MatcherOption,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Notation {
    pub __data_: *const Intl_Notation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_RoundingMode_0e729 {
    pub __data_: *const Intl_RoundingMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_RoundingPriority {
    pub __data_: *const Intl_RoundingPriority,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_TrailingZeroDisplay {
    pub __data_: *const Intl_TrailingZeroDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_DateTimeStyle {
    pub __data_: *const JSDateTimeFormat_DateTimeStyle,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_HourCycle {
    pub __data_: *const JSDateTimeFormat_HourCycle,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Fallback {
    pub __data_: *const JSDisplayNames_Fallback,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_LanguageDisplay {
    pub __data_: *const JSDisplayNames_LanguageDisplay,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Style_c0c9a {
    pub __data_: *const JSDisplayNames_Style,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Display {
    pub __data_: *const JSDurationFormat_Display,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FieldStyle {
    pub __data_: *const JSDurationFormat_FieldStyle,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Style_714cc {
    pub __data_: *const JSDurationFormat_Style,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Style_b75b0 {
    pub __data_: *const JSListFormat_Style,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Type_3553e {
    pub __data_: *const JSListFormat_Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Type_cb53b {
    pub __data_: *const JSPluralRules_Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Numeric {
    pub __data_: *const JSRelativeTimeFormat_Numeric,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Granularity {
    pub __data_: *const JSSegmenter_Granularity,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_MachineType {
    pub __data_: *const MachineType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FmtElm {
    pub __data_: *const StringStream_FmtElm,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_LifetimePosition {
    pub __data_: *const LifetimePosition,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_LoopInfo {
    pub __data_: *const LoopInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_MapRef {
    pub __data_: *const MapRef,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_UseInterval {
    pub __data_: *const UseInterval,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Instr {
    pub __data_: *const FrameStateData_Instr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_MapMaskAndOr {
    pub __data_: *const MapMaskAndOr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_a8a6 {
    pub __data_: *const MaybeRegisterRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_OpIndex {
    pub __data_: *const OpIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_RegisterRepresentation {
    pub __data_: *const RegisterRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_6377f {
    pub __data_: *const SnapshotTable_bool_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_e7664 {
    pub __data_: *const SnapshotTable_const_ValueNode_ptr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_bdf5d {
    pub __data_: *const SnapshotTable_MapMaskAndOr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_bb8c1 {
    pub __data_: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_f18bf {
    pub __data_: *const SnapshotTable_OpIndex_VariableData_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_f416d {
    pub __data_: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_caab5 {
    pub __data_: *const SnapshotTable_8e6a_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_9bb75 {
    pub __data_: *const SnapshotTable_Type_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_73a51 {
    pub __data_: *const SnapshotTable_ValueNode_ptr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_2ee18 {
    pub __data_: *const FieldValuesTable_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_a8ff6 {
    pub __data_: *const SnapshotTable_ValueType_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_StoreObservability {
    pub __data_: *const StoreObservability,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Type_c2d33 {
    pub __data_: *const crate::src::compiler::turboshaft::types::Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_V_Any {
    pub __data_: *const V_Any,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Value_b04b2 {
    pub __data_: *const Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Field {
    pub __data_: *const Field,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CharacterRange {
    pub __data_: *const CharacterRange,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Instruction {
    pub __data_: *const Instruction,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_TrappingInstructionData {
    pub __data_: *const TrappingInstructionData,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Value_0da5d {
    pub __data_: *const crate::src::wasm::turboshaft_graph_interface::Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CanonicalValueType {
    pub __data_: *const CanonicalValueType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Value_b2848 {
    pub __data_: *const ConstantExpressionInterface_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ParallelRegisterMoveTuple {
    pub __data_: *const LiftoffAssembler_ParallelRegisterMoveTuple,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_LiftoffVarState {
    pub __data_: *const LiftoffVarState,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_CanonicalType {
    pub __data_: *const TypeCanonicalizer_CanonicalType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_48f6 {
    pub __data_: *const ValueBase_FullValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ValueBase_NoValidationTag {
    pub __data_: *const ValueBase_NoValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ValueKind {
    pub __data_: *const ValueKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ValueType {
    pub __data_: *const ValueType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_WasmCodeRange {
    pub __data_: *const WasmCodeRange,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_WellKnownImport {
    pub __data_: *const WellKnownImport,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i32 {
    pub __data_: *mut i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_pair_ValueNode_ptr_InputLocation {
    pub __data_: *mut pair_ValueNode_ptr_InputLocation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_string_view {
    pub __data_: *mut string_view,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u8 {
    pub __data_: *mut u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u32 {
    pub __data_: *mut u32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_usize {
    pub __data_: *mut usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u16 {
    pub __data_: *mut u16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_UseCounterFeature {
    pub __data_: *mut Isolate_UseCounterFeature,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Local_Value {
    pub __data_: *mut Local_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_MaybeLocal_Value {
    pub __data_: *mut MaybeLocal_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ScriptData {
    pub __data_: *mut StackTrace_ScriptData,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ScriptIdAndContext {
    pub __data_: *mut StackTrace_ScriptIdAndContext,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_467b {
    pub __data_: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Vector_InliningTree_ptr {
    pub __data_: *mut Vector_InliningTree_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_DirectHandle_InternalizedString {
    pub __data_: *mut DirectHandle_InternalizedString,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_DirectHandle_Map {
    pub __data_: *mut DirectHandle_Map,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_DirectHandle_Object {
    pub __data_: *mut DirectHandle_Object,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_DirectHandle_String_ {
    pub __data_: *mut DirectHandle_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Expression_ptr {
    pub __data_: *const *mut Expression,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Flag {
    pub __data_: *mut Flag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Handle_Map {
    pub __data_: *mut Handle_Map,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Label_ptr {
    pub __data_: *mut *mut Label,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Label_ptr {
    pub __data_: *const *mut Label,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_MachineType {
    pub __data_: *mut MachineType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ObjectLiteralProperty_ptr {
    pub __data_: *const *mut ObjectLiteralProperty,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_PreparseDataBuilder_ptr {
    pub __data_: *mut *mut PreparseDataBuilder,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_PreparseDataBuilder_ptr {
    pub __data_: *const *mut PreparseDataBuilder,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Statement_ptr {
    pub __data_: *const *mut Statement,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_VirtualMemory {
    pub __data_: *mut VirtualMemory,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmInliningPosition {
    pub __data_: *mut WasmInliningPosition,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_LifetimePosition {
    pub __data_: *mut LifetimePosition,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_LoopInfo {
    pub __data_: *mut LoopInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_MapRef {
    pub __data_: *mut MapRef,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Node_ptr {
    pub __data_: *mut *mut Node,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ObjectData_ptr {
    pub __data_: *mut *mut ObjectData,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_UsePosition_ptr {
    pub __data_: *mut *mut UsePosition,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Block_ptr {
    pub __data_: *mut *mut Block,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Block {
    pub __data_: *mut Block,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_EffectHandler {
    pub __data_: *mut EffectHandler,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Instr {
    pub __data_: *mut FrameStateData_Instr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_a674f {
    pub __data_: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_611b6 {
    pub __data_: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_4d23f {
    pub __data_: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_MaybeRegisterRepresentation {
    pub __data_: *mut MaybeRegisterRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_OpIndex {
    pub __data_: *mut OpIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_RegisterRepresentation {
    pub __data_: *mut RegisterRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_cbac6 {
    pub __data_: *mut SnapshotTable_bool_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_2e24b {
    pub __data_: *mut SnapshotTable_bool_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_92a96 {
    pub __data_: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_e3dd7 {
    pub __data_: *mut SnapshotTable_const_ValueNode_ptr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_524cf {
    pub __data_: *mut SnapshotTable_MapMaskAndOr_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_09cc1 {
    pub __data_: *mut SnapshotTable_MapMaskAndOr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_bf4df {
    pub __data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_25613 {
    pub __data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_8bfde {
    pub __data_: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_ed584 {
    pub __data_: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_65127 {
    pub __data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_30603 {
    pub __data_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_4e3fc {
    pub __data_: *mut SnapshotTable_8e6a_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_a76ea {
    pub __data_: *mut SnapshotTable_8e6a_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_04333 {
    pub __data_: *mut SnapshotTable_Type_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_81775 {
    pub __data_: *mut SnapshotTable_Type_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_d1b1c {
    pub __data_: *mut SnapshotTable_ValueNode_ptr_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_4d395 {
    pub __data_: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_06de9 {
    pub __data_: *mut FieldValuesTable_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_5da88 {
    pub __data_: *mut FieldValuesTable_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_a28c0 {
    pub __data_: *mut SnapshotTable_ValueType_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Snapshot_2565c {
    pub __data_: *mut SnapshotTable_ValueType_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Case {
    pub __data_: *mut SwitchOp_Case,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Type {
    pub __data_: *mut crate::src::compiler::turboshaft::types::Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_BigInt {
    pub __data_: *mut V_BigInt,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Boolean {
    pub __data_: *mut V_Boolean,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_HeapObject {
    pub __data_: *mut V_HeapObject,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_InternalizedString {
    pub __data_: *mut V_InternalizedString,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Map {
    pub __data_: *mut V_Map,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Object {
    pub __data_: *mut V_Object,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Smi {
    pub __data_: *mut V_Smi,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_String_ {
    pub __data_: *mut V_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_b3a8 {
    pub __data_: *mut V_4d42,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Union_HeapNumber_Undefined {
    pub __data_: *mut V_Union_HeapNumber_Undefined,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Union_Smi_HeapNumber_Undefined {
    pub __data_: *mut V_Union_Smi_HeapNumber_Undefined,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Number {
    pub __data_: *mut V_Number,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_WasmFuncRef {
    pub __data_: *mut V_WasmFuncRef,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Any {
    pub __data_: *mut V_Any,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Float64 {
    pub __data_: *mut V_Float64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Word32 {
    pub __data_: *mut V_Word32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_V_Word64 {
    pub __data_: *mut V_Word64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_6c445 {
    pub __data_: *mut ValueNumberingReducer_ee82_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_6e1ff {
    pub __data_: *mut ValueNumberingReducer_ed69_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_20f95 {
    pub __data_: *mut ValueNumberingReducer_d617_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_99cde {
    pub __data_: *mut ValueNumberingReducer_584f_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_292b3 {
    pub __data_: *mut ValueNumberingReducer_490a_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_8538d {
    pub __data_: *mut ValueNumberingReducer_60ea_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_c304d {
    pub __data_: *mut ValueNumberingReducer_22df_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_40701 {
    pub __data_: *mut ValueNumberingReducer_5969_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_2690a {
    pub __data_: *mut ValueNumberingReducer_d082_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_3412b {
    pub __data_: *mut ValueNumberingReducer_6aca_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_d6a6e {
    pub __data_: *mut ValueNumberingReducer_dc90_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_c25dd {
    pub __data_: *mut ValueNumberingReducer_6f0a_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_2bb64 {
    pub __data_: *mut ValueNumberingReducer_eec5_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_7ec11 {
    pub __data_: *mut ValueNumberingReducer_8925_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_01e6b {
    pub __data_: *mut ValueNumberingReducer_5545_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_36977 {
    pub __data_: *mut ValueNumberingReducer_5f26_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_13f87 {
    pub __data_: *mut ValueNumberingReducer_0d5c_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_c88a3 {
    pub __data_: *mut ValueNumberingReducer_0cb1_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_ace6a {
    pub __data_: *mut ValueNumberingReducer_40e2_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Value_3240a {
    pub __data_: *mut Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ContextScopeInfo {
    pub __data_: *mut ContextScopeInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_HAMT_ValueNode_ptr_Range {
    pub __data_: *mut HAMT_ValueNode_ptr_Range,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_BlockState {
    pub __data_: *mut NodeRanges_BlockState,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ValueNode_ptr {
    pub __data_: *mut *mut ValueNode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ValueNode_ptr {
    pub __data_: *const *mut ValueNode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LastInputIndex_c837c {
    pub __data_: *mut NfaInterpreter_u8_LastInputIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LastInputIndex_22c5e {
    pub __data_: *mut NfaInterpreter_u16_LastInputIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_CharacterRange {
    pub __data_: *mut CharacterRange,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Instruction {
    pub __data_: *mut Instruction,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Tree_ptr {
    pub __data_: *mut *mut Tree,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Tree_ptr {
    pub __data_: *const *mut Tree,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_TrappingInstructionData {
    pub __data_: *mut TrappingInstructionData,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Value_e75bb {
    pub __data_: *mut crate::src::wasm::turboshaft_graph_interface::Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_CallSiteFeedback {
    pub __data_: *mut CallSiteFeedback,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_CatchCase_c9cf0 {
    pub __data_: *mut CatchCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Value_a8f94 {
    pub __data_: *mut ConstantExpressionInterface_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Value_96650 {
    pub __data_: *mut DebugSideTable_Entry_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_HandlerCase {
    pub __data_: *mut HandlerCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_InliningTree_ptr {
    pub __data_: *mut *mut InliningTree,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_LiftoffVarState {
    pub __data_: *mut LiftoffVarState,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_CanonicalType {
    pub __data_: *mut TypeCanonicalizer_CanonicalType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_UnpublishedWasmCode {
    pub __data_: *mut UnpublishedWasmCode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ValueBase_FullValidationTag {
    pub __data_: *mut ValueBase_FullValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ValueBase_NoValidationTag {
    pub __data_: *mut ValueBase_NoValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_ValueType {
    pub __data_: *mut ValueType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmCode_ptr {
    pub __data_: *mut *mut WasmCode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_WasmCode_ptr {
    pub __data_: *const *mut WasmCode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmCompilationResult {
    pub __data_: *mut WasmCompilationResult,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmCompilationUnit {
    pub __data_: *mut WasmCompilationUnit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmDeoptEntry {
    pub __data_: *mut WasmDeoptEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WasmValue {
    pub __data_: *mut WasmValue,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_WellKnownImport {
    pub __data_: *mut WellKnownImport,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_CatchCase_9162d {
    pub __data_: *mut BodyGen_CatchCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_member {
    pub __data_: *const rt::MemberFn,
    pub __size_: usize,
}

impl span_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<bool>(), __size_: 0 } }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<i32>(), __size_: 0 } }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<u8>(), __size_: 0 } }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<u16>(), __size_: 0 } }
}

impl span_const_CFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<CFunction>(), __size_: 0 } }
}

impl span_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<DirectHandle_Object>(), __size_: 0 } }
}

impl span_const_FmtElm {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<StringStream_FmtElm>(), __size_: 0 } }
}

impl span_const_LoopInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<LoopInfo>(), __size_: 0 } }
}

impl span_a8a6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<MaybeRegisterRepresentation>(), __size_: 0 } }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<OpIndex>(), __size_: 0 } }
}

impl span_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<RegisterRepresentation>(), __size_: 0 } }
}

impl span_const_CanonicalValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<CanonicalValueType>(), __size_: 0 } }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<ValueType>(), __size_: 0 } }
}

impl span_const_WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<WasmCodeRange>(), __size_: 0 } }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<i32>(), __size_: 0 } }
}

impl span_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __data_: std::ptr::null_mut::<pair_ValueNode_ptr_InputLocation>(), __size_: 0 }
    }
}

impl span_string_view {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<string_view>(), __size_: 0 } }
}

impl span_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<u8>(), __size_: 0 } }
}

impl span_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<Vector_InliningTree_ptr>(), __size_: 0 } }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<DirectHandle_Object>(), __size_: 0 } }
}

impl span_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<*mut PreparseDataBuilder>(), __size_: 0 } }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<*mut UsePosition>(), __size_: 0 } }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<*mut Block>(), __size_: 0 } }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<EffectHandler>(), __size_: 0 } }
}

impl __Cr_span_Entry_a674f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __data_: std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7>(),
            __size_: 0,
        }
    }
}

impl __Cr_span_Entry_611b6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __data_: std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1>(),
            __size_: 0,
        }
    }
}

impl __Cr_span_Entry_4d23f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __data_: std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924>(),
            __size_: 0,
        }
    }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<OpIndex>(), __size_: 0 } }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<*mut ValueNode>(), __size_: 0 } }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<*mut ValueNode>(), __size_: 0 } }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<CatchCase>(), __size_: 0 } }
}

impl span_InliningTree_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<*mut InliningTree>(), __size_: 0 } }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<ValueType>(), __size_: 0 } }
}

impl span_WasmCompilationUnit {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<WasmCompilationUnit>(), __size_: 0 } }
}

impl span_bool {
    #[inline]
    pub unsafe fn new_bool_ptr(__first: *mut bool, __count: usize) -> Self {
        let this = Self { __data_: to_address_bool(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_bool(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_i8_ptr(__first: *mut i8, __count: usize) -> Self {
        let this = Self { __data_: to_address_i8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_i8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_bool {
    #[inline]
    pub unsafe fn new_const_bool_ptr(__first: *const bool, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_bool(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_bool(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new_const_i8_ptr(__first: *const i8, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_i8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_i8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn new_const_f64_ptr(__first: *const f64, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_f64(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_f64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn new_const_f32_ptr(__first: *const f32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_f32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_f32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_const_i32_ptr(__first: *const i32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_i32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_i32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new_const_u8_ptr(__first: *const u8, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_u8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_u8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_u8_ptr(__first: *mut u8, __count: usize) -> Self {
        let this = Self { __data_: to_address_u8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_u8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn new_const_u32_ptr(__first: *const u32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_u32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_u32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn new_const_usize_ptr(__first: *const usize, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_usize(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_usize(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_const_u16_ptr(__first: *const u16, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_u16(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_u16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_CFunction {
    #[inline]
    pub unsafe fn new_const_CFunction_ptr(__first: *const CFunction, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_CFunction(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_CFunction(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_UseCounterFeature {
    #[inline]
    pub unsafe fn new_const_UseCounterFeature_ptr(__first: *const Isolate_UseCounterFeature, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_UseCounterFeature(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_UseCounterFeature(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_887b {
    #[inline]
    pub unsafe fn new_6760(__first: *const DiscriminatedUnion_f0d8, __count: usize) -> Self {
        let this = Self { __data_: to_address_0ee5(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_0ee5(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_AstRawString_ptr_c2b93 {
    #[inline]
    pub unsafe fn new_AstRawString_ptr_ptr(__first: *mut *const AstRawString, __count: usize) -> Self {
        let this = Self {
            __data_: __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_56ad3(__first),
            __size_: __count,
        };
        rt::check!(__count == 0 || !__Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_56ad3(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_AstRawString_ptr_c6b1c {
    #[inline]
    pub unsafe fn new_const_AstRawString_ptr_ptr(__first: *const *const AstRawString, __count: usize) -> Self {
        let this = Self {
            __data_: __Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_e25f2(__first),
            __size_: __count,
        };
        rt::check!(__count == 0 || !__Cr_to_address_const_AstRawString_ptr_AstRawString_ptr_ptr_183_e25f2(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn new_ae6f(__first: *const DirectHandle_AccessorInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_DirectHandle_AccessorInfo(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_DirectHandle_AccessorInfo(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ab9c {
    #[inline]
    pub unsafe fn new_20df(__first: *const DirectHandle_ExposedTrustedObject, __count: usize) -> Self {
        let this = Self { __data_: to_address_11ff(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_11ff(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_c866 {
    #[inline]
    pub unsafe fn new_80fa(__first: *const DirectHandle_FunctionTemplateInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_478a(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_478a(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_2ee4 {
    #[inline]
    pub unsafe fn new_b108(__first: *const DirectHandle_InstructionStream, __count: usize) -> Self {
        let this = Self { __data_: to_address_b02c(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_b02c(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_5f51 {
    #[inline]
    pub unsafe fn new_9621(__first: *const DirectHandle_InterceptorInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_cf52(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_cf52(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_DirectHandle_Map {
    #[inline]
    pub unsafe fn new_const_DirectHandle_Map_ptr(__first: *const DirectHandle_Map, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_DirectHandle_Map(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_DirectHandle_Map(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn new_const_DirectHandle_Object_ptr(__first: *const DirectHandle_Object, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_DirectHandle_Object(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_DirectHandle_Object(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn new_const_DirectHandle_Script_ptr(__first: *const DirectHandle_Script, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_DirectHandle_Script(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_DirectHandle_Script(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn new_const_DirectHandle_String__ptr(__first: *const DirectHandle_String_, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_DirectHandle_String_(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_DirectHandle_String_(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Handle_Map {
    #[inline]
    pub unsafe fn new_const_Handle_Map_ptr(__first: *const Handle_Map, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Handle_Map(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Handle_Map(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_MachineType {
    #[inline]
    pub unsafe fn new_const_MachineType_ptr(__first: *const MachineType, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_MachineType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_MachineType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_LoopInfo {
    #[inline]
    pub unsafe fn new_const_LoopInfo_ptr(__first: *const LoopInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_LoopInfo(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_LoopInfo(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_MapRef {
    #[inline]
    pub unsafe fn new_const_MapRef_ptr(__first: *const MapRef, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_MapRef(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_MapRef(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn new_const_UseInterval_ptr(__first: *const UseInterval, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_UseInterval(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_UseInterval(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn new_const_Instr_ptr(__first: *const FrameStateData_Instr, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Instr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Instr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn new_const_MapMaskAndOr_ptr(__first: *const MapMaskAndOr, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_MapMaskAndOr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_MapMaskAndOr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_a8a6 {
    #[inline]
    pub unsafe fn new_cee6(__first: *const MaybeRegisterRepresentation, __count: usize) -> Self {
        let this = Self { __data_: to_address_e198(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_e198(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn new_const_OpIndex_ptr(__first: *const OpIndex, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_OpIndex(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_OpIndex(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn new_const_RegisterRepresentation_ptr(__first: *const RegisterRepresentation, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_RegisterRepresentation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_RegisterRepresentation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_bool_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_4697a(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_4697a(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(
        __first: *const SnapshotTable_const_ValueNode_ptr_Snapshot,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_734ee(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_734ee(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_MapMaskAndOr_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_62b81(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_62b81(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(
        __first: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_14610(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_14610(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(
        __first: *const SnapshotTable_OpIndex_VariableData_Snapshot,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_27f3e(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_27f3e(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(
        __first: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d8a92(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_d8a92(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_8e6a_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_3d052(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_3d052(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_Type_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_e43d5(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_e43d5(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_ValueNode_ptr_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_26eba(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_26eba(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const FieldValuesTable_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_87bbf(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_87bbf(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_ValueType_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_72798(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_72798(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_StoreObservability {
    #[inline]
    pub unsafe fn new_const_StoreObservability_ptr(__first: *const StoreObservability, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_StoreObservability(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_StoreObservability(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Type_c2d33 {
    #[inline]
    pub unsafe fn new_const_Type_ptr(
        __first: *const crate::src::compiler::turboshaft::types::Type,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: to_address_const_Type(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Type(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_V_Any {
    #[inline]
    pub unsafe fn new_const_V_Any_ptr(__first: *const V_Any, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_V_Any(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_V_Any(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Value_b04b2 {
    #[inline]
    pub unsafe fn new_const_Value_ptr(__first: *const Value, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Value_Value_ptr_183_195eb(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Value_Value_ptr_183_195eb(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_CharacterRange {
    #[inline]
    pub unsafe fn new_const_CharacterRange_ptr(__first: *const CharacterRange, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_CharacterRange(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_CharacterRange(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Instruction {
    #[inline]
    pub unsafe fn new_const_Instruction_ptr(__first: *const Instruction, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Instruction(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Instruction(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn new_ab3c(__first: *const TrappingInstructionData, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_TrappingInstructionData(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_TrappingInstructionData(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn new_const_Value_ptr(
        __first: *const crate::src::wasm::turboshaft_graph_interface::Value,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Value_Value_ptr_183_870e4(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Value_Value_ptr_183_870e4(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_CanonicalValueType {
    #[inline]
    pub unsafe fn new_const_CanonicalValueType_ptr(__first: *const CanonicalValueType, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_CanonicalValueType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_CanonicalValueType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_LiftoffVarState {
    #[inline]
    pub unsafe fn new_const_LiftoffVarState_ptr(__first: *const LiftoffVarState, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_LiftoffVarState(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_LiftoffVarState(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_CanonicalType {
    #[inline]
    pub unsafe fn new_const_CanonicalType_ptr(__first: *const TypeCanonicalizer_CanonicalType, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_CanonicalType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_CanonicalType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_48f6 {
    #[inline]
    pub unsafe fn new_4494(__first: *const ValueBase_FullValidationTag, __count: usize) -> Self {
        let this = Self { __data_: to_address_c1dd(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_c1dd(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn new_6f32(__first: *const ValueBase_NoValidationTag, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_ValueBase_NoValidationTag(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_ValueBase_NoValidationTag(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_ValueKind {
    #[inline]
    pub unsafe fn new_const_ValueKind_ptr(__first: *const ValueKind, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_ValueKind(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_ValueKind(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn new_const_ValueType_ptr(__first: *const ValueType, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_ValueType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_ValueType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_WasmCodeRange {
    #[inline]
    pub unsafe fn new_const_WasmCodeRange_ptr(__first: *const WasmCodeRange, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_WasmCodeRange(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_WasmCodeRange(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_WellKnownImport {
    #[inline]
    pub unsafe fn new_const_WellKnownImport_ptr(__first: *const WellKnownImport, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_WellKnownImport(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_WellKnownImport(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new_i32_ptr(__first: *mut i32, __count: usize) -> Self {
        let this = Self { __data_: to_address_i32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_i32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn new_ab05(__first: *mut pair_ValueNode_ptr_InputLocation, __count: usize) -> Self {
        let this = Self { __data_: to_address_pair_ValueNode_ptr_InputLocation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_pair_ValueNode_ptr_InputLocation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn new_u8_ptr(__first: *mut u8, __count: usize) -> Self {
        let this = Self { __data_: to_address_u8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_u8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u32 {
    #[inline]
    pub unsafe fn new_u32_ptr(__first: *mut u32, __count: usize) -> Self {
        let this = Self { __data_: to_address_u32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_u32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_usize {
    #[inline]
    pub unsafe fn new_usize_ptr(__first: *mut usize, __count: usize) -> Self {
        let this = Self { __data_: to_address_usize(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_usize(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u16 {
    #[inline]
    pub unsafe fn new_u16_ptr(__first: *mut u16, __count: usize) -> Self {
        let this = Self { __data_: to_address_u16(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_u16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_UseCounterFeature {
    #[inline]
    pub unsafe fn new_UseCounterFeature_ptr(__first: *mut Isolate_UseCounterFeature, __count: usize) -> Self {
        let this = Self { __data_: to_address_UseCounterFeature(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_UseCounterFeature(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value_ptr(__first: *mut Local_Value, __count: usize) -> Self {
        let this = Self { __data_: to_address_Local_Value(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Local_Value(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ScriptData {
    #[inline]
    pub unsafe fn new_ScriptData_ptr(__first: *mut StackTrace_ScriptData, __count: usize) -> Self {
        let this = Self { __data_: to_address_ScriptData(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ScriptData(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ScriptIdAndContext {
    #[inline]
    pub unsafe fn new_ScriptIdAndContext_ptr(__first: *mut StackTrace_ScriptIdAndContext, __count: usize) -> Self {
        let this = Self { __data_: to_address_ScriptIdAndContext(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ScriptIdAndContext(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_467b {
    #[inline]
    pub unsafe fn new_df2a(__first: *mut ThreadedListBase_LessEqualConstraint_EmptyBase, __count: usize) -> Self {
        let this = Self { __data_: to_address_8012(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_8012(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn new_Vector_InliningTree_ptr_ptr(__first: *mut Vector_InliningTree_ptr, __count: usize) -> Self {
        let this = Self { __data_: to_address_Vector_InliningTree_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Vector_InliningTree_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn new_a974(__first: *mut DirectHandle_InternalizedString, __count: usize) -> Self {
        let this = Self { __data_: to_address_DirectHandle_InternalizedString(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_DirectHandle_InternalizedString(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn new_DirectHandle_Map_ptr(__first: *mut DirectHandle_Map, __count: usize) -> Self {
        let this = Self { __data_: to_address_DirectHandle_Map(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_DirectHandle_Map(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn new_DirectHandle_Object_ptr(__first: *mut DirectHandle_Object, __count: usize) -> Self {
        let this = Self { __data_: to_address_DirectHandle_Object(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_DirectHandle_Object(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_DirectHandle_String_ {
    #[inline]
    pub unsafe fn new_DirectHandle_String__ptr(__first: *mut DirectHandle_String_, __count: usize) -> Self {
        let this = Self { __data_: to_address_DirectHandle_String_(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_DirectHandle_String_(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Expression_ptr {
    #[inline]
    pub unsafe fn new_const_Expression_ptr_ptr(__first: *const *mut Expression, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Expression_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Expression_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Flag {
    #[inline]
    pub unsafe fn new_Flag_ptr(__first: *mut Flag, __count: usize) -> Self {
        let this = Self { __data_: to_address_Flag(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Flag(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Handle_Map {
    #[inline]
    pub unsafe fn new_Handle_Map_ptr(__first: *mut Handle_Map, __count: usize) -> Self {
        let this = Self { __data_: to_address_Handle_Map(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Handle_Map(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Label_ptr {
    #[inline]
    pub unsafe fn new_Label_ptr_ptr(__first: *mut *mut Label, __count: usize) -> Self {
        let this = Self { __data_: to_address_Label_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Label_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Label_ptr {
    #[inline]
    pub unsafe fn new_const_Label_ptr_ptr(__first: *const *mut Label, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Label_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Label_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_MachineType {
    #[inline]
    pub unsafe fn new_MachineType_ptr(__first: *mut MachineType, __count: usize) -> Self {
        let this = Self { __data_: to_address_MachineType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_MachineType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn new_e438(__first: *const *mut ObjectLiteralProperty, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_ObjectLiteralProperty_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_ObjectLiteralProperty_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new_PreparseDataBuilder_ptr_ptr(__first: *mut *mut PreparseDataBuilder, __count: usize) -> Self {
        let this = Self { __data_: to_address_PreparseDataBuilder_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_PreparseDataBuilder_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn new_59ff(__first: *const *mut PreparseDataBuilder, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_PreparseDataBuilder_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_PreparseDataBuilder_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Statement_ptr {
    #[inline]
    pub unsafe fn new_const_Statement_ptr_ptr(__first: *const *mut Statement, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Statement_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Statement_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_VirtualMemory {
    #[inline]
    pub unsafe fn new_VirtualMemory_ptr(__first: *mut VirtualMemory, __count: usize) -> Self {
        let this = Self { __data_: to_address_VirtualMemory(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_VirtualMemory(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmInliningPosition {
    #[inline]
    pub unsafe fn new_WasmInliningPosition_ptr(__first: *mut WasmInliningPosition, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmInliningPosition(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmInliningPosition(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_LoopInfo {
    #[inline]
    pub unsafe fn new_LoopInfo_ptr(__first: *mut LoopInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_LoopInfo(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_LoopInfo(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_MapRef {
    #[inline]
    pub unsafe fn new_MapRef_ptr(__first: *mut MapRef, __count: usize) -> Self {
        let this = Self { __data_: to_address_MapRef(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_MapRef(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Node_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr(__first: *mut *mut Node, __count: usize) -> Self {
        let this = Self { __data_: to_address_Node_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Node_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ObjectData_ptr {
    #[inline]
    pub unsafe fn new_ObjectData_ptr_ptr(__first: *mut *mut ObjectData, __count: usize) -> Self {
        let this = Self { __data_: to_address_ObjectData_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ObjectData_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn new_UsePosition_ptr_ptr(__first: *mut *mut UsePosition, __count: usize) -> Self {
        let this = Self { __data_: to_address_UsePosition_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_UsePosition_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn new_Block_ptr_ptr(__first: *mut *mut Block, __count: usize) -> Self {
        let this = Self { __data_: to_address_Block_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Block_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Block {
    #[inline]
    pub unsafe fn new_Block_ptr(__first: *mut Block, __count: usize) -> Self {
        let this = Self { __data_: to_address_Block(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Block(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn new_EffectHandler_ptr(__first: *mut EffectHandler, __count: usize) -> Self {
        let this = Self { __data_: to_address_EffectHandler(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_EffectHandler(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Instr {
    #[inline]
    pub unsafe fn new_Instr_ptr(__first: *mut FrameStateData_Instr, __count: usize) -> Self {
        let this = Self { __data_: to_address_Instr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Instr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_a674f {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_1c053(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_1c053(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_611b6 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_35bc6(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_35bc6(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_4d23f {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_d4835(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_d4835(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn new_MaybeRegisterRepresentation_ptr(
        __first: *mut MaybeRegisterRepresentation,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: to_address_MaybeRegisterRepresentation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_MaybeRegisterRepresentation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ptr(__first: *mut OpIndex, __count: usize) -> Self {
        let this = Self { __data_: to_address_OpIndex(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_OpIndex(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_RegisterRepresentation {
    #[inline]
    pub unsafe fn new_RegisterRepresentation_ptr(__first: *mut RegisterRepresentation, __count: usize) -> Self {
        let this = Self { __data_: to_address_RegisterRepresentation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_RegisterRepresentation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_cbac6 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_bool_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_8304b(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_8304b(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_2e24b {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_bool_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_f0c2d(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_f0c2d(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_92a96 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_const_ValueNode_ptr_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_3c8c5(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_3c8c5(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_e3dd7 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_const_ValueNode_ptr_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_1278b(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_1278b(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_524cf {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_MapMaskAndOr_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_b053e(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_b053e(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_09cc1 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_MapMaskAndOr_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_25c0d(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_25c0d(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_bf4df {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(
        __first: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_c4736(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_c4736(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_25613 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(
        __first: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_14c0c(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_14c0c(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_8bfde {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_OpIndex_VariableData_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_0133e(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_0133e(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_ed584 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_OpIndex_VariableData_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_b592a(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_b592a(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_65127 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(
        __first: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_c806e(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_c806e(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_30603 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(
        __first: *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_6acb8(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_6acb8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_4e3fc {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_8e6a_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_cb236(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_cb236(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_a76ea {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_8e6a_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_7b176(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_7b176(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_04333 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_Type_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_08e7f(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_08e7f(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_81775 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_Type_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_55a13(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_55a13(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_d1b1c {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_ValueNode_ptr_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_5efa0(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_5efa0(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_4d395 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_ValueNode_ptr_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_e786c(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_e786c(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_06de9 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut FieldValuesTable_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_e9de3(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_e9de3(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_5da88 {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut FieldValuesTable_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_f9423(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_f9423(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_a28c0 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_ValueType_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_53583(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_53583(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Snapshot_2565c {
    #[inline]
    pub unsafe fn new_Snapshot_ptr(__first: *mut SnapshotTable_ValueType_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Snapshot_Snapshot_ptr_183_07158(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Snapshot_Snapshot_ptr_183_07158(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Case {
    #[inline]
    pub unsafe fn new_Case_ptr(__first: *mut SwitchOp_Case, __count: usize) -> Self {
        let this = Self { __data_: to_address_Case(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Case(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Type {
    #[inline]
    pub unsafe fn new_Type_ptr(__first: *mut crate::src::compiler::turboshaft::types::Type, __count: usize) -> Self {
        let this = Self { __data_: to_address_Type(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Type(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_BigInt {
    #[inline]
    pub unsafe fn new_V_BigInt_ptr(__first: *mut V_BigInt, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_BigInt(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_BigInt(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Boolean {
    #[inline]
    pub unsafe fn new_V_Boolean_ptr(__first: *mut V_Boolean, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Boolean(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Boolean(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_HeapObject {
    #[inline]
    pub unsafe fn new_V_HeapObject_ptr(__first: *mut V_HeapObject, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_HeapObject(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_HeapObject(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_InternalizedString {
    #[inline]
    pub unsafe fn new_V_InternalizedString_ptr(__first: *mut V_InternalizedString, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_InternalizedString(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_InternalizedString(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Map {
    #[inline]
    pub unsafe fn new_V_Map_ptr(__first: *mut V_Map, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Map(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Map(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Object {
    #[inline]
    pub unsafe fn new_V_Object_ptr(__first: *mut V_Object, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Object(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Object(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Smi {
    #[inline]
    pub unsafe fn new_V_Smi_ptr(__first: *mut V_Smi, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Smi(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Smi(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_String_ {
    #[inline]
    pub unsafe fn new_V_String__ptr(__first: *mut V_String_, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_String_(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_String_(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_b3a8 {
    #[inline]
    pub unsafe fn new_8b03(__first: *mut V_4d42, __count: usize) -> Self {
        let this = Self { __data_: to_address_3bde(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_3bde(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_V_Union_HeapNumber_Undefined_ptr(
        __first: *mut V_Union_HeapNumber_Undefined,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: to_address_V_Union_HeapNumber_Undefined(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Union_HeapNumber_Undefined(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn new_3de8(__first: *mut V_Union_Smi_HeapNumber_Undefined, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Union_Smi_HeapNumber_Undefined(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Union_Smi_HeapNumber_Undefined(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Number {
    #[inline]
    pub unsafe fn new_V_Number_ptr(__first: *mut V_Number, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Number(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Number(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_WasmFuncRef {
    #[inline]
    pub unsafe fn new_V_WasmFuncRef_ptr(__first: *mut V_WasmFuncRef, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_WasmFuncRef(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_WasmFuncRef(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Any {
    #[inline]
    pub unsafe fn new_V_Any_ptr(__first: *mut V_Any, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Any(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Any(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Float64 {
    #[inline]
    pub unsafe fn new_V_Float64_ptr(__first: *mut V_Float64, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Float64(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Float64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Word32 {
    #[inline]
    pub unsafe fn new_V_Word32_ptr(__first: *mut V_Word32, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Word32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Word32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_V_Word64 {
    #[inline]
    pub unsafe fn new_V_Word64_ptr(__first: *mut V_Word64, __count: usize) -> Self {
        let this = Self { __data_: to_address_V_Word64(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_V_Word64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_6c445 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_ee82_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_8d321(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_8d321(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_6e1ff {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_ed69_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_3066a(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_3066a(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_20f95 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_d617_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_53399(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_53399(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_99cde {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_584f_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_0f839(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_0f839(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_292b3 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_490a_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_fb4ac(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_fb4ac(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_8538d {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_60ea_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_dbbd9(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_dbbd9(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_c304d {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_22df_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_ed610(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_ed610(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_40701 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_5969_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_d6b68(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_d6b68(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_2690a {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_d082_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_6cb2f(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_6cb2f(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_3412b {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_6aca_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_06c20(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_06c20(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_d6a6e {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_dc90_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_dbe26(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_dbe26(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_c25dd {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_6f0a_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_0e4b1(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_0e4b1(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_2bb64 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_eec5_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_19696(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_19696(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_7ec11 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_8925_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_7d6e2(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_7d6e2(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_01e6b {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_5545_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_d7c4f(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_d7c4f(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_36977 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_5f26_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_50ece(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_50ece(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_13f87 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_0d5c_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_ed7b9(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_ed7b9(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_c88a3 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_0cb1_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_e12e4(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_e12e4(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_ace6a {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_40e2_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_fbf29(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_fbf29(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Value_3240a {
    #[inline]
    pub unsafe fn new_Value_ptr(__first: *mut Value, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Value_Value_ptr_183_1ba11(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Value_Value_ptr_183_1ba11(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ContextScopeInfo {
    #[inline]
    pub unsafe fn new_ContextScopeInfo_ptr(__first: *mut ContextScopeInfo, __count: usize) -> Self {
        let this = Self { __data_: to_address_ContextScopeInfo(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ContextScopeInfo(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_HAMT_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn new_HAMT_ValueNode_ptr_Range_ptr(__first: *mut HAMT_ValueNode_ptr_Range, __count: usize) -> Self {
        let this = Self { __data_: to_address_HAMT_ValueNode_ptr_Range(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_HAMT_ValueNode_ptr_Range(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_BlockState {
    #[inline]
    pub unsafe fn new_BlockState_ptr(__first: *mut NodeRanges_BlockState, __count: usize) -> Self {
        let this = Self { __data_: to_address_BlockState(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_BlockState(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_ValueNode_ptr_ptr(__first: *mut *mut ValueNode, __count: usize) -> Self {
        let this = Self { __data_: to_address_ValueNode_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ValueNode_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_const_ValueNode_ptr_ptr(__first: *const *mut ValueNode, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_ValueNode_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_ValueNode_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LastInputIndex_c837c {
    #[inline]
    pub unsafe fn new_LastInputIndex_ptr(__first: *mut NfaInterpreter_u8_LastInputIndex, __count: usize) -> Self {
        let this =
            Self { __data_: __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_eb6b2(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_eb6b2(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LastInputIndex_22c5e {
    #[inline]
    pub unsafe fn new_LastInputIndex_ptr(__first: *mut NfaInterpreter_u16_LastInputIndex, __count: usize) -> Self {
        let this =
            Self { __data_: __Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_c0ec3(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LastInputIndex_LastInputIndex_ptr_183_c0ec3(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_CharacterRange {
    #[inline]
    pub unsafe fn new_CharacterRange_ptr(__first: *mut CharacterRange, __count: usize) -> Self {
        let this = Self { __data_: to_address_CharacterRange(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_CharacterRange(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Instruction {
    #[inline]
    pub unsafe fn new_Instruction_ptr(__first: *mut Instruction, __count: usize) -> Self {
        let this = Self { __data_: to_address_Instruction(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Instruction(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Tree_ptr {
    #[inline]
    pub unsafe fn new_Tree_ptr_ptr(__first: *mut *mut Tree, __count: usize) -> Self {
        let this = Self { __data_: to_address_Tree_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Tree_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Tree_ptr {
    #[inline]
    pub unsafe fn new_const_Tree_ptr_ptr(__first: *const *mut Tree, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Tree_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Tree_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_TrappingInstructionData {
    #[inline]
    pub unsafe fn new_TrappingInstructionData_ptr(__first: *mut TrappingInstructionData, __count: usize) -> Self {
        let this = Self { __data_: to_address_TrappingInstructionData(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_TrappingInstructionData(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn new_Value_ptr(
        __first: *mut crate::src::wasm::turboshaft_graph_interface::Value,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Value_Value_ptr_183_f8cf0(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Value_Value_ptr_183_f8cf0(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_CallSiteFeedback {
    #[inline]
    pub unsafe fn new_CallSiteFeedback_ptr(__first: *mut CallSiteFeedback, __count: usize) -> Self {
        let this = Self { __data_: to_address_CallSiteFeedback(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_CallSiteFeedback(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn new_CatchCase_ptr(__first: *mut CatchCase, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_CatchCase_CatchCase_ptr_183_ed6ca(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_CatchCase_CatchCase_ptr_183_ed6ca(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Value_a8f94 {
    #[inline]
    pub unsafe fn new_Value_ptr(__first: *mut ConstantExpressionInterface_Value, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Value_Value_ptr_183_69ab0(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Value_Value_ptr_183_69ab0(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Value_96650 {
    #[inline]
    pub unsafe fn new_Value_ptr(__first: *mut DebugSideTable_Entry_Value, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Value_Value_ptr_183_00bb2(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Value_Value_ptr_183_00bb2(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_HandlerCase {
    #[inline]
    pub unsafe fn new_HandlerCase_ptr(__first: *mut HandlerCase, __count: usize) -> Self {
        let this = Self { __data_: to_address_HandlerCase(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_HandlerCase(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_InliningTree_ptr {
    #[inline]
    pub unsafe fn new_InliningTree_ptr_ptr(__first: *mut *mut InliningTree, __count: usize) -> Self {
        let this = Self { __data_: to_address_InliningTree_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_InliningTree_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_LiftoffVarState {
    #[inline]
    pub unsafe fn new_LiftoffVarState_ptr(__first: *mut LiftoffVarState, __count: usize) -> Self {
        let this = Self { __data_: to_address_LiftoffVarState(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_LiftoffVarState(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_CanonicalType {
    #[inline]
    pub unsafe fn new_CanonicalType_ptr(__first: *mut TypeCanonicalizer_CanonicalType, __count: usize) -> Self {
        let this = Self { __data_: to_address_CanonicalType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_CanonicalType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn new_UnpublishedWasmCode_ptr(__first: *mut UnpublishedWasmCode, __count: usize) -> Self {
        let this = Self { __data_: to_address_UnpublishedWasmCode(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_UnpublishedWasmCode(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ValueBase_FullValidationTag {
    #[inline]
    pub unsafe fn new_ValueBase_FullValidationTag_ptr(
        __first: *mut ValueBase_FullValidationTag,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: to_address_ValueBase_FullValidationTag(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ValueBase_FullValidationTag(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn new_ValueBase_NoValidationTag_ptr(__first: *mut ValueBase_NoValidationTag, __count: usize) -> Self {
        let this = Self { __data_: to_address_ValueBase_NoValidationTag(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ValueBase_NoValidationTag(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn new_ValueType_ptr(__first: *mut ValueType, __count: usize) -> Self {
        let this = Self { __data_: to_address_ValueType(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_ValueType(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmCode_ptr {
    #[inline]
    pub unsafe fn new_WasmCode_ptr_ptr(__first: *mut *mut WasmCode, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmCode_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmCode_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn new_const_WasmCode_ptr_ptr(__first: *const *mut WasmCode, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_WasmCode_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_WasmCode_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmCompilationResult {
    #[inline]
    pub unsafe fn new_WasmCompilationResult_ptr(__first: *mut WasmCompilationResult, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmCompilationResult(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmCompilationResult(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmCompilationUnit {
    #[inline]
    pub unsafe fn new_WasmCompilationUnit_ptr(__first: *mut WasmCompilationUnit, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmCompilationUnit(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmCompilationUnit(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmDeoptEntry {
    #[inline]
    pub unsafe fn new_WasmDeoptEntry_ptr(__first: *mut WasmDeoptEntry, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmDeoptEntry(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmDeoptEntry(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WasmValue {
    #[inline]
    pub unsafe fn new_WasmValue_ptr(__first: *mut WasmValue, __count: usize) -> Self {
        let this = Self { __data_: to_address_WasmValue(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WasmValue(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_WellKnownImport {
    #[inline]
    pub unsafe fn new_WellKnownImport_ptr(__first: *mut WellKnownImport, __count: usize) -> Self {
        let this = Self { __data_: to_address_WellKnownImport(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_WellKnownImport(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_CatchCase_9162d {
    #[inline]
    pub unsafe fn new_CatchCase_ptr(__first: *mut BodyGen_CatchCase, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_CatchCase_CatchCase_ptr_183_6be12(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_CatchCase_CatchCase_ptr_183_6be12(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_member {
    #[inline]
    pub unsafe fn new_const_member_ptr(__first: *const rt::MemberFn, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_member(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_member(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_101(__arr: *mut [i8; 101]) -> Self { Self { __data_: __arr as *mut i8, __size_: 101 } }

    #[inline]
    pub unsafe fn new_102(__arr: *mut [i8; 102]) -> Self { Self { __data_: __arr as *mut i8, __size_: 102 } }

    #[inline]
    pub unsafe fn new_122(__arr: *mut [i8; 122]) -> Self { Self { __data_: __arr as *mut i8, __size_: 122 } }
}

impl span_const_FmtElm {
    #[inline]
    pub unsafe fn new_11(__arr: *const [StringStream_FmtElm; 11]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 11 }
    }

    #[inline]
    pub unsafe fn new_1(__arr: *const [StringStream_FmtElm; 1]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 1 }
    }

    #[inline]
    pub unsafe fn new_2(__arr: *const [StringStream_FmtElm; 2]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 2 }
    }

    #[inline]
    pub unsafe fn new_3(__arr: *const [StringStream_FmtElm; 3]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 3 }
    }

    #[inline]
    pub unsafe fn new_4(__arr: *const [StringStream_FmtElm; 4]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 4 }
    }

    #[inline]
    pub unsafe fn new_7(__arr: *const [StringStream_FmtElm; 7]) -> Self {
        Self { __data_: __arr as *const StringStream_FmtElm, __size_: 7 }
    }
}

impl span_usize {
    #[inline]
    pub unsafe fn new_1578(__arr: *mut [usize; 1578]) -> Self { Self { __data_: __arr as *mut usize, __size_: 1578 } }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn new_1(__arr: *mut [DirectHandle_Map; 1]) -> Self {
        Self { __data_: __arr as *mut DirectHandle_Map, __size_: 1 }
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_i8_100(__arr: *mut array_i8_100) -> Self {
        Self { __data_: array_i8_100::data(__arr), __size_: 100 }
    }

    #[inline]
    pub unsafe fn new_i8_128(__arr: *mut array_i8_128) -> Self {
        Self { __data_: array_i8_128::data(__arr), __size_: 128 }
    }

    #[inline]
    pub unsafe fn new_i8_20(__arr: *mut array_i8_20) -> Self { Self { __data_: array_i8_20::data(__arr), __size_: 20 } }

    #[inline]
    pub unsafe fn new_i8_24(__arr: *mut array_i8_24) -> Self { Self { __data_: array_i8_24::data(__arr), __size_: 24 } }

    #[inline]
    pub unsafe fn new_i8_256(__arr: *mut array_i8_256) -> Self {
        Self { __data_: array_i8_256::data(__arr), __size_: 256 }
    }

    #[inline]
    pub unsafe fn new_i8_28(__arr: *mut array_i8_28) -> Self { Self { __data_: array_i8_28::data(__arr), __size_: 28 } }

    #[inline]
    pub unsafe fn new_i8_32(__arr: *mut array_i8_32) -> Self { Self { __data_: array_i8_32::data(__arr), __size_: 32 } }

    #[inline]
    pub unsafe fn new_i8_48(__arr: *mut array_i8_48) -> Self { Self { __data_: array_i8_48::data(__arr), __size_: 48 } }

    #[inline]
    pub unsafe fn new_i8_50(__arr: *mut array_i8_50) -> Self { Self { __data_: array_i8_50::data(__arr), __size_: 50 } }

    #[inline]
    pub unsafe fn new_i8_64(__arr: *mut array_i8_64) -> Self { Self { __data_: array_i8_64::data(__arr), __size_: 64 } }
}

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn new_Local_String__1(__arr: *mut array_Local_String__1) -> Self {
        Self { __data_: array_Local_String__1::data(__arr), __size_: 1 }
    }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value_1(__arr: *mut array_Local_Value_1) -> Self {
        Self { __data_: array_Local_Value_1::data(__arr), __size_: 1 }
    }
}

impl span_const_LifetimePosition {
    #[inline]
    pub unsafe fn new_LifetimePosition_32(__arr: *mut array_LifetimePosition_32) -> Self {
        Self { __data_: array_LifetimePosition_32::data(__arr), __size_: 32 }
    }
}

impl span_LifetimePosition {
    #[inline]
    pub unsafe fn new_LifetimePosition_32(__arr: *mut array_LifetimePosition_32) -> Self {
        Self { __data_: array_LifetimePosition_32::data(__arr), __size_: 32 }
    }
}

impl __Cr_span_const_Type_fab96 {
    #[inline]
    pub unsafe fn new_Type_4(__arr: *const array_Type_4) -> Self {
        Self { __data_: array_Type_4::data(__arr), __size_: 4 }
    }
}

impl span_const_optional_Value {
    #[inline]
    pub unsafe fn new_optional_Value_21(__arr: *const array_optional_Value_21) -> Self {
        Self { __data_: array_optional_Value_21::data(__arr), __size_: 21 }
    }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn new_string_view_21(__arr: *const array_string_view_21) -> Self {
        Self { __data_: array_string_view_21::data(__arr), __size_: 21 }
    }

    #[inline]
    pub unsafe fn new_string_view_2(__arr: *const array_string_view_2) -> Self {
        Self { __data_: array_string_view_2::data(__arr), __size_: 2 }
    }

    #[inline]
    pub unsafe fn new_string_view_3(__arr: *const array_string_view_3) -> Self {
        Self { __data_: array_string_view_3::data(__arr), __size_: 3 }
    }

    #[inline]
    pub unsafe fn new_string_view_4(__arr: *const array_string_view_4) -> Self {
        Self { __data_: array_string_view_4::data(__arr), __size_: 4 }
    }

    #[inline]
    pub unsafe fn new_string_view_5(__arr: *const array_string_view_5) -> Self {
        Self { __data_: array_string_view_5::data(__arr), __size_: 5 }
    }

    #[inline]
    pub unsafe fn new_string_view_6(__arr: *const array_string_view_6) -> Self {
        Self { __data_: array_string_view_6::data(__arr), __size_: 6 }
    }

    #[inline]
    pub unsafe fn new_string_view_9(__arr: *const array_string_view_9) -> Self {
        Self { __data_: array_string_view_9::data(__arr), __size_: 9 }
    }
}

impl span_const_ArithmeticOverflow {
    #[inline]
    pub unsafe fn new_ArithmeticOverflow_2(__arr: *const array_ArithmeticOverflow_2) -> Self {
        Self { __data_: array_ArithmeticOverflow_2::data(__arr), __size_: 2 }
    }
}

impl span_const_Disambiguation {
    #[inline]
    pub unsafe fn new_Disambiguation_4(__arr: *const array_Disambiguation_4) -> Self {
        Self { __data_: array_Disambiguation_4::data(__arr), __size_: 4 }
    }
}

impl span_const_DisplayCalendar {
    #[inline]
    pub unsafe fn new_DisplayCalendar_4(__arr: *const array_DisplayCalendar_4) -> Self {
        Self { __data_: array_DisplayCalendar_4::data(__arr), __size_: 4 }
    }
}

impl span_const_DisplayOffset {
    #[inline]
    pub unsafe fn new_DisplayOffset_2(__arr: *const array_DisplayOffset_2) -> Self {
        Self { __data_: array_DisplayOffset_2::data(__arr), __size_: 2 }
    }
}

impl span_const_DisplayTimeZone {
    #[inline]
    pub unsafe fn new_DisplayTimeZone_3(__arr: *const array_DisplayTimeZone_3) -> Self {
        Self { __data_: array_DisplayTimeZone_3::data(__arr), __size_: 3 }
    }
}

impl span_const_OffsetDisambiguation {
    #[inline]
    pub unsafe fn new_OffsetDisambiguation_4(__arr: *const array_OffsetDisambiguation_4) -> Self {
        Self { __data_: array_OffsetDisambiguation_4::data(__arr), __size_: 4 }
    }
}

impl __Cr_span_const_RoundingMode_86801 {
    #[inline]
    pub unsafe fn new_RoundingMode_9(__arr: *const __Cr_array_RoundingMode_9_0aeab) -> Self {
        Self { __data_: __Cr_array_RoundingMode_9_0aeab::data(__arr), __size_: 9 }
    }
}

impl span_const_TransitionDirection {
    #[inline]
    pub unsafe fn new_TransitionDirection_2(__arr: *const array_TransitionDirection_2) -> Self {
        Self { __data_: array_TransitionDirection_2::data(__arr), __size_: 2 }
    }
}

impl span_const_CaseFirst {
    #[inline]
    pub unsafe fn new_CaseFirst_3(__arr: *const array_CaseFirst_3) -> Self {
        Self { __data_: array_CaseFirst_3::data(__arr), __size_: 3 }
    }
}

impl span_const_CurrencyDisplay {
    #[inline]
    pub unsafe fn new_CurrencyDisplay_4(__arr: *const array_CurrencyDisplay_4) -> Self {
        Self { __data_: array_CurrencyDisplay_4::data(__arr), __size_: 4 }
    }
}

impl span_const_CurrencySign {
    #[inline]
    pub unsafe fn new_CurrencySign_2(__arr: *const array_CurrencySign_2) -> Self {
        Self { __data_: array_CurrencySign_2::data(__arr), __size_: 2 }
    }
}

impl span_const_Sensitivity {
    #[inline]
    pub unsafe fn new_Sensitivity_4(__arr: *const array_Sensitivity_4) -> Self {
        Self { __data_: array_Sensitivity_4::data(__arr), __size_: 4 }
    }
}

impl span_const_SignDisplay {
    #[inline]
    pub unsafe fn new_SignDisplay_5(__arr: *const array_SignDisplay_5) -> Self {
        Self { __data_: array_SignDisplay_5::data(__arr), __size_: 5 }
    }
}

impl __Cr_span_const_Style_90ddf {
    #[inline]
    pub unsafe fn new_Style_3(__arr: *const __Cr_array_Style_3_e52ba) -> Self {
        Self { __data_: __Cr_array_Style_3_e52ba::data(__arr), __size_: 3 }
    }
}

impl __Cr_span_const_Style_6c534 {
    #[inline]
    pub unsafe fn new_Style_4(__arr: *const __Cr_array_Style_4_94e84) -> Self {
        Self { __data_: __Cr_array_Style_4_94e84::data(__arr), __size_: 4 }
    }
}

impl __Cr_span_const_Type_d6991 {
    #[inline]
    pub unsafe fn new_Type_6(__arr: *const array_Type_6) -> Self {
        Self { __data_: array_Type_6::data(__arr), __size_: 6 }
    }
}

impl span_const_UnitDisplay {
    #[inline]
    pub unsafe fn new_UnitDisplay_3(__arr: *const array_UnitDisplay_3) -> Self {
        Self { __data_: array_UnitDisplay_3::data(__arr), __size_: 3 }
    }
}

impl span_const_Usage {
    #[inline]
    pub unsafe fn new_Usage_2(__arr: *const array_Usage_2) -> Self {
        Self { __data_: array_Usage_2::data(__arr), __size_: 2 }
    }
}

impl span_const_UseGrouping {
    #[inline]
    pub unsafe fn new_UseGrouping_3(__arr: *const array_UseGrouping_3) -> Self {
        Self { __data_: array_UseGrouping_3::data(__arr), __size_: 3 }
    }
}

impl span_const_FormatMatcherOption {
    #[inline]
    pub unsafe fn new_FormatMatcherOption_2(__arr: *const array_FormatMatcherOption_2) -> Self {
        Self { __data_: array_FormatMatcherOption_2::data(__arr), __size_: 2 }
    }
}

impl span_const_CompactDisplay {
    #[inline]
    pub unsafe fn new_CompactDisplay_2(__arr: *const array_CompactDisplay_2) -> Self {
        Self { __data_: array_CompactDisplay_2::data(__arr), __size_: 2 }
    }
}

impl span_const_MatcherOption {
    #[inline]
    pub unsafe fn new_MatcherOption_2(__arr: *const array_MatcherOption_2) -> Self {
        Self { __data_: array_MatcherOption_2::data(__arr), __size_: 2 }
    }
}

impl span_const_Notation {
    #[inline]
    pub unsafe fn new_Notation_4(__arr: *const array_Notation_4) -> Self {
        Self { __data_: array_Notation_4::data(__arr), __size_: 4 }
    }
}

impl __Cr_span_const_RoundingMode_0e729 {
    #[inline]
    pub unsafe fn new_RoundingMode_9(__arr: *const __Cr_array_RoundingMode_9_5dca4) -> Self {
        Self { __data_: __Cr_array_RoundingMode_9_5dca4::data(__arr), __size_: 9 }
    }
}

impl span_const_RoundingPriority {
    #[inline]
    pub unsafe fn new_RoundingPriority_3(__arr: *const array_RoundingPriority_3) -> Self {
        Self { __data_: array_RoundingPriority_3::data(__arr), __size_: 3 }
    }
}

impl span_const_TrailingZeroDisplay {
    #[inline]
    pub unsafe fn new_TrailingZeroDisplay_2(__arr: *const array_TrailingZeroDisplay_2) -> Self {
        Self { __data_: array_TrailingZeroDisplay_2::data(__arr), __size_: 2 }
    }
}

impl span_const_DateTimeStyle {
    #[inline]
    pub unsafe fn new_DateTimeStyle_4(__arr: *const array_DateTimeStyle_4) -> Self {
        Self { __data_: array_DateTimeStyle_4::data(__arr), __size_: 4 }
    }
}

impl span_const_HourCycle {
    #[inline]
    pub unsafe fn new_HourCycle_4(__arr: *const array_HourCycle_4) -> Self {
        Self { __data_: array_HourCycle_4::data(__arr), __size_: 4 }
    }
}

impl span_const_Fallback {
    #[inline]
    pub unsafe fn new_Fallback_2(__arr: *const array_Fallback_2) -> Self {
        Self { __data_: array_Fallback_2::data(__arr), __size_: 2 }
    }
}

impl span_const_LanguageDisplay {
    #[inline]
    pub unsafe fn new_LanguageDisplay_2(__arr: *const array_LanguageDisplay_2) -> Self {
        Self { __data_: array_LanguageDisplay_2::data(__arr), __size_: 2 }
    }
}

impl __Cr_span_const_Style_c0c9a {
    #[inline]
    pub unsafe fn new_Style_3(__arr: *const __Cr_array_Style_3_c2be5) -> Self {
        Self { __data_: __Cr_array_Style_3_c2be5::data(__arr), __size_: 3 }
    }
}

impl span_const_Display {
    #[inline]
    pub unsafe fn new_Display_2(__arr: *const array_Display_2) -> Self {
        Self { __data_: array_Display_2::data(__arr), __size_: 2 }
    }
}

impl __Cr_span_const_Style_714cc {
    #[inline]
    pub unsafe fn new_Style_4(__arr: *const __Cr_array_Style_4_beb81) -> Self {
        Self { __data_: __Cr_array_Style_4_beb81::data(__arr), __size_: 4 }
    }
}

impl __Cr_span_const_Style_b75b0 {
    #[inline]
    pub unsafe fn new_Style_3(__arr: *const __Cr_array_Style_3_afd1e) -> Self {
        Self { __data_: __Cr_array_Style_3_afd1e::data(__arr), __size_: 3 }
    }
}

impl __Cr_span_const_Type_3553e {
    #[inline]
    pub unsafe fn new_Type_3(__arr: *const array_Type_3) -> Self {
        Self { __data_: array_Type_3::data(__arr), __size_: 3 }
    }
}

impl __Cr_span_const_Type_cb53b {
    #[inline]
    pub unsafe fn new_Type_2(__arr: *const array_Type_2) -> Self {
        Self { __data_: array_Type_2::data(__arr), __size_: 2 }
    }
}

impl span_const_Numeric {
    #[inline]
    pub unsafe fn new_Numeric_2(__arr: *const array_Numeric_2) -> Self {
        Self { __data_: array_Numeric_2::data(__arr), __size_: 2 }
    }
}

impl span_const_Granularity {
    #[inline]
    pub unsafe fn new_Granularity_3(__arr: *const array_Granularity_3) -> Self {
        Self { __data_: array_Granularity_3::data(__arr), __size_: 3 }
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_const_Vector_i8(__r: Vector_i8) -> Self {
        Self {
            __data_: data.__data_call_Vector_i8_ref_Vector_i8_ref_const_54_714ac(__r),
            __size_: size.__size_call_Vector_i8_ref_Vector_i8_ref_const_83_5fd7a(__r),
        }
    }

    #[inline]
    pub unsafe fn new_Vector_i8_ref(__r: Vector_i8) -> Self {
        Self {
            __data_: data.__data_call_Vector_i8_ref_Vector_i8_ref_const_54_16a30(__r),
            __size_: size.__size_call_Vector_i8_ref_Vector_i8_ref_const_83_41b03(__r),
        }
    }

    #[inline]
    pub unsafe fn new_Vector_i8(__r: Vector_i8) -> Self {
        Self {
            __data_: data.__data_call_Vector_i8_ref_Vector_i8_ref_const_54_16a30(__r),
            __size_: size.__size_call_Vector_i8_ref_Vector_i8_ref_const_83_41b03(__r),
        }
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new_Vector_const_i8_ref(__r: Vector_const_i8) -> Self {
        Self { __data_: data.call_Vector_const_i8_ref(__r), __size_: size.call_Vector_const_i8_ref(__r) }
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_Vector_const_i32_ref(__r: Vector_const_i32) -> Self {
        Self { __data_: data.call_Vector_const_i32_ref(__r), __size_: size.call_Vector_const_i32_ref(__r) }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn __Cr_new_vector_u8_ref_vector_u8_ref_465_674c9(__r: *const vector_u8) -> Self {
        Self {
            __data_: data.__data_call_vector_u8_ref_vector_u8_ref_const_54_25126(__r),
            __size_: size.__size_call_vector_u8_ref_vector_u8_ref_const_83_4de6f(__r),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(__r: *mut vector_u8) -> Self {
        Self {
            __data_: data.__data_call_vector_u8_ref_vector_u8_ref_const_54_23ca9(__r),
            __size_: size.__size_call_vector_u8_ref_vector_u8_ref_const_83_3cb5d(__r),
        }
    }

    #[inline]
    pub unsafe fn new_UniqueArray_const_u8_ref(__r: *mut UniqueArray_const_u8) -> Self {
        Self { __data_: data.call_UniqueArray_const_u8_ref(__r), __size_: size.call_UniqueArray_const_u8_ref(__r) }
    }

    #[inline]
    pub unsafe fn new_Vector_const_u8(__r: Vector_const_u8) -> Self {
        Self {
            __data_: data.__data_call_Vector_const_u8_ref_Vector_const_u8_ref_const_54_cd29d(__r),
            __size_: size.__size_call_Vector_const_u8_ref_Vector_const_u8_ref_const_83_31c5c(__r),
        }
    }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn new_vector_usize_ref(__r: *mut vector_usize) -> Self {
        Self { __data_: data.call_vector_usize_ref(__r), __size_: size.call_vector_usize_ref(__r) }
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_vector_u16_ref(__r: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __data_: data.call_vector_u16_ref(__r), __size_: size.call_vector_u16_ref(__r) }
    }
}

impl span_const_Local_Context {
    #[inline]
    pub unsafe fn new_LocalVector_Context_ref(__r: *mut LocalVector_Context) -> Self {
        Self { __data_: data.call_LocalVector_Context_ref(__r), __size_: size.call_LocalVector_Context_ref(__r) }
    }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn new_LocalVector_Value_ref(__r: *mut LocalVector_Value) -> Self {
        Self { __data_: data.call_LocalVector_Value_ref(__r), __size_: size.call_LocalVector_Value_ref(__r) }
    }
}

impl span_const_FieldStyle {
    #[inline]
    pub unsafe fn new_initializer_list_FieldStyle_ref(__r: initializer_list_FieldStyle) -> Self {
        Self {
            __data_: data.call_initializer_list_FieldStyle_ref(__r),
            __size_: size.call_initializer_list_FieldStyle_ref(__r),
        }
    }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn new_Vector_const_OpIndex_ref(__r: Vector_const_OpIndex) -> Self {
        Self { __data_: data.call_Vector_const_OpIndex_ref(__r), __size_: size.call_Vector_const_OpIndex_ref(__r) }
    }

    #[inline]
    pub unsafe fn new_Vector_const_OpIndex(__r: Vector_const_OpIndex) -> Self {
        Self { __data_: data.call_Vector_const_OpIndex_ref(__r), __size_: size.call_Vector_const_OpIndex_ref(__r) }
    }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn new_Vector_Value(__r: base_Vector_Value_747de) -> Self {
        Self {
            __data_: data.__data_call_Vector_Value_ref_Vector_Value_ref_const_54_761d2(__r),
            __size_: size.__size_call_Vector_Value_ref_Vector_Value_ref_const_83_12625(__r),
        }
    }
}

impl __Cr_span_const_Value_b2848 {
    #[inline]
    pub unsafe fn new_Vector_Value(__r: base_Vector_Value_b8867) -> Self {
        Self {
            __data_: data.__data_call_Vector_Value_ref_Vector_Value_ref_const_54_54884(__r),
            __size_: size.__size_call_Vector_Value_ref_Vector_Value_ref_const_83_5c567(__r),
        }
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn new_Vector_ValueType_ref(__r: Vector_ValueType) -> Self {
        Self { __data_: data.call_Vector_ValueType_ref(__r), __size_: size.call_Vector_ValueType_ref(__r) }
    }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn new_Vector_DirectHandle_Map(__r: Vector_DirectHandle_Map) -> Self {
        Self {
            __data_: data.call_Vector_DirectHandle_Map_ref(__r),
            __size_: size.call_Vector_DirectHandle_Map_ref(__r),
        }
    }

    #[inline]
    pub unsafe fn new_MapHandles_ref(__r: *mut MapHandles) -> Self {
        Self { __data_: data.call_MapHandles_ref(__r), __size_: size.call_MapHandles_ref(__r) }
    }

    #[inline]
    pub unsafe fn new_DirectHandleVector_Map_ref(__r: *mut DirectHandleVector_Map) -> Self {
        Self { __data_: data.call_DirectHandleVector_Map_ref(__r), __size_: size.call_DirectHandleVector_Map_ref(__r) }
    }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn new_string_view_18446744073709551615(__other: span_string_view) -> Self {
        Self { __data_: __other.data(), __size_: __other.size() }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new_u8_18446744073709551615(__other: span_u8) -> Self {
        Self { __data_: __other.data(), __size_: __other.size() }
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_u16_18446744073709551615(__other: span_u16) -> Self {
        Self { __data_: __other.data(), __size_: __other.size() }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_const_u8_ptr(self.data(), __count)
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_u8_ptr(self.data(), __count)
    }
}

impl span_u16 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_u16_ptr(self.data(), __count)
    }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_UsePosition_ptr_ptr(self.data(), __count)
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_i8_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_i8_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_i8_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_i8_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_u8_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_u8_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_u32_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_u32_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_u16_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_u16_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_DirectHandle_String__ptr(
                self.data().add(__offset),
                self.size().wrapping_sub(__offset),
            );
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_DirectHandle_String__ptr(self.data().add(__offset), __count)
    }
}

impl span_const_MachineType {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_MachineType_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_MachineType_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Instr_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Instr_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_OpIndex_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_OpIndex_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_ValueType_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_ValueType_ptr(self.data().add(__offset), __count)
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_u8_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_u8_ptr(self.data().add(__offset), __count)
    }
}

impl span_u16 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_u16_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_u16_ptr(self.data().add(__offset), __count)
    }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_OpIndex_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_OpIndex_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_Value_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_Value_ptr(self.data().add(__offset), __count)
    }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_ValueType_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_ValueType_ptr(self.data().add(__offset), __count)
    }
}

impl span_WasmCompilationResult {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_WasmCompilationResult_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_WasmCompilationResult_ptr(self.data().add(__offset), __count)
    }
}

impl span_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Type_fab96 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_optional_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ArithmeticOverflow {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Disambiguation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DisplayCalendar {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DisplayOffset {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DisplayTimeZone {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_OffsetDisambiguation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_RoundingMode_86801 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_TransitionDirection {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CFunction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_UseCounterFeature {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Local_Context {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_887b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CaseFirst {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CurrencyDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CurrencySign {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Sensitivity {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_SignDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Style_90ddf {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Style_6c534 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Type_d6991 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_UnitDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Usage {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_UseGrouping {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_AstRawString_ptr_c2b93 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_AstRawString_ptr_c6b1c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ab9c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_c866 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_5f51 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FormatMatcherOption {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Handle_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CompactDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_MatcherOption {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Notation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_RoundingMode_0e729 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_RoundingPriority {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_TrailingZeroDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_DateTimeStyle {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_HourCycle {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Fallback {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_LanguageDisplay {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Style_c0c9a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Display {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FieldStyle {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Style_714cc {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Style_b75b0 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Type_3553e {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Type_cb53b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Numeric {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Granularity {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_MachineType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FmtElm {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_LifetimePosition {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_LoopInfo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_MapRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_a8a6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_StoreObservability {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Type_c2d33 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_V_Any {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Field {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CharacterRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Instruction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CanonicalValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Value_b2848 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ParallelRegisterMoveTuple {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_LiftoffVarState {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_CanonicalType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ValueKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_WasmCodeRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_WellKnownImport {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_string_view {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_usize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_UseCounterFeature {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ScriptData {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ScriptIdAndContext {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_467b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_DirectHandle_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Expression_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Flag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Handle_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Label_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Label_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_MachineType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Statement_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_VirtualMemory {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmInliningPosition {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_LifetimePosition {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_LoopInfo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_MapRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Node_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ObjectData_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Block {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Instr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_a674f {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_611b6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_4d23f {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_RegisterRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_cbac6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_2e24b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_92a96 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_e3dd7 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_524cf {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_09cc1 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_bf4df {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_25613 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_8bfde {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_ed584 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_65127 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_30603 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_4e3fc {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_a76ea {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_04333 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_81775 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_d1b1c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_4d395 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_06de9 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_5da88 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_a28c0 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Snapshot_2565c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Case {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Type {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_BigInt {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Boolean {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_HeapObject {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_InternalizedString {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Map {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Smi {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_b3a8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Number {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_WasmFuncRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Any {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Float64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Word32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_V_Word64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_6c445 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_6e1ff {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_20f95 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_99cde {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_292b3 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_8538d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_c304d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_40701 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_2690a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_3412b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_d6a6e {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_c25dd {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_2bb64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_7ec11 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_01e6b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_36977 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_13f87 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_c88a3 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_ace6a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ContextScopeInfo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_HAMT_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_BlockState {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LastInputIndex_c837c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LastInputIndex_22c5e {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_CharacterRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Instruction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Tree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Tree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_TrappingInstructionData {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_CallSiteFeedback {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Value_a8f94 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Value_96650 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_HandlerCase {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_InliningTree_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_LiftoffVarState {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_CanonicalType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmCode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmCompilationResult {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmCompilationUnit {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmDeoptEntry {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WasmValue {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_WellKnownImport {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_CatchCase_9162d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_member {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size_.wrapping_mul(size_of::<u8>()) }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size_.wrapping_mul(size_of::<u16>()) }
}

impl span_887b {
    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size_.wrapping_mul(size_of::<DiscriminatedUnion_f0d8>()) }
}

impl span_i8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_CFunction {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_2ee4 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_DirectHandle_Map {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_CallSiteFeedback {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_WasmCode_ptr {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_WasmCompilationUnit {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_bool {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut bool {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Type_fab96 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSV8BreakIterator_New_Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_bool {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const bool {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const f64 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const f32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const i32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_optional_Value {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const optional_Value {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const string_view {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_ArithmeticOverflow {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_ArithmeticOverflow {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Disambiguation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_Disambiguation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DisplayCalendar {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_DisplayCalendar {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DisplayOffset {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_DisplayOffset {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DisplayTimeZone {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_DisplayTimeZone {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_OffsetDisambiguation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_OffsetDisambiguation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_RoundingMode_86801 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_RoundingMode {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_TransitionDirection {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const temporal_rs_TransitionDirection {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const u8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const u32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const usize {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const u16 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Local_Context {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Local_Context {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Local_String_ {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_CaseFirst {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const CaseFirst {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_CurrencyDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const CurrencyDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_CurrencySign {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const CurrencySign {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Sensitivity {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Sensitivity {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_SignDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SignDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Style_90ddf {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Style {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Style_6c534 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const crate::src::objects::js_number_format::Style {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Type_d6991 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_UnitDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const UnitDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Usage {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Usage {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_UseGrouping {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const UseGrouping {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const DirectHandle_Object {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const DirectHandle_String_ {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_FormatMatcherOption {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const FormatMatcherOption {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_CompactDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_CompactDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_MatcherOption {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_MatcherOption {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Notation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_Notation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_RoundingMode_0e729 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_RoundingMode {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_RoundingPriority {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_RoundingPriority {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_TrailingZeroDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Intl_TrailingZeroDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_DateTimeStyle {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDateTimeFormat_DateTimeStyle {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_HourCycle {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDateTimeFormat_HourCycle {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Fallback {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDisplayNames_Fallback {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_LanguageDisplay {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDisplayNames_LanguageDisplay {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Style_c0c9a {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDisplayNames_Style {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Display {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDurationFormat_Display {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_FieldStyle {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDurationFormat_FieldStyle {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Style_714cc {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSDurationFormat_Style {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Style_b75b0 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSListFormat_Style {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Type_3553e {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSListFormat_Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Type_cb53b {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSPluralRules_Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Numeric {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSRelativeTimeFormat_Numeric {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Granularity {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const JSSegmenter_Granularity {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_MachineType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const MachineType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_FmtElm {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const StringStream_FmtElm {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_LifetimePosition {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const LifetimePosition {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const FrameStateData_Instr {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const MapMaskAndOr {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_a8a6 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const MaybeRegisterRepresentation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const OpIndex {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const RegisterRepresentation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_bool_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_MapMaskAndOr_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_8e6a_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_Type_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_ValueNode_ptr_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const FieldValuesTable_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_ValueType_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_StoreObservability {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const StoreObservability {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Type_c2d33 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const crate::src::compiler::turboshaft::types::Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Field {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Field {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Instruction {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Instruction {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const crate::src::wasm::turboshaft_graph_interface::Value {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_CanonicalValueType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const CanonicalValueType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const ValueType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_WasmCodeRange {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const WasmCodeRange {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_WellKnownImport {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const WellKnownImport {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut i32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut pair_ValueNode_ptr_InputLocation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut u8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_u32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut u32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_usize {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut usize {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_u16 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut u16 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut MaybeLocal_Value {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ScriptData {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut StackTrace_ScriptData {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ScriptIdAndContext {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut StackTrace_ScriptIdAndContext {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_467b {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut Vector_InliningTree_ptr {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut DirectHandle_Map {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut DirectHandle_Object {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Expression_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const *mut Expression {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Flag {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut Flag {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Label_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut Label {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_MachineType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut MachineType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_WasmInliningPosition {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut WasmInliningPosition {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_LifetimePosition {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut LifetimePosition {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Node_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut Node {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ObjectData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut ObjectData {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut Block {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Block {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut Block {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut EffectHandler {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_a674f {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_611b6 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_4d23f {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut OpIndex {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_RegisterRepresentation {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut RegisterRepresentation {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Case {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut SwitchOp_Case {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Type {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut crate::src::compiler::turboshaft::types::Type {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_6c445 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_ee82_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_6e1ff {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_ed69_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_20f95 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_d617_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_99cde {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_584f_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_292b3 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_490a_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_8538d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_60ea_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_c304d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_22df_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_40701 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_5969_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_2690a {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_d082_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_3412b {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_6aca_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_d6a6e {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_dc90_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_c25dd {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_6f0a_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_2bb64 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_eec5_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_7ec11 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_8925_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_01e6b {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_5545_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_36977 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_5f26_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_13f87 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_0d5c_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_c88a3 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_0cb1_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_ace6a {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_40e2_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ContextScopeInfo {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ContextScopeInfo {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_HAMT_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut HAMT_ValueNode_ptr_Range {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_BlockState {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut NodeRanges_BlockState {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut ValueNode {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const *mut ValueNode {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_LastInputIndex_c837c {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut NfaInterpreter_u8_LastInputIndex {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_LastInputIndex_22c5e {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut NfaInterpreter_u16_LastInputIndex {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_CallSiteFeedback {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut CallSiteFeedback {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut CatchCase {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_HandlerCase {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut HandlerCase {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_InliningTree_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut InliningTree {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_CanonicalType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut TypeCanonicalizer_CanonicalType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueType {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_WasmCode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut WasmCode {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_WasmValue {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut WasmValue {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_WellKnownImport {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut WellKnownImport {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_CatchCase_9162d {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut BodyGen_CatchCase {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_member {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const rt::MemberFn {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn front(self) -> *const u8 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn front(self) -> *const UseInterval {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn front(self) -> *const OpIndex {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_bool_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn front(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn front(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_8e6a_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_Type_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn front(self) -> *const FieldValuesTable_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_ValueType_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn front(self) -> *mut *mut UsePosition {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn front(self) -> *mut *mut ValueNode {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn back(self) -> *const UseInterval {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn back(self) -> *const ValueType {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn back(self) -> *mut EffectHandler {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn back(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn back(self) -> *mut CatchCase {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn back(self) -> *mut ValueType {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl span_bool {
    #[inline]
    pub unsafe fn data(self) -> *mut bool { self.__data_ }
}

impl span_const_bool {
    #[inline]
    pub unsafe fn data(self) -> *const bool { self.__data_ }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn data(self) -> *const i8 { self.__data_ }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn data(self) -> *const f64 { self.__data_ }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn data(self) -> *const f32 { self.__data_ }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn data(self) -> *const i32 { self.__data_ }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn data(self) -> *const string_view { self.__data_ }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { self.__data_ }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn data(self) -> *const u32 { self.__data_ }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn data(self) -> *const usize { self.__data_ }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn data(self) -> *const u16 { self.__data_ }
}

impl span_const_CFunction {
    #[inline]
    pub unsafe fn data(self) -> *const CFunction { self.__data_ }
}

impl span_const_UseCounterFeature {
    #[inline]
    pub unsafe fn data(self) -> *const Isolate_UseCounterFeature { self.__data_ }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn data(self) -> *const Local_Value { self.__data_ }
}

impl span_887b {
    #[inline]
    pub unsafe fn data(self) -> *const DiscriminatedUnion_f0d8 { self.__data_ }
}

impl __Cr_span_const_AstRawString_ptr_c2b93 {
    #[inline]
    pub unsafe fn data(self) -> *mut *const AstRawString { self.__data_ }
}

impl __Cr_span_const_AstRawString_ptr_c6b1c {
    #[inline]
    pub unsafe fn data(self) -> *const *const AstRawString { self.__data_ }
}

impl span_const_DirectHandle_AccessorInfo {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_AccessorInfo { self.__data_ }
}

impl span_ab9c {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_ExposedTrustedObject { self.__data_ }
}

impl span_c866 {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_FunctionTemplateInfo { self.__data_ }
}

impl span_5f51 {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_InterceptorInfo { self.__data_ }
}

impl span_const_DirectHandle_Object {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_Object { self.__data_ }
}

impl span_const_DirectHandle_Script {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_Script { self.__data_ }
}

impl span_const_DirectHandle_String_ {
    #[inline]
    pub unsafe fn data(self) -> *const DirectHandle_String_ { self.__data_ }
}

impl span_const_Handle_Map {
    #[inline]
    pub unsafe fn data(self) -> *const Handle_Map { self.__data_ }
}

impl span_const_MachineType {
    #[inline]
    pub unsafe fn data(self) -> *const MachineType { self.__data_ }
}

impl span_const_LoopInfo {
    #[inline]
    pub unsafe fn data(self) -> *const LoopInfo { self.__data_ }
}

impl span_const_MapRef {
    #[inline]
    pub unsafe fn data(self) -> *const MapRef { self.__data_ }
}

impl span_const_UseInterval {
    #[inline]
    pub unsafe fn data(self) -> *const UseInterval { self.__data_ }
}

impl span_const_Instr {
    #[inline]
    pub unsafe fn data(self) -> *const FrameStateData_Instr { self.__data_ }
}

impl span_const_MapMaskAndOr {
    #[inline]
    pub unsafe fn data(self) -> *const MapMaskAndOr { self.__data_ }
}

impl span_a8a6 {
    #[inline]
    pub unsafe fn data(self) -> *const MaybeRegisterRepresentation { self.__data_ }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn data(self) -> *const OpIndex { self.__data_ }
}

impl span_const_RegisterRepresentation {
    #[inline]
    pub unsafe fn data(self) -> *const RegisterRepresentation { self.__data_ }
}

impl __Cr_span_const_Snapshot_6377f {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_bool_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_e7664 {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_const_ValueNode_ptr_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_bdf5d {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_bb8c1 {
    #[inline]
    pub unsafe fn data(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 { self.__data_ }
}

impl __Cr_span_const_Snapshot_f18bf {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_f416d {
    #[inline]
    pub unsafe fn data(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 { self.__data_ }
}

impl __Cr_span_const_Snapshot_caab5 {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_8e6a_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_9bb75 {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_Type_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_73a51 {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_2ee18 {
    #[inline]
    pub unsafe fn data(self) -> *const FieldValuesTable_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_a8ff6 {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_ValueType_Snapshot { self.__data_ }
}

impl span_const_StoreObservability {
    #[inline]
    pub unsafe fn data(self) -> *const StoreObservability { self.__data_ }
}

impl span_const_V_Any {
    #[inline]
    pub unsafe fn data(self) -> *const V_Any { self.__data_ }
}

impl span_const_CharacterRange {
    #[inline]
    pub unsafe fn data(self) -> *const CharacterRange { self.__data_ }
}

impl span_const_TrappingInstructionData {
    #[inline]
    pub unsafe fn data(self) -> *const TrappingInstructionData { self.__data_ }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn data(self) -> *const crate::src::wasm::turboshaft_graph_interface::Value { self.__data_ }
}

impl span_const_CanonicalValueType {
    #[inline]
    pub unsafe fn data(self) -> *const CanonicalValueType { self.__data_ }
}

impl __Cr_span_const_Value_b2848 {
    #[inline]
    pub unsafe fn data(self) -> *const ConstantExpressionInterface_Value { self.__data_ }
}

impl span_const_ParallelRegisterMoveTuple {
    #[inline]
    pub unsafe fn data(self) -> *const LiftoffAssembler_ParallelRegisterMoveTuple { self.__data_ }
}

impl span_const_LiftoffVarState {
    #[inline]
    pub unsafe fn data(self) -> *const LiftoffVarState { self.__data_ }
}

impl span_const_CanonicalType {
    #[inline]
    pub unsafe fn data(self) -> *const TypeCanonicalizer_CanonicalType { self.__data_ }
}

impl span_const_ValueKind {
    #[inline]
    pub unsafe fn data(self) -> *const ValueKind { self.__data_ }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn data(self) -> *const ValueType { self.__data_ }
}

impl span_const_WasmCodeRange {
    #[inline]
    pub unsafe fn data(self) -> *const WasmCodeRange { self.__data_ }
}

impl span_const_WellKnownImport {
    #[inline]
    pub unsafe fn data(self) -> *const WellKnownImport { self.__data_ }
}

impl span_i32 {
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.__data_ }
}

impl span_pair_ValueNode_ptr_InputLocation {
    #[inline]
    pub unsafe fn data(self) -> *mut pair_ValueNode_ptr_InputLocation { self.__data_ }
}

impl span_string_view {
    #[inline]
    pub unsafe fn data(self) -> *mut string_view { self.__data_ }
}

impl span_u8 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.__data_ }
}

impl span_u32 {
    #[inline]
    pub unsafe fn data(self) -> *mut u32 { self.__data_ }
}

impl span_usize {
    #[inline]
    pub unsafe fn data(self) -> *mut usize { self.__data_ }
}

impl span_u16 {
    #[inline]
    pub unsafe fn data(self) -> *mut u16 { self.__data_ }
}

impl span_UseCounterFeature {
    #[inline]
    pub unsafe fn data(self) -> *mut Isolate_UseCounterFeature { self.__data_ }
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn data(self) -> *mut Local_Value { self.__data_ }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn data(self) -> *mut MaybeLocal_Value { self.__data_ }
}

impl span_ScriptData {
    #[inline]
    pub unsafe fn data(self) -> *mut StackTrace_ScriptData { self.__data_ }
}

impl span_ScriptIdAndContext {
    #[inline]
    pub unsafe fn data(self) -> *mut StackTrace_ScriptIdAndContext { self.__data_ }
}

impl span_Vector_InliningTree_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut Vector_InliningTree_ptr { self.__data_ }
}

impl span_DirectHandle_InternalizedString {
    #[inline]
    pub unsafe fn data(self) -> *mut DirectHandle_InternalizedString { self.__data_ }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn data(self) -> *mut DirectHandle_Map { self.__data_ }
}

impl span_DirectHandle_Object {
    #[inline]
    pub unsafe fn data(self) -> *mut DirectHandle_Object { self.__data_ }
}

impl span_DirectHandle_String_ {
    #[inline]
    pub unsafe fn data(self) -> *mut DirectHandle_String_ { self.__data_ }
}

impl span_const_Expression_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut Expression { self.__data_ }
}

impl span_Flag {
    #[inline]
    pub unsafe fn data(self) -> *mut Flag { self.__data_ }
}

impl span_Handle_Map {
    #[inline]
    pub unsafe fn data(self) -> *mut Handle_Map { self.__data_ }
}

impl span_Label_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut Label { self.__data_ }
}

impl span_const_Label_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut Label { self.__data_ }
}

impl span_MachineType {
    #[inline]
    pub unsafe fn data(self) -> *mut MachineType { self.__data_ }
}

impl span_const_ObjectLiteralProperty_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut ObjectLiteralProperty { self.__data_ }
}

impl span_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut PreparseDataBuilder { self.__data_ }
}

impl span_const_PreparseDataBuilder_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut PreparseDataBuilder { self.__data_ }
}

impl span_const_Statement_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut Statement { self.__data_ }
}

impl span_VirtualMemory {
    #[inline]
    pub unsafe fn data(self) -> *mut VirtualMemory { self.__data_ }
}

impl span_WasmInliningPosition {
    #[inline]
    pub unsafe fn data(self) -> *mut WasmInliningPosition { self.__data_ }
}

impl span_LoopInfo {
    #[inline]
    pub unsafe fn data(self) -> *mut LoopInfo { self.__data_ }
}

impl span_MapRef {
    #[inline]
    pub unsafe fn data(self) -> *mut MapRef { self.__data_ }
}

impl span_ObjectData_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut ObjectData { self.__data_ }
}

impl span_UsePosition_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut UsePosition { self.__data_ }
}

impl span_Block_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut Block { self.__data_ }
}

impl span_EffectHandler {
    #[inline]
    pub unsafe fn data(self) -> *mut EffectHandler { self.__data_ }
}

impl span_Instr {
    #[inline]
    pub unsafe fn data(self) -> *mut FrameStateData_Instr { self.__data_ }
}

impl span_MaybeRegisterRepresentation {
    #[inline]
    pub unsafe fn data(self) -> *mut MaybeRegisterRepresentation { self.__data_ }
}

impl span_OpIndex {
    #[inline]
    pub unsafe fn data(self) -> *mut OpIndex { self.__data_ }
}

impl span_RegisterRepresentation {
    #[inline]
    pub unsafe fn data(self) -> *mut RegisterRepresentation { self.__data_ }
}

impl __Cr_span_LogEntry_cbac6 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_bool_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_2e24b {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_bool_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_92a96 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_e3dd7 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_const_ValueNode_ptr_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_524cf {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_MapMaskAndOr_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_09cc1 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_MapMaskAndOr_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_bf4df {
    #[inline]
    pub unsafe fn data(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 { self.__data_ }
}

impl __Cr_span_Snapshot_25613 {
    #[inline]
    pub unsafe fn data(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 { self.__data_ }
}

impl __Cr_span_LogEntry_8bfde {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_ed584 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_OpIndex_VariableData_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_65127 {
    #[inline]
    pub unsafe fn data(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c { self.__data_ }
}

impl __Cr_span_Snapshot_30603 {
    #[inline]
    pub unsafe fn data(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 { self.__data_ }
}

impl __Cr_span_LogEntry_4e3fc {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_8e6a_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_a76ea {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_8e6a_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_04333 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_Type_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_81775 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_Type_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_d1b1c {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_ValueNode_ptr_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_4d395 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_ValueNode_ptr_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_06de9 {
    #[inline]
    pub unsafe fn data(self) -> *mut FieldValuesTable_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_5da88 {
    #[inline]
    pub unsafe fn data(self) -> *mut FieldValuesTable_Snapshot { self.__data_ }
}

impl __Cr_span_LogEntry_a28c0 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_ValueType_LogEntry { self.__data_ }
}

impl __Cr_span_Snapshot_2565c {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_ValueType_Snapshot { self.__data_ }
}

impl span_Case {
    #[inline]
    pub unsafe fn data(self) -> *mut SwitchOp_Case { self.__data_ }
}

impl span_V_BigInt {
    #[inline]
    pub unsafe fn data(self) -> *mut V_BigInt { self.__data_ }
}

impl span_V_Boolean {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Boolean { self.__data_ }
}

impl span_V_HeapObject {
    #[inline]
    pub unsafe fn data(self) -> *mut V_HeapObject { self.__data_ }
}

impl span_V_InternalizedString {
    #[inline]
    pub unsafe fn data(self) -> *mut V_InternalizedString { self.__data_ }
}

impl span_V_Map {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Map { self.__data_ }
}

impl span_V_Object {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Object { self.__data_ }
}

impl span_V_Smi {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Smi { self.__data_ }
}

impl span_V_String_ {
    #[inline]
    pub unsafe fn data(self) -> *mut V_String_ { self.__data_ }
}

impl span_b3a8 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_4d42 { self.__data_ }
}

impl span_V_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Union_HeapNumber_Undefined { self.__data_ }
}

impl span_V_Union_Smi_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Union_Smi_HeapNumber_Undefined { self.__data_ }
}

impl span_V_Number {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Number { self.__data_ }
}

impl span_V_WasmFuncRef {
    #[inline]
    pub unsafe fn data(self) -> *mut V_WasmFuncRef { self.__data_ }
}

impl span_V_Any {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Any { self.__data_ }
}

impl span_V_Float64 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Float64 { self.__data_ }
}

impl span_V_Word32 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Word32 { self.__data_ }
}

impl span_V_Word64 {
    #[inline]
    pub unsafe fn data(self) -> *mut V_Word64 { self.__data_ }
}

impl span_ValueNode_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut ValueNode { self.__data_ }
}

impl span_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut ValueNode { self.__data_ }
}

impl __Cr_span_LastInputIndex_c837c {
    #[inline]
    pub unsafe fn data(self) -> *mut NfaInterpreter_u8_LastInputIndex { self.__data_ }
}

impl __Cr_span_LastInputIndex_22c5e {
    #[inline]
    pub unsafe fn data(self) -> *mut NfaInterpreter_u16_LastInputIndex { self.__data_ }
}

impl span_CharacterRange {
    #[inline]
    pub unsafe fn data(self) -> *mut CharacterRange { self.__data_ }
}

impl span_Instruction {
    #[inline]
    pub unsafe fn data(self) -> *mut Instruction { self.__data_ }
}

impl span_Tree_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut Tree { self.__data_ }
}

impl span_const_Tree_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut Tree { self.__data_ }
}

impl span_TrappingInstructionData {
    #[inline]
    pub unsafe fn data(self) -> *mut TrappingInstructionData { self.__data_ }
}

impl __Cr_span_Value_e75bb {
    #[inline]
    pub unsafe fn data(self) -> *mut crate::src::wasm::turboshaft_graph_interface::Value { self.__data_ }
}

impl span_CallSiteFeedback {
    #[inline]
    pub unsafe fn data(self) -> *mut CallSiteFeedback { self.__data_ }
}

impl __Cr_span_CatchCase_c9cf0 {
    #[inline]
    pub unsafe fn data(self) -> *mut CatchCase { self.__data_ }
}

impl __Cr_span_Value_a8f94 {
    #[inline]
    pub unsafe fn data(self) -> *mut ConstantExpressionInterface_Value { self.__data_ }
}

impl __Cr_span_Value_96650 {
    #[inline]
    pub unsafe fn data(self) -> *mut DebugSideTable_Entry_Value { self.__data_ }
}

impl span_InliningTree_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut InliningTree { self.__data_ }
}

impl span_LiftoffVarState {
    #[inline]
    pub unsafe fn data(self) -> *mut LiftoffVarState { self.__data_ }
}

impl span_CanonicalType {
    #[inline]
    pub unsafe fn data(self) -> *mut TypeCanonicalizer_CanonicalType { self.__data_ }
}

impl span_UnpublishedWasmCode {
    #[inline]
    pub unsafe fn data(self) -> *mut UnpublishedWasmCode { self.__data_ }
}

impl span_ValueType {
    #[inline]
    pub unsafe fn data(self) -> *mut ValueType { self.__data_ }
}

impl span_WasmCode_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut WasmCode { self.__data_ }
}

impl span_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn data(self) -> *const *mut WasmCode { self.__data_ }
}

impl span_WasmCompilationResult {
    #[inline]
    pub unsafe fn data(self) -> *mut WasmCompilationResult { self.__data_ }
}

impl span_WasmCompilationUnit {
    #[inline]
    pub unsafe fn data(self) -> *mut WasmCompilationUnit { self.__data_ }
}

impl span_WasmDeoptEntry {
    #[inline]
    pub unsafe fn data(self) -> *mut WasmDeoptEntry { self.__data_ }
}

impl span_WellKnownImport {
    #[inline]
    pub unsafe fn data(self) -> *mut WellKnownImport { self.__data_ }
}

impl span_const_i8 {
    // [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(self.data())
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i32_ptr { __wrap_iter_const_i32_ptr::new(self.data()) }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_string_view_ptr {
        __wrap_iter_const_string_view_ptr::new(self.data())
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data()) }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(self.data())
    }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_Local_Value_ptr {
        __wrap_iter_const_Local_Value_ptr::new(self.data())
    }
}

impl span_887b {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_769d { __wrap_iter_769d::new(self.data()) }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_OpIndex_ptr { __wrap_iter_const_OpIndex_ptr::new(self.data()) }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_const_Value_ptr_f3f47 {
        __Cr___wrap_iter_const_Value_ptr_f3f47::new(self.data())
    }
}

impl __Cr_span_const_Value_b2848 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_const_Value_ptr_961c9 {
        __Cr___wrap_iter_const_Value_ptr_961c9::new(self.data())
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_ValueType_ptr { __wrap_iter_const_ValueType_ptr::new(self.data()) }
}

impl span_u8 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data()) }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_MaybeLocal_Value_ptr { __wrap_iter_MaybeLocal_Value_ptr::new(self.data()) }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_DirectHandle_Map_ptr { __wrap_iter_DirectHandle_Map_ptr::new(self.data()) }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(self.data().add(self.size()))
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_string_view_ptr {
        __wrap_iter_const_string_view_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data().add(self.size())) }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(self.data().add(self.size()))
    }
}

impl span_const_Local_Value {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_Local_Value_ptr {
        __wrap_iter_const_Local_Value_ptr::new(self.data().add(self.size()))
    }
}

impl span_887b {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_769d { __wrap_iter_769d::new(self.data().add(self.size())) }
}

impl span_const_OpIndex {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_OpIndex_ptr {
        __wrap_iter_const_OpIndex_ptr::new(self.data().add(self.size()))
    }
}

impl __Cr_span_const_Value_0da5d {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_const_Value_ptr_f3f47 {
        __Cr___wrap_iter_const_Value_ptr_f3f47::new(self.data().add(self.size()))
    }
}

impl __Cr_span_const_Value_b2848 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_const_Value_ptr_961c9 {
        __Cr___wrap_iter_const_Value_ptr_961c9::new(self.data().add(self.size()))
    }
}

impl span_const_ValueType {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_ValueType_ptr {
        __wrap_iter_const_ValueType_ptr::new(self.data().add(self.size()))
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data().add(self.size())) }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_MaybeLocal_Value_ptr {
        __wrap_iter_MaybeLocal_Value_ptr::new(self.data().add(self.size()))
    }
}

impl span_DirectHandle_Map {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_DirectHandle_Map_ptr {
        __wrap_iter_DirectHandle_Map_ptr::new(self.data().add(self.size()))
    }
}
