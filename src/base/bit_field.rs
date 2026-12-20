// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::Promise_PromiseState;
use crate::src::ast::ast::{
    AstNode_NodeType, CallBase_SpreadPosition, HoleCheckMode, LiteralBoilerplateBuilder_DepthKind, Literal_Type,
    ReturnStatement_Type, Suspend_OnAbruptResume,
};
use crate::src::ast::variables::{Variable_ForceHoleInitializationFlag, Variable_HoleCheckState};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{ImmutableFlag, ResizableFlag, SharedFlag};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason};
use crate::src::codegen::handler_table::HandlerTable_CatchPrediction;
use crate::src::codegen::linkage_location::LinkageLocation_LocationType;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::{
    AllocationType, CachedTieringDecision, CallFeedbackContent, ConvertReceiverMode, ExtendedMapKind,
    ExternalArrayType, InitializationFlag, IsStaticFlag, KeyedAccessStoreMode, LanguageMode, MaybeAssignedFlag,
    ParseRestriction, ScopeType, SpeculationMode, TypedArrayAccessMode, VariableAllocationInfo, VariableKind,
    VariableLocation, VariableMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::{
    ImmediateOperand_ImmediateType, InstructionOperand_Kind, LocationOperand_LocationKind,
    UnallocatedOperand_BasicPolicy, UnallocatedOperand_ExtendedPolicy, UnallocatedOperand_Lifetime,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, FlagsMode, LaneSize, MemoryAccessMode, RecordWriteMode,
    VectorLength,
};
use crate::src::compiler::backend::register_allocator::{
    TopLevelLiveRange_SlotUseKind, TopLevelLiveRange_SpillType, UsePositionHintType, UsePositionType,
};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::global_handles::{GlobalHandles_Node_State, WeaknessType};
use crate::src::heap::slot_set::SlotType;
use crate::src::ic::handler_configuration::{LoadHandler_Kind, StoreHandler_Kind};
use crate::src::json::json_parser::{EscapeKind, JsonParser_u16_JsonContinuation_Type, JsonParser_u8_JsonContinuation_Type};
use crate::src::logging::code_events::LogEventListener_CodeTag;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState_BasicBlockType;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallKnownApiFunction_Mode, CheckType, LoadType,
    NumberConversionMode, OpProperties, OpProperties_AttachedDeoptInfo, Opcode, StoreMap_Kind, Throw_Function,
    ToString_ConversionMode, ValueRepresentation,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::descriptor_array::DescriptorArray_FastIterableState;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::field_index::FieldIndex_Encoding;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_date_time_format::{JSDateTimeFormat_DateTimeStyle, JSDateTimeFormat_HourCycle};
use crate::src::objects::js_display_names::{JSDisplayNames_Fallback, JSDisplayNames_LanguageDisplay, JSDisplayNames_Style};
use crate::src::objects::js_disposable_stack::{DisposableStackState, DisposeMethodCallType, DisposeMethodHint};
use crate::src::objects::js_duration_format::{
    JSDurationFormat_Display, JSDurationFormat_FieldStyle, JSDurationFormat_Separator, JSDurationFormat_Style,
};
use crate::src::objects::js_list_format::{JSListFormat_Style, JSListFormat_Type};
use crate::src::objects::js_plural_rules::JSPluralRules_Type;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat_Numeric;
use crate::src::objects::js_segmenter::JSSegmenter_Granularity;
use crate::src::objects::literal_objects::ClassBoilerplate_ValueKind;
use crate::src::objects::name::{Name_HashFieldType, PrivateSymbolKind};
use crate::src::objects::property_details::{
    PropertyAttributes, PropertyCellType, PropertyConstness, PropertyKind, PropertyLocation, Representation_Kind,
};
use crate::src::objects::script::{Script_CompilationKind, Script_CompilationState};
use crate::src::parsing::preparser::{
    PreParserExpression_ExpressionType, PreParserExpression_Type, PreParserIdentifier_Type,
};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge_Type;
use crate::src::profiler::profile_generator::CodeEntry_CodeType;
use crate::src::regexp::regexp_ast::Lookaround_Type;
use crate::src::regexp::regexp_compiler::Trace_TriBool;
use crate::src::regexp::regexp_nodes::ParkedGrant;
use crate::src::snapshot::references::SerializerReference_SpecialValueType;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::constant_expression::ConstantExpression_Kind;
use crate::src::wasm::module_instantiate::{Promise, Suspend};
use crate::src::wasm::value_type::{Exactness, Nullability, RefTypeKind, TypeKind};
use crate::src::wasm::wasm_code_manager::WasmCode_Kind;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};

#[inline]
pub unsafe fn to_value_Operation(value: Operation) -> Operation { value }

#[inline]
pub unsafe fn to_value_bool(value: bool) -> bool { value }

#[inline]
pub unsafe fn to_value_i32(value: i32) -> i32 { value }

#[inline]
pub unsafe fn to_value_Utf8Variant(value: Utf8Variant) -> Utf8Variant { value }

#[inline]
pub unsafe fn to_value_u8(value: u8) -> u8 { value }

#[inline]
pub unsafe fn to_value_u32(value: u32) -> u32 { value }

#[inline]
pub unsafe fn to_value_usize(value: usize) -> usize { value }

#[inline]
pub unsafe fn to_value_u16(value: u16) -> u16 { value }

#[inline]
pub unsafe fn to_value_ModuleImportPhase(value: ModuleImportPhase) -> ModuleImportPhase { value }

#[inline]
pub unsafe fn to_value_PromiseState(value: Promise_PromiseState) -> Promise_PromiseState { value }

#[inline]
pub unsafe fn to_value_SideEffectType(value: SideEffectType) -> SideEffectType { value }

#[inline]
pub unsafe fn to_value_ImmutableFlag(mut value: ImmutableFlag) -> bool {
    *ImmutableFlag::base_value_2f397(&raw mut value)
}

#[inline]
pub unsafe fn to_value_ResizableFlag(mut value: ResizableFlag) -> bool {
    *ResizableFlag::base_value_a4403(&raw mut value)
}

#[inline]
pub unsafe fn to_value_SharedFlag(mut value: SharedFlag) -> bool { *SharedFlag::base_value_a8cdf(&raw mut value) }

#[inline]
pub unsafe fn to_value_AbortReason(value: AbortReason) -> AbortReason { value }

#[inline]
pub unsafe fn to_value_AllocationType(value: AllocationType) -> AllocationType { value }

#[inline]
pub unsafe fn to_value_NodeType(value: AstNode_NodeType) -> AstNode_NodeType { value }

#[inline]
pub unsafe fn to_value_AtomicMemoryOrder(value: AtomicMemoryOrder) -> AtomicMemoryOrder { value }

#[inline]
pub unsafe fn to_value_BailoutReason(value: BailoutReason) -> BailoutReason { value }

#[inline]
pub unsafe fn to_value_Builtin(value: Builtin) -> Builtin { value }

#[inline]
pub unsafe fn to_value_CachedTieringDecision(value: CachedTieringDecision) -> CachedTieringDecision { value }

#[inline]
pub unsafe fn to_value_SpreadPosition(value: CallBase_SpreadPosition) -> CallBase_SpreadPosition { value }

#[inline]
pub unsafe fn to_value_ValueKind(value: ClassBoilerplate_ValueKind) -> ClassBoilerplate_ValueKind { value }

#[inline]
pub unsafe fn to_value_CodeType(value: CodeEntry_CodeType) -> CodeEntry_CodeType { value }

#[inline]
pub unsafe fn to_value_CodeKind(value: CodeKind) -> CodeKind { value }

#[inline]
pub unsafe fn to_value_ConvertReceiverMode(value: ConvertReceiverMode) -> ConvertReceiverMode { value }

#[inline]
pub unsafe fn to_value_DeoptimizeReason(value: DeoptimizeReason) -> DeoptimizeReason { value }

#[inline]
pub unsafe fn to_value_FastIterableState(
    value: DescriptorArray_FastIterableState,
) -> DescriptorArray_FastIterableState {
    value
}

#[inline]
pub unsafe fn to_value_DisposableStackState(value: DisposableStackState) -> DisposableStackState { value }

#[inline]
pub unsafe fn to_value_DisposeMethodCallType(value: DisposeMethodCallType) -> DisposeMethodCallType { value }

#[inline]
pub unsafe fn to_value_DisposeMethodHint(value: DisposeMethodHint) -> DisposeMethodHint { value }

#[inline]
pub unsafe fn to_value_ElementsKind(value: ElementsKind) -> ElementsKind { value }

#[inline]
pub unsafe fn to_value_ExtendedMapKind(value: ExtendedMapKind) -> ExtendedMapKind { value }

#[inline]
pub unsafe fn to_value_ExternalArrayType(value: ExternalArrayType) -> ExternalArrayType { value }

#[inline]
pub unsafe fn to_value_FeedbackSlotKind(value: FeedbackSlotKind) -> FeedbackSlotKind { value }

#[inline]
pub unsafe fn to_value_Encoding(value: FieldIndex_Encoding) -> FieldIndex_Encoding { value }

#[inline]
pub unsafe fn to_value_FunctionKind(value: FunctionKind) -> FunctionKind { value }

#[inline]
pub unsafe fn to_value_FunctionSyntaxKind(value: FunctionSyntaxKind) -> FunctionSyntaxKind { value }

#[inline]
pub unsafe fn to_value_State(value: GlobalHandles_Node_State) -> GlobalHandles_Node_State { value }

#[inline]
pub unsafe fn to_value_CatchPrediction(value: HandlerTable_CatchPrediction) -> HandlerTable_CatchPrediction { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_5c8e6(value: HeapGraphEdge_Type) -> HeapGraphEdge_Type { value }

#[inline]
pub unsafe fn to_value_HoleCheckMode(value: HoleCheckMode) -> HoleCheckMode { value }

#[inline]
pub unsafe fn to_value_InitializationFlag(value: InitializationFlag) -> InitializationFlag { value }

#[inline]
pub unsafe fn to_value_InstanceType(value: InstanceType) -> InstanceType { value }

#[inline]
pub unsafe fn to_value_IsStaticFlag(value: IsStaticFlag) -> IsStaticFlag { value }

#[inline]
pub unsafe fn to_value_DateTimeStyle(value: JSDateTimeFormat_DateTimeStyle) -> JSDateTimeFormat_DateTimeStyle { value }

#[inline]
pub unsafe fn to_value_HourCycle(value: JSDateTimeFormat_HourCycle) -> JSDateTimeFormat_HourCycle { value }

#[inline]
pub unsafe fn to_value_Fallback(value: JSDisplayNames_Fallback) -> JSDisplayNames_Fallback { value }

#[inline]
pub unsafe fn to_value_LanguageDisplay(value: JSDisplayNames_LanguageDisplay) -> JSDisplayNames_LanguageDisplay {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Style_Style_21_799ff(value: JSDisplayNames_Style) -> JSDisplayNames_Style {
    value
}

#[inline]
pub unsafe fn to_value_Display(value: JSDurationFormat_Display) -> JSDurationFormat_Display { value }

#[inline]
pub unsafe fn to_value_FieldStyle(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle { value }

#[inline]
pub unsafe fn to_value_Separator(value: JSDurationFormat_Separator) -> JSDurationFormat_Separator { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Style_Style_21_fc1aa(value: JSDurationFormat_Style) -> JSDurationFormat_Style {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Style_Style_21_7ddcd(value: JSListFormat_Style) -> JSListFormat_Style { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_428fb(value: JSListFormat_Type) -> JSListFormat_Type { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_d60a1(value: JSPluralRules_Type) -> JSPluralRules_Type { value }

#[inline]
pub unsafe fn to_value_Numeric(value: JSRelativeTimeFormat_Numeric) -> JSRelativeTimeFormat_Numeric { value }

#[inline]
pub unsafe fn to_value_Granularity(value: JSSegmenter_Granularity) -> JSSegmenter_Granularity { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_cfd8d(
    value: JsonParser_u8_JsonContinuation_Type,
) -> JsonParser_u8_JsonContinuation_Type {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_88c64(
    value: JsonParser_u16_JsonContinuation_Type,
) -> JsonParser_u16_JsonContinuation_Type {
    value
}

#[inline]
pub unsafe fn to_value_KeyedAccessStoreMode(value: KeyedAccessStoreMode) -> KeyedAccessStoreMode { value }

#[inline]
pub unsafe fn to_value_LanguageMode(value: LanguageMode) -> LanguageMode { value }

#[inline]
pub unsafe fn to_value_LocationType(value: LinkageLocation_LocationType) -> LinkageLocation_LocationType { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_df5b9(value: Literal_Type) -> Literal_Type { value }

#[inline]
pub unsafe fn to_value_DepthKind(value: LiteralBoilerplateBuilder_DepthKind) -> LiteralBoilerplateBuilder_DepthKind {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_06417(value: LoadHandler_Kind) -> LoadHandler_Kind { value }

#[inline]
pub unsafe fn to_value_CodeTag(value: LogEventListener_CodeTag) -> LogEventListener_CodeTag { value }

#[inline]
pub unsafe fn to_value_MachineRepresentation(value: MachineRepresentation) -> MachineRepresentation { value }

#[inline]
pub unsafe fn to_value_MaybeAssignedFlag(value: MaybeAssignedFlag) -> MaybeAssignedFlag { value }

#[inline]
pub unsafe fn to_value_HashFieldType(value: Name_HashFieldType) -> Name_HashFieldType { value }

#[inline]
pub unsafe fn to_value_ParseRestriction(value: ParseRestriction) -> ParseRestriction { value }

#[inline]
pub unsafe fn to_value_ExpressionType(value: PreParserExpression_ExpressionType) -> PreParserExpression_ExpressionType {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_12d1f(value: PreParserExpression_Type) -> PreParserExpression_Type {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_46343(value: PreParserIdentifier_Type) -> PreParserIdentifier_Type {
    value
}

#[inline]
pub unsafe fn to_value_PrivateSymbolKind(value: PrivateSymbolKind) -> PrivateSymbolKind { value }

#[inline]
pub unsafe fn to_value_PropertyAttributes(value: PropertyAttributes) -> PropertyAttributes { value }

#[inline]
pub unsafe fn to_value_PropertyCellType(value: PropertyCellType) -> PropertyCellType { value }

#[inline]
pub unsafe fn to_value_PropertyConstness(value: PropertyConstness) -> PropertyConstness { value }

#[inline]
pub unsafe fn to_value_PropertyKind(value: PropertyKind) -> PropertyKind { value }

#[inline]
pub unsafe fn to_value_PropertyLocation(value: PropertyLocation) -> PropertyLocation { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_6f346(value: Representation_Kind) -> Representation_Kind { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_9968a(value: ReturnStatement_Type) -> ReturnStatement_Type { value }

#[inline]
pub unsafe fn to_value_ScopeType(value: ScopeType) -> ScopeType { value }

#[inline]
pub unsafe fn to_value_CompilationKind(value: Script_CompilationKind) -> Script_CompilationKind { value }

#[inline]
pub unsafe fn to_value_CompilationState(value: Script_CompilationState) -> Script_CompilationState { value }

#[inline]
pub unsafe fn to_value_SpecialValueType(
    value: SerializerReference_SpecialValueType,
) -> SerializerReference_SpecialValueType {
    value
}

#[inline]
pub unsafe fn to_value_SlotType(value: SlotType) -> SlotType { value }

#[inline]
pub unsafe fn to_value_SpeculationMode(value: SpeculationMode) -> SpeculationMode { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_b1f04(value: StoreHandler_Kind) -> StoreHandler_Kind { value }

#[inline]
pub unsafe fn to_value_OnAbruptResume(value: Suspend_OnAbruptResume) -> Suspend_OnAbruptResume { value }

#[inline]
pub unsafe fn to_value_Value(value: Token_Value) -> Token_Value { value }

#[inline]
pub unsafe fn to_value_TypedArrayAccessMode(value: TypedArrayAccessMode) -> TypedArrayAccessMode { value }

#[inline]
pub unsafe fn to_value_ForceHoleInitializationFlag(
    value: Variable_ForceHoleInitializationFlag,
) -> Variable_ForceHoleInitializationFlag {
    value
}

#[inline]
pub unsafe fn to_value_HoleCheckState(value: Variable_HoleCheckState) -> Variable_HoleCheckState { value }

#[inline]
pub unsafe fn to_value_VariableAllocationInfo(value: VariableAllocationInfo) -> VariableAllocationInfo { value }

#[inline]
pub unsafe fn to_value_VariableKind(value: VariableKind) -> VariableKind { value }

#[inline]
pub unsafe fn to_value_VariableLocation(value: VariableLocation) -> VariableLocation { value }

#[inline]
pub unsafe fn to_value_VariableMode(value: VariableMode) -> VariableMode { value }

#[inline]
pub unsafe fn to_value_WeaknessType(value: WeaknessType) -> WeaknessType { value }

#[inline]
pub unsafe fn to_value_AddressingMode(value: AddressingMode) -> AddressingMode { value }

#[inline]
pub unsafe fn to_value_ArchOpcode(value: ArchOpcode) -> ArchOpcode { value }

#[inline]
pub unsafe fn to_value_AtomicWidth(value: AtomicWidth) -> AtomicWidth { value }

#[inline]
pub unsafe fn to_value_CallFeedbackRelation(value: CallFeedbackRelation) -> CallFeedbackRelation { value }

#[inline]
pub unsafe fn to_value_FlagsCondition(value: FlagsCondition) -> FlagsCondition { value }

#[inline]
pub unsafe fn to_value_FlagsMode(value: FlagsMode) -> FlagsMode { value }

#[inline]
pub unsafe fn to_value_ImmediateType(value: ImmediateOperand_ImmediateType) -> ImmediateOperand_ImmediateType { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_c091d(value: InstructionOperand_Kind) -> InstructionOperand_Kind {
    value
}

#[inline]
pub unsafe fn to_value_LaneSize(value: LaneSize) -> LaneSize { value }

#[inline]
pub unsafe fn to_value_LocationKind(value: LocationOperand_LocationKind) -> LocationOperand_LocationKind { value }

#[inline]
pub unsafe fn to_value_MemoryAccessMode(value: MemoryAccessMode) -> MemoryAccessMode { value }

#[inline]
pub unsafe fn to_value_RecordWriteMode(value: RecordWriteMode) -> RecordWriteMode { value }

#[inline]
pub unsafe fn to_value_StackCheckKind(value: StackCheckKind) -> StackCheckKind { value }

#[inline]
pub unsafe fn to_value_SlotUseKind(value: TopLevelLiveRange_SlotUseKind) -> TopLevelLiveRange_SlotUseKind { value }

#[inline]
pub unsafe fn to_value_SpillType(value: TopLevelLiveRange_SpillType) -> TopLevelLiveRange_SpillType { value }

#[inline]
pub unsafe fn to_value_BasicPolicy(value: UnallocatedOperand_BasicPolicy) -> UnallocatedOperand_BasicPolicy { value }

#[inline]
pub unsafe fn to_value_ExtendedPolicy(value: UnallocatedOperand_ExtendedPolicy) -> UnallocatedOperand_ExtendedPolicy {
    value
}

#[inline]
pub unsafe fn to_value_Lifetime(value: UnallocatedOperand_Lifetime) -> UnallocatedOperand_Lifetime { value }

#[inline]
pub unsafe fn to_value_UsePositionHintType(value: UsePositionHintType) -> UsePositionHintType { value }

#[inline]
pub unsafe fn to_value_UsePositionType(value: UsePositionType) -> UsePositionType { value }

#[inline]
pub unsafe fn to_value_VectorLength(value: VectorLength) -> VectorLength { value }

#[inline]
pub unsafe fn to_value_AssertCondition(value: AssertCondition) -> AssertCondition { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Mode_Mode_21_41b80(
    value: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
) -> BuiltinStringPrototypeCharCodeOrCodePointAt_Mode {
    value
}

#[inline]
pub unsafe fn bitfield_detail_to_value_Mode_Mode_21_b9908(
    value: CallKnownApiFunction_Mode,
) -> CallKnownApiFunction_Mode {
    value
}

#[inline]
pub unsafe fn to_value_CheckType(value: CheckType) -> CheckType { value }

#[inline]
pub unsafe fn to_value_LoadType(value: LoadType) -> LoadType { value }

#[inline]
pub unsafe fn to_value_BasicBlockType(
    value: MergePointInterpreterFrameState_BasicBlockType,
) -> MergePointInterpreterFrameState_BasicBlockType {
    value
}

#[inline]
pub unsafe fn to_value_NumberConversionMode(value: NumberConversionMode) -> NumberConversionMode { value }

#[inline]
pub unsafe fn to_value_OpProperties(value: OpProperties) -> OpProperties { value }

#[inline]
pub unsafe fn to_value_Opcode(value: Opcode) -> Opcode { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_0a00d(value: StoreMap_Kind) -> StoreMap_Kind { value }

#[inline]
pub unsafe fn to_value_Function(value: Throw_Function) -> Throw_Function { value }

#[inline]
pub unsafe fn to_value_ConversionMode(value: ToString_ConversionMode) -> ToString_ConversionMode { value }

#[inline]
pub unsafe fn to_value_ValueRepresentation(value: ValueRepresentation) -> ValueRepresentation { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Type_Type_21_c8d16(value: Lookaround_Type) -> Lookaround_Type { value }

#[inline]
pub unsafe fn to_value_ParkedGrant(value: ParkedGrant) -> ParkedGrant { value }

#[inline]
pub unsafe fn to_value_TriBool(value: Trace_TriBool) -> Trace_TriBool { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_60d60(value: ConstantExpression_Kind) -> ConstantExpression_Kind {
    value
}

#[inline]
pub unsafe fn to_value_Exactness(value: Exactness) -> Exactness { value }

#[inline]
pub unsafe fn to_value_ExecutionTier(value: ExecutionTier) -> ExecutionTier { value }

#[inline]
pub unsafe fn to_value_ForDebugging(value: ForDebugging) -> ForDebugging { value }

#[inline]
pub unsafe fn to_value_Nullability(value: Nullability) -> Nullability { value }

#[inline]
pub unsafe fn to_value_Promise(value: Promise) -> Promise { value }

#[inline]
pub unsafe fn to_value_RefTypeKind(value: RefTypeKind) -> RefTypeKind { value }

#[inline]
pub unsafe fn to_value_Suspend(value: Suspend) -> Suspend { value }

#[inline]
pub unsafe fn to_value_TypeKind(value: TypeKind) -> TypeKind { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_Kind_Kind_21_f2ff7(value: WasmCode_Kind) -> WasmCode_Kind { value }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Operation_53_5_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_0_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_0_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_0_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_1_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_1_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_1_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_10_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_10_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_11_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_11_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_12_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_13_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_13_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_14_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_15_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_15_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_16_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_17_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_18_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_19_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_2_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_2_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_20_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_21_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_22_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_23_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_24_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_25_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_26_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_27_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_28_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_29_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_3_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_30_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_31_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_4_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_40_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_5_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_51_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_52_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_54_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_56_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_57_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_6_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_6_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_7_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_8_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_bool_9_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_13_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_5_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_0_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_1_20_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_1_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_1_30_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_1_31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_10_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_10_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_10_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_10_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_11_19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_16_10_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_2_28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_21_10_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_23_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_23_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_25_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_26_8_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_29_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_3_23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_3_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_31_16_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_32_32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_36_28_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_4_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_4_27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_4_28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_4_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_41_6_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_47_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_5_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_5_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_50_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_6_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_7_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_i32_8_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Utf8Variant_0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_0_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_0_8_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_14_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_26_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_3_5_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_48_2_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_48_8_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u8_50_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_3_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_30_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_7_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_0_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_1_30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_1_31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_11_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_12_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_13_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_17_10_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_19_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_2_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_2_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_2_30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_20_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_24_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_26_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_28_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_3_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_3_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_3_32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_30_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_30_30_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_32_20_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_4_28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_5_26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_52_11_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_53_8_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_6_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_6_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_6_11_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_6_25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_6_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_7_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_7_23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_8_23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_8_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_9_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_9_21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_0_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_0_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_0_26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_0_48_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_0_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_1_15_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_16_16_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_2_30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_2_62_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_24_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_3_61_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_usize_8_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u16_0_14_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u16_19_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u16_2_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ModuleImportPhase_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PromiseState_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SideEffectType_2_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SideEffectType_4_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ImmutableFlag_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ResizableFlag_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SharedFlag_29_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SharedFlag_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SharedFlag_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeKindField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_AbortReason_53_7_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_AllocationType_53_4_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_NodeType_0_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_AtomicMemoryOrder_27_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_BailoutReason_18_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Builtin_8_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CachedTieringDecision_4_3_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SpreadPosition_7_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CallFeedbackContent_2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ValueKind_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CodeType_29_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CodeKind_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ConvertReceiverMode_30_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_DeoptimizeReason_53_7_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FastIterableState_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_DisposableStackState_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisposeCallTypeBit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisposeHintBit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ElementsKind_0_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ElementsKind_2_6_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ElementsKind_4_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ElementsKind_9_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExtendedMapKind_0_3_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExternalArrayType_53_4_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Encoding_14_2_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FunctionKind_0_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FunctionKind_16_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FunctionSyntaxKind_7_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_State_0_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CatchPrediction_0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Type_0_3_7df2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_HoleCheckMode_12_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_InitializationFlag_12_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_InitializationFlag_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_InstanceType_20_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_InstanceType_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_IsStaticFlag_14_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_IsStaticFlag_23_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_DateTimeStyle_3_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_DateTimeStyle_6_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_HourCycle_0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Fallback_2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageDisplay_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Style_0_2_f6188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_6_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Display_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_10_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_13_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_16_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_19_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_2_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_22_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_25_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_4_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_6_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_FieldStyle_8_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Separator_28_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Style_0_2_7ba3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Style_0_2_bbfa6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_2_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Numeric_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Granularity_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Type_0_2_93e35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Type_0_2_48b36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_KeyedAccessStoreMode_6_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_0_1_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_12_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_4_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LanguageMode_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LocationType_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_7_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_DepthKind_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Kind_0_4_7db43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CodeTag_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MachineRepresentation_0_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MachineRepresentation_4_8_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MaybeAssignedFlag_13_1_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MaybeAssignedFlag_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MaybeAssignedFlag_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_MaybeAssignedFlag_55_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_HashFieldType_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ParseRestriction_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExpressionType_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Type_0_3_f1c92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_4_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PrivateSymbolKind_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyAttributes_2_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyAttributes_6_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyCellType_5_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyConstness_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyConstness_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyKind_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_PropertyLocation_5_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Kind_17_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_6_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ScopeType_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CompilationKind_0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CompilationState_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SpecialValueType_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SlotType_29_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SpeculationMode_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SpeculationMode_28_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_BitField_Kind_0_4_09084 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_OnAbruptResume_7_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Value_6_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Value_7_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Value_8_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_TypedArrayAccessMode_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_dd00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_HoleCheckState_10_2_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableAllocationInfo_12_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableAllocationInfo_7_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableKind_4_3_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableLocation_0_4_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableLocation_7_3_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableMode_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableMode_0_4_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_VariableMode_4_4_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_WeaknessType_3_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressingModeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchOpcodeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicWidthField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CallFeedbackRelation_26_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsConditionField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsModeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ImmediateType_3_2_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Kind_0_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LaneSizeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LocationKind_3_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessModeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteModeField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_StackCheckKind_23_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SlotUseKind_20_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_SpillType_24_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_BasicPolicy_35_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExtendedPolicy_36_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Lifetime_39_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_UsePositionHintType_2_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_UsePositionType_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorLengthField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_AssertCondition_60_4_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Mode_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Mode_53_2_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_CheckType_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_LoadType_53_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_BasicBlockType_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_NumberConversionMode_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_OpProperties_32_16_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_AttachedDeoptInfo_1_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Opcode_0_16_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Kind_53_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Function_53_4_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ConversionMode_53_1_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ValueRepresentation_9_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Type_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ParkedGrant_3_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_TriBool_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Kind_60_3_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsExactField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExecutionTier_0_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExecutionTier_2_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExecutionTier_3_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ExecutionTier_4_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_ForDebugging_5_2_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNullableField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Promise_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTypeKindField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Suspend_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeKindField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_Kind_0_3_u8 {
    pub _empty: u8,
}

impl BitField_Operation_53_5_usize {
    #[inline]
    pub unsafe fn to_value(value: Operation) -> Operation { to_value_Operation(value) }
}

impl BitField_bool_0_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_0_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_0_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_0_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_1_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_1_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_1_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_10_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_10_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_11_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_11_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_12_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_13_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_13_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_14_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_15_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_16_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_17_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_18_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_19_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_2_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_2_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_2_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_20_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_21_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_22_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_23_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_24_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_25_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_26_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_27_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_28_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_29_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_3_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_3_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_30_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_31_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_4_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_4_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_40_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_5_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_5_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_51_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_52_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_54_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_56_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_57_1_usize {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_6_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_6_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_7_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_7_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_8_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_8_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_9_1 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_bool_9_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: bool) -> bool { to_value_bool(value) }
}

impl BitField_i32_0_10 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_11 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_13_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_2 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_29 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_5_u8 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_0_5 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_1_20_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_1_3 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_1_30_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_10_10 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_10_11 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_10_20 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_10_4 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_11_19 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_16_10_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_2_28 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_21_10_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_23_2 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_23_9 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_25_7 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_26_8_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_29_3 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_3_23 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_3_29 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_31_16_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_4_20 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_4_27 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_4_28 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_4_3 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_41_6_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_47_3_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_5_4 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_5_5 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_50_3_usize {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_6_6 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_7_3 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_i32_8_6 {
    #[inline]
    pub unsafe fn to_value(value: i32) -> i32 { to_value_i32(value) }
}

impl BitField_Utf8Variant_0_3 {
    #[inline]
    pub unsafe fn to_value(value: Utf8Variant) -> Utf8Variant { to_value_Utf8Variant(value) }
}

impl BitField_u8_0_1_usize {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_0_8_u16 {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_14_6 {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_26_6 {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_3_5_u8 {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_48_2_usize {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_48_8_usize {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u8_50_1_usize {
    #[inline]
    pub unsafe fn to_value(value: u8) -> u8 { to_value_u8(value) }
}

impl BitField_u32_0_12 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_24 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_29 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_3_u8 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_3_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_30 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_30_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_31 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_32_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_4 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_7_u8 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_0_8 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_1_30 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_1_31 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_11_20 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_12_18 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_13_5 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_15_15 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_16_16 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_17_10_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_19_11 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_2_29 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_2_30 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_20_11 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_24_4 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_28_4 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_3_3_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_3_32_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_30_2 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_30_30_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_4_28 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_5_26 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_53_8_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_6_10 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_6_11 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_6_11_usize {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_6_25 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_6_3 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_7_16 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_7_23 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_8_23 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_8_24 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_9_10 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_u32_9_21 {
    #[inline]
    pub unsafe fn to_value(value: u32) -> u32 { to_value_u32(value) }
}

impl BitField_usize_0_15 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_0_16 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_0_26 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_0_48_usize {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_0_8 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_1_15_u16 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_16_16_usize {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_2_30 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_2_62_usize {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_24_6 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_8_16 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_usize_8_24 {
    #[inline]
    pub unsafe fn to_value(value: usize) -> usize { to_value_usize(value) }
}

impl BitField_u16_0_14_u16 {
    #[inline]
    pub unsafe fn to_value(value: u16) -> u16 { to_value_u16(value) }
}

impl BitField_u16_19_11 {
    #[inline]
    pub unsafe fn to_value(value: u16) -> u16 { to_value_u16(value) }
}

impl BitField_u16_2_16 {
    #[inline]
    pub unsafe fn to_value(value: u16) -> u16 { to_value_u16(value) }
}

impl BitField_ModuleImportPhase_0_2 {
    #[inline]
    pub unsafe fn to_value(value: ModuleImportPhase) -> ModuleImportPhase { to_value_ModuleImportPhase(value) }
}

impl BitField_PromiseState_0_2 {
    #[inline]
    pub unsafe fn to_value(value: Promise_PromiseState) -> Promise_PromiseState { to_value_PromiseState(value) }
}

impl BitField_SideEffectType_2_2 {
    #[inline]
    pub unsafe fn to_value(value: SideEffectType) -> SideEffectType { to_value_SideEffectType(value) }
}

impl BitField_SideEffectType_4_2 {
    #[inline]
    pub unsafe fn to_value(value: SideEffectType) -> SideEffectType { to_value_SideEffectType(value) }
}

impl BitField_ImmutableFlag_5_1 {
    #[inline]
    pub unsafe fn to_value(value: ImmutableFlag) -> bool { to_value_ImmutableFlag(value) }
}

impl BitField_ResizableFlag_4_1 {
    #[inline]
    pub unsafe fn to_value(value: ResizableFlag) -> bool { to_value_ResizableFlag(value) }
}

impl BitField_SharedFlag_29_1 {
    #[inline]
    pub unsafe fn to_value(value: SharedFlag) -> bool { to_value_SharedFlag(value) }
}

impl BitField_SharedFlag_3_1 {
    #[inline]
    pub unsafe fn to_value(value: SharedFlag) -> bool { to_value_SharedFlag(value) }
}

impl BitField_SharedFlag_5_1 {
    #[inline]
    pub unsafe fn to_value(value: SharedFlag) -> bool { to_value_SharedFlag(value) }
}

impl BitField_AbortReason_53_7_usize {
    #[inline]
    pub unsafe fn to_value(value: AbortReason) -> AbortReason { to_value_AbortReason(value) }
}

impl BitField_AllocationType_53_4_usize {
    #[inline]
    pub unsafe fn to_value(value: AllocationType) -> AllocationType { to_value_AllocationType(value) }
}

impl BitField_NodeType_0_6 {
    #[inline]
    pub unsafe fn to_value(value: AstNode_NodeType) -> AstNode_NodeType { to_value_NodeType(value) }
}

impl BitField_AtomicMemoryOrder_27_1 {
    #[inline]
    pub unsafe fn to_value(value: AtomicMemoryOrder) -> AtomicMemoryOrder { to_value_AtomicMemoryOrder(value) }
}

impl BitField_BailoutReason_18_4 {
    #[inline]
    pub unsafe fn to_value(value: BailoutReason) -> BailoutReason { to_value_BailoutReason(value) }
}

impl BitField_Builtin_8_20 {
    #[inline]
    pub unsafe fn to_value(value: Builtin) -> Builtin { to_value_Builtin(value) }
}

impl BitField_CachedTieringDecision_4_3_u8 {
    #[inline]
    pub unsafe fn to_value(value: CachedTieringDecision) -> CachedTieringDecision {
        to_value_CachedTieringDecision(value)
    }
}

impl BitField_SpreadPosition_7_2 {
    #[inline]
    pub unsafe fn to_value(value: CallBase_SpreadPosition) -> CallBase_SpreadPosition { to_value_SpreadPosition(value) }
}

impl BitField_ValueKind_0_2 {
    #[inline]
    pub unsafe fn to_value(value: ClassBoilerplate_ValueKind) -> ClassBoilerplate_ValueKind {
        to_value_ValueKind(value)
    }
}

impl BitField_CodeType_29_2 {
    #[inline]
    pub unsafe fn to_value(value: CodeEntry_CodeType) -> CodeEntry_CodeType { to_value_CodeType(value) }
}

impl BitField_CodeKind_0_4 {
    #[inline]
    pub unsafe fn to_value(value: CodeKind) -> CodeKind { to_value_CodeKind(value) }
}

impl BitField_ConvertReceiverMode_30_2 {
    #[inline]
    pub unsafe fn to_value(value: ConvertReceiverMode) -> ConvertReceiverMode { to_value_ConvertReceiverMode(value) }
}

impl BitField_DeoptimizeReason_53_7_usize {
    #[inline]
    pub unsafe fn to_value(value: DeoptimizeReason) -> DeoptimizeReason { to_value_DeoptimizeReason(value) }
}

impl BitField_FastIterableState_0_2 {
    #[inline]
    pub unsafe fn to_value(value: DescriptorArray_FastIterableState) -> DescriptorArray_FastIterableState {
        to_value_FastIterableState(value)
    }
}

impl BitField_DisposableStackState_0_1 {
    #[inline]
    pub unsafe fn to_value(value: DisposableStackState) -> DisposableStackState { to_value_DisposableStackState(value) }
}

impl DisposeCallTypeBit {
    #[inline]
    pub unsafe fn to_value(value: DisposeMethodCallType) -> DisposeMethodCallType {
        to_value_DisposeMethodCallType(value)
    }
}

impl DisposeHintBit {
    #[inline]
    pub unsafe fn to_value(value: DisposeMethodHint) -> DisposeMethodHint { to_value_DisposeMethodHint(value) }
}

impl BitField_ElementsKind_0_6 {
    #[inline]
    pub unsafe fn to_value(value: ElementsKind) -> ElementsKind { to_value_ElementsKind(value) }
}

impl BitField_ElementsKind_2_6_u8 {
    #[inline]
    pub unsafe fn to_value(value: ElementsKind) -> ElementsKind { to_value_ElementsKind(value) }
}

impl BitField_ElementsKind_4_3 {
    #[inline]
    pub unsafe fn to_value(value: ElementsKind) -> ElementsKind { to_value_ElementsKind(value) }
}

impl BitField_ElementsKind_9_8 {
    #[inline]
    pub unsafe fn to_value(value: ElementsKind) -> ElementsKind { to_value_ElementsKind(value) }
}

impl BitField_ExtendedMapKind_0_3_u8 {
    #[inline]
    pub unsafe fn to_value(value: ExtendedMapKind) -> ExtendedMapKind { to_value_ExtendedMapKind(value) }
}

impl BitField_ExternalArrayType_53_4_usize {
    #[inline]
    pub unsafe fn to_value(value: ExternalArrayType) -> ExternalArrayType { to_value_ExternalArrayType(value) }
}

impl BitField_Encoding_14_2_usize {
    #[inline]
    pub unsafe fn to_value(value: FieldIndex_Encoding) -> FieldIndex_Encoding { to_value_Encoding(value) }
}

impl BitField_FunctionKind_0_5 {
    #[inline]
    pub unsafe fn to_value(value: FunctionKind) -> FunctionKind { to_value_FunctionKind(value) }
}

impl BitField_FunctionKind_16_5 {
    #[inline]
    pub unsafe fn to_value(value: FunctionKind) -> FunctionKind { to_value_FunctionKind(value) }
}

impl BitField_FunctionSyntaxKind_7_3 {
    #[inline]
    pub unsafe fn to_value(value: FunctionSyntaxKind) -> FunctionSyntaxKind { to_value_FunctionSyntaxKind(value) }
}

impl BitField_State_0_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: GlobalHandles_Node_State) -> GlobalHandles_Node_State { to_value_State(value) }
}

impl BitField_CatchPrediction_0_3 {
    #[inline]
    pub unsafe fn to_value(value: HandlerTable_CatchPrediction) -> HandlerTable_CatchPrediction {
        to_value_CatchPrediction(value)
    }
}

impl base_BitField_Type_0_3_7df2b {
    #[inline]
    pub unsafe fn to_value(value: HeapGraphEdge_Type) -> HeapGraphEdge_Type {
        bitfield_detail_to_value_Type_Type_21_5c8e6(value)
    }
}

impl BitField_HoleCheckMode_12_1 {
    #[inline]
    pub unsafe fn to_value(value: HoleCheckMode) -> HoleCheckMode { to_value_HoleCheckMode(value) }
}

impl BitField_InitializationFlag_12_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: InitializationFlag) -> InitializationFlag { to_value_InitializationFlag(value) }
}

impl BitField_InitializationFlag_4_1 {
    #[inline]
    pub unsafe fn to_value(value: InitializationFlag) -> InitializationFlag { to_value_InitializationFlag(value) }
}

impl BitField_InstanceType_20_12 {
    #[inline]
    pub unsafe fn to_value(value: InstanceType) -> InstanceType { to_value_InstanceType(value) }
}

impl BitField_InstanceType_8_12 {
    #[inline]
    pub unsafe fn to_value(value: InstanceType) -> InstanceType { to_value_InstanceType(value) }
}

impl BitField_IsStaticFlag_14_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: IsStaticFlag) -> IsStaticFlag { to_value_IsStaticFlag(value) }
}

impl BitField_IsStaticFlag_23_1 {
    #[inline]
    pub unsafe fn to_value(value: IsStaticFlag) -> IsStaticFlag { to_value_IsStaticFlag(value) }
}

impl BitField_DateTimeStyle_3_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDateTimeFormat_DateTimeStyle) -> JSDateTimeFormat_DateTimeStyle {
        to_value_DateTimeStyle(value)
    }
}

impl BitField_DateTimeStyle_6_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDateTimeFormat_DateTimeStyle) -> JSDateTimeFormat_DateTimeStyle {
        to_value_DateTimeStyle(value)
    }
}

impl BitField_HourCycle_0_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDateTimeFormat_HourCycle) -> JSDateTimeFormat_HourCycle {
        to_value_HourCycle(value)
    }
}

impl BitField_Fallback_2_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDisplayNames_Fallback) -> JSDisplayNames_Fallback { to_value_Fallback(value) }
}

impl BitField_LanguageDisplay_3_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDisplayNames_LanguageDisplay) -> JSDisplayNames_LanguageDisplay {
        to_value_LanguageDisplay(value)
    }
}

impl base_BitField_Style_0_2_f6188 {
    #[inline]
    pub unsafe fn to_value(value: JSDisplayNames_Style) -> JSDisplayNames_Style {
        bitfield_detail_to_value_Style_Style_21_799ff(value)
    }
}

impl BitField_Display_0_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_1_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_2_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_3_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_4_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_5_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_6_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_7_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_8_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_Display_9_1 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Display) -> JSDurationFormat_Display { to_value_Display(value) }
}

impl BitField_FieldStyle_10_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_13_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_16_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_19_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_2_2 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_22_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_25_3 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_4_2 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_6_2 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_FieldStyle_8_2 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_FieldStyle) -> JSDurationFormat_FieldStyle {
        to_value_FieldStyle(value)
    }
}

impl BitField_Separator_28_2 {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Separator) -> JSDurationFormat_Separator {
        to_value_Separator(value)
    }
}

impl base_BitField_Style_0_2_7ba3b {
    #[inline]
    pub unsafe fn to_value(value: JSDurationFormat_Style) -> JSDurationFormat_Style {
        bitfield_detail_to_value_Style_Style_21_fc1aa(value)
    }
}

impl base_BitField_Style_0_2_bbfa6 {
    #[inline]
    pub unsafe fn to_value(value: JSListFormat_Style) -> JSListFormat_Style {
        bitfield_detail_to_value_Style_Style_21_7ddcd(value)
    }
}

impl BitField_Type_2_2 {
    #[inline]
    pub unsafe fn to_value(value: JSListFormat_Type) -> JSListFormat_Type {
        bitfield_detail_to_value_Type_Type_21_428fb(value)
    }
}

impl BitField_Type_0_1 {
    #[inline]
    pub unsafe fn to_value(value: JSPluralRules_Type) -> JSPluralRules_Type {
        bitfield_detail_to_value_Type_Type_21_d60a1(value)
    }
}

impl BitField_Numeric_0_1 {
    #[inline]
    pub unsafe fn to_value(value: JSRelativeTimeFormat_Numeric) -> JSRelativeTimeFormat_Numeric {
        to_value_Numeric(value)
    }
}

impl BitField_Granularity_0_2 {
    #[inline]
    pub unsafe fn to_value(value: JSSegmenter_Granularity) -> JSSegmenter_Granularity { to_value_Granularity(value) }
}

impl base_BitField_Type_0_2_93e35 {
    #[inline]
    pub unsafe fn to_value(value: JsonParser_u8_JsonContinuation_Type) -> JsonParser_u8_JsonContinuation_Type {
        bitfield_detail_to_value_Type_Type_21_cfd8d(value)
    }
}

impl base_BitField_Type_0_2_48b36 {
    #[inline]
    pub unsafe fn to_value(value: JsonParser_u16_JsonContinuation_Type) -> JsonParser_u16_JsonContinuation_Type {
        bitfield_detail_to_value_Type_Type_21_88c64(value)
    }
}

impl BitField_KeyedAccessStoreMode_6_2 {
    #[inline]
    pub unsafe fn to_value(value: KeyedAccessStoreMode) -> KeyedAccessStoreMode { to_value_KeyedAccessStoreMode(value) }
}

impl BitField_LanguageMode_0_1_u8 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LanguageMode_0_1 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LanguageMode_12_1 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LanguageMode_4_1 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LanguageMode_5_1 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LanguageMode_7_1 {
    #[inline]
    pub unsafe fn to_value(value: LanguageMode) -> LanguageMode { to_value_LanguageMode(value) }
}

impl BitField_LocationType_0_1 {
    #[inline]
    pub unsafe fn to_value(value: LinkageLocation_LocationType) -> LinkageLocation_LocationType {
        to_value_LocationType(value)
    }
}

impl BitField_Type_7_4 {
    #[inline]
    pub unsafe fn to_value(value: Literal_Type) -> Literal_Type { bitfield_detail_to_value_Type_Type_21_df5b9(value) }
}

impl BitField_DepthKind_0_2 {
    #[inline]
    pub unsafe fn to_value(value: LiteralBoilerplateBuilder_DepthKind) -> LiteralBoilerplateBuilder_DepthKind {
        to_value_DepthKind(value)
    }
}

impl base_BitField_Kind_0_4_7db43 {
    #[inline]
    pub unsafe fn to_value(value: LoadHandler_Kind) -> LoadHandler_Kind {
        bitfield_detail_to_value_Kind_Kind_21_06417(value)
    }
}

impl BitField_CodeTag_0_4 {
    #[inline]
    pub unsafe fn to_value(value: LogEventListener_CodeTag) -> LogEventListener_CodeTag { to_value_CodeTag(value) }
}

impl BitField_MachineRepresentation_0_5 {
    #[inline]
    pub unsafe fn to_value(value: MachineRepresentation) -> MachineRepresentation {
        to_value_MachineRepresentation(value)
    }
}

impl BitField_MachineRepresentation_4_8_usize {
    #[inline]
    pub unsafe fn to_value(value: MachineRepresentation) -> MachineRepresentation {
        to_value_MachineRepresentation(value)
    }
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    #[inline]
    pub unsafe fn to_value(value: MaybeAssignedFlag) -> MaybeAssignedFlag { to_value_MaybeAssignedFlag(value) }
}

impl BitField_MaybeAssignedFlag_5_1 {
    #[inline]
    pub unsafe fn to_value(value: MaybeAssignedFlag) -> MaybeAssignedFlag { to_value_MaybeAssignedFlag(value) }
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: MaybeAssignedFlag) -> MaybeAssignedFlag { to_value_MaybeAssignedFlag(value) }
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    #[inline]
    pub unsafe fn to_value(value: MaybeAssignedFlag) -> MaybeAssignedFlag { to_value_MaybeAssignedFlag(value) }
}

impl BitField_HashFieldType_0_2 {
    #[inline]
    pub unsafe fn to_value(value: Name_HashFieldType) -> Name_HashFieldType { to_value_HashFieldType(value) }
}

impl BitField_ParseRestriction_5_1 {
    #[inline]
    pub unsafe fn to_value(value: ParseRestriction) -> ParseRestriction { to_value_ParseRestriction(value) }
}

impl BitField_ExpressionType_4_4 {
    #[inline]
    pub unsafe fn to_value(value: PreParserExpression_ExpressionType) -> PreParserExpression_ExpressionType {
        to_value_ExpressionType(value)
    }
}

impl base_BitField_Type_0_3_f1c92 {
    #[inline]
    pub unsafe fn to_value(value: PreParserExpression_Type) -> PreParserExpression_Type {
        bitfield_detail_to_value_Type_Type_21_12d1f(value)
    }
}

impl BitField_Type_4_8 {
    #[inline]
    pub unsafe fn to_value(value: PreParserIdentifier_Type) -> PreParserIdentifier_Type {
        bitfield_detail_to_value_Type_Type_21_46343(value)
    }
}

impl BitField_PrivateSymbolKind_0_2 {
    #[inline]
    pub unsafe fn to_value(value: PrivateSymbolKind) -> PrivateSymbolKind { to_value_PrivateSymbolKind(value) }
}

impl BitField_PropertyAttributes_2_3 {
    #[inline]
    pub unsafe fn to_value(value: PropertyAttributes) -> PropertyAttributes { to_value_PropertyAttributes(value) }
}

impl BitField_PropertyAttributes_6_3 {
    #[inline]
    pub unsafe fn to_value(value: PropertyAttributes) -> PropertyAttributes { to_value_PropertyAttributes(value) }
}

impl BitField_PropertyCellType_5_3 {
    #[inline]
    pub unsafe fn to_value(value: PropertyCellType) -> PropertyCellType { to_value_PropertyCellType(value) }
}

impl BitField_PropertyConstness_1_1 {
    #[inline]
    pub unsafe fn to_value(value: PropertyConstness) -> PropertyConstness { to_value_PropertyConstness(value) }
}

impl BitField_PropertyConstness_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: PropertyConstness) -> PropertyConstness { to_value_PropertyConstness(value) }
}

impl BitField_PropertyKind_0_1 {
    #[inline]
    pub unsafe fn to_value(value: PropertyKind) -> PropertyKind { to_value_PropertyKind(value) }
}

impl BitField_PropertyLocation_5_1 {
    #[inline]
    pub unsafe fn to_value(value: PropertyLocation) -> PropertyLocation { to_value_PropertyLocation(value) }
}

impl BitField_Kind_17_3 {
    #[inline]
    pub unsafe fn to_value(value: Representation_Kind) -> Representation_Kind {
        bitfield_detail_to_value_Kind_Kind_21_6f346(value)
    }
}

impl BitField_Type_6_2 {
    #[inline]
    pub unsafe fn to_value(value: ReturnStatement_Type) -> ReturnStatement_Type {
        bitfield_detail_to_value_Type_Type_21_9968a(value)
    }
}

impl BitField_ScopeType_0_4 {
    #[inline]
    pub unsafe fn to_value(value: ScopeType) -> ScopeType { to_value_ScopeType(value) }
}

impl BitField_CompilationKind_0_3 {
    #[inline]
    pub unsafe fn to_value(value: Script_CompilationKind) -> Script_CompilationKind { to_value_CompilationKind(value) }
}

impl BitField_CompilationState_3_1 {
    #[inline]
    pub unsafe fn to_value(value: Script_CompilationState) -> Script_CompilationState {
        to_value_CompilationState(value)
    }
}

impl BitField_SpecialValueType_0_2 {
    #[inline]
    pub unsafe fn to_value(value: SerializerReference_SpecialValueType) -> SerializerReference_SpecialValueType {
        to_value_SpecialValueType(value)
    }
}

impl BitField_SlotType_29_3 {
    #[inline]
    pub unsafe fn to_value(value: SlotType) -> SlotType { to_value_SlotType(value) }
}

impl BitField_SpeculationMode_0_2 {
    #[inline]
    pub unsafe fn to_value(value: SpeculationMode) -> SpeculationMode { to_value_SpeculationMode(value) }
}

impl BitField_SpeculationMode_28_2 {
    #[inline]
    pub unsafe fn to_value(value: SpeculationMode) -> SpeculationMode { to_value_SpeculationMode(value) }
}

impl base_BitField_Kind_0_4_09084 {
    #[inline]
    pub unsafe fn to_value(value: StoreHandler_Kind) -> StoreHandler_Kind {
        bitfield_detail_to_value_Kind_Kind_21_b1f04(value)
    }
}

impl BitField_OnAbruptResume_7_1 {
    #[inline]
    pub unsafe fn to_value(value: Suspend_OnAbruptResume) -> Suspend_OnAbruptResume { to_value_OnAbruptResume(value) }
}

impl BitField_Value_6_8 {
    #[inline]
    pub unsafe fn to_value(value: Token_Value) -> Token_Value { to_value_Value(value) }
}

impl BitField_Value_7_7 {
    #[inline]
    pub unsafe fn to_value(value: Token_Value) -> Token_Value { to_value_Value(value) }
}

impl BitField_Value_8_7 {
    #[inline]
    pub unsafe fn to_value(value: Token_Value) -> Token_Value { to_value_Value(value) }
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: TypedArrayAccessMode) -> TypedArrayAccessMode { to_value_TypedArrayAccessMode(value) }
}

impl BitField_dd00 {
    #[inline]
    pub unsafe fn to_value(value: Variable_ForceHoleInitializationFlag) -> Variable_ForceHoleInitializationFlag {
        to_value_ForceHoleInitializationFlag(value)
    }
}

impl BitField_HoleCheckState_10_2_u16 {
    #[inline]
    pub unsafe fn to_value(value: Variable_HoleCheckState) -> Variable_HoleCheckState { to_value_HoleCheckState(value) }
}

impl BitField_VariableAllocationInfo_12_2 {
    #[inline]
    pub unsafe fn to_value(value: VariableAllocationInfo) -> VariableAllocationInfo {
        to_value_VariableAllocationInfo(value)
    }
}

impl BitField_VariableAllocationInfo_7_2 {
    #[inline]
    pub unsafe fn to_value(value: VariableAllocationInfo) -> VariableAllocationInfo {
        to_value_VariableAllocationInfo(value)
    }
}

impl BitField_VariableKind_4_3_u16 {
    #[inline]
    pub unsafe fn to_value(value: VariableKind) -> VariableKind { to_value_VariableKind(value) }
}

impl BitField_VariableLocation_0_4_u16 {
    #[inline]
    pub unsafe fn to_value(value: VariableLocation) -> VariableLocation { to_value_VariableLocation(value) }
}

impl BitField_VariableLocation_7_3_u16 {
    #[inline]
    pub unsafe fn to_value(value: VariableLocation) -> VariableLocation { to_value_VariableLocation(value) }
}

impl BitField_VariableMode_0_4 {
    #[inline]
    pub unsafe fn to_value(value: VariableMode) -> VariableMode { to_value_VariableMode(value) }
}

impl BitField_VariableMode_0_4_u16 {
    #[inline]
    pub unsafe fn to_value(value: VariableMode) -> VariableMode { to_value_VariableMode(value) }
}

impl BitField_VariableMode_4_4_u16 {
    #[inline]
    pub unsafe fn to_value(value: VariableMode) -> VariableMode { to_value_VariableMode(value) }
}

impl BitField_WeaknessType_3_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: WeaknessType) -> WeaknessType { to_value_WeaknessType(value) }
}

impl AddressingModeField {
    #[inline]
    pub unsafe fn to_value(value: AddressingMode) -> AddressingMode { to_value_AddressingMode(value) }
}

impl ArchOpcodeField {
    #[inline]
    pub unsafe fn to_value(value: ArchOpcode) -> ArchOpcode { to_value_ArchOpcode(value) }
}

impl AtomicWidthField {
    #[inline]
    pub unsafe fn to_value(value: AtomicWidth) -> AtomicWidth { to_value_AtomicWidth(value) }
}

impl BitField_CallFeedbackRelation_26_2 {
    #[inline]
    pub unsafe fn to_value(value: CallFeedbackRelation) -> CallFeedbackRelation { to_value_CallFeedbackRelation(value) }
}

impl FlagsConditionField {
    #[inline]
    pub unsafe fn to_value(value: FlagsCondition) -> FlagsCondition { to_value_FlagsCondition(value) }
}

impl FlagsModeField {
    #[inline]
    pub unsafe fn to_value(value: FlagsMode) -> FlagsMode { to_value_FlagsMode(value) }
}

impl BitField_ImmediateType_3_2_usize {
    #[inline]
    pub unsafe fn to_value(value: ImmediateOperand_ImmediateType) -> ImmediateOperand_ImmediateType {
        to_value_ImmediateType(value)
    }
}

impl BitField_Kind_0_3_usize {
    #[inline]
    pub unsafe fn to_value(value: InstructionOperand_Kind) -> InstructionOperand_Kind {
        bitfield_detail_to_value_Kind_Kind_21_c091d(value)
    }
}

impl LaneSizeField {
    #[inline]
    pub unsafe fn to_value(value: LaneSize) -> LaneSize { to_value_LaneSize(value) }
}

impl BitField_LocationKind_3_1_usize {
    #[inline]
    pub unsafe fn to_value(value: LocationOperand_LocationKind) -> LocationOperand_LocationKind {
        to_value_LocationKind(value)
    }
}

impl AccessModeField {
    #[inline]
    pub unsafe fn to_value(value: MemoryAccessMode) -> MemoryAccessMode { to_value_MemoryAccessMode(value) }
}

impl RecordWriteModeField {
    #[inline]
    pub unsafe fn to_value(value: RecordWriteMode) -> RecordWriteMode { to_value_RecordWriteMode(value) }
}

impl BitField_StackCheckKind_23_2 {
    #[inline]
    pub unsafe fn to_value(value: StackCheckKind) -> StackCheckKind { to_value_StackCheckKind(value) }
}

impl BitField_SlotUseKind_20_2 {
    #[inline]
    pub unsafe fn to_value(value: TopLevelLiveRange_SlotUseKind) -> TopLevelLiveRange_SlotUseKind {
        to_value_SlotUseKind(value)
    }
}

impl BitField_SpillType_24_2 {
    #[inline]
    pub unsafe fn to_value(value: TopLevelLiveRange_SpillType) -> TopLevelLiveRange_SpillType {
        to_value_SpillType(value)
    }
}

impl BitField_BasicPolicy_35_1_usize {
    #[inline]
    pub unsafe fn to_value(value: UnallocatedOperand_BasicPolicy) -> UnallocatedOperand_BasicPolicy {
        to_value_BasicPolicy(value)
    }
}

impl BitField_ExtendedPolicy_36_3_usize {
    #[inline]
    pub unsafe fn to_value(value: UnallocatedOperand_ExtendedPolicy) -> UnallocatedOperand_ExtendedPolicy {
        to_value_ExtendedPolicy(value)
    }
}

impl BitField_Lifetime_39_1_usize {
    #[inline]
    pub unsafe fn to_value(value: UnallocatedOperand_Lifetime) -> UnallocatedOperand_Lifetime {
        to_value_Lifetime(value)
    }
}

impl BitField_UsePositionHintType_2_3 {
    #[inline]
    pub unsafe fn to_value(value: UsePositionHintType) -> UsePositionHintType { to_value_UsePositionHintType(value) }
}

impl BitField_UsePositionType_0_2 {
    #[inline]
    pub unsafe fn to_value(value: UsePositionType) -> UsePositionType { to_value_UsePositionType(value) }
}

impl VectorLengthField {
    #[inline]
    pub unsafe fn to_value(value: VectorLength) -> VectorLength { to_value_VectorLength(value) }
}

impl BitField_AssertCondition_60_4_usize {
    #[inline]
    pub unsafe fn to_value(value: AssertCondition) -> AssertCondition { to_value_AssertCondition(value) }
}

impl BitField_Mode_53_1_usize {
    #[inline]
    pub unsafe fn to_value(
        value: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    ) -> BuiltinStringPrototypeCharCodeOrCodePointAt_Mode {
        bitfield_detail_to_value_Mode_Mode_21_41b80(value)
    }
}

impl BitField_Mode_53_2_usize {
    #[inline]
    pub unsafe fn to_value(value: CallKnownApiFunction_Mode) -> CallKnownApiFunction_Mode {
        bitfield_detail_to_value_Mode_Mode_21_b9908(value)
    }
}

impl BitField_CheckType_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: CheckType) -> CheckType { to_value_CheckType(value) }
}

impl BitField_LoadType_53_3_usize {
    #[inline]
    pub unsafe fn to_value(value: LoadType) -> LoadType { to_value_LoadType(value) }
}

impl BitField_BasicBlockType_0_2 {
    #[inline]
    pub unsafe fn to_value(
        value: MergePointInterpreterFrameState_BasicBlockType,
    ) -> MergePointInterpreterFrameState_BasicBlockType {
        to_value_BasicBlockType(value)
    }
}

impl BitField_NumberConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: NumberConversionMode) -> NumberConversionMode { to_value_NumberConversionMode(value) }
}

impl BitField_OpProperties_32_16_usize {
    #[inline]
    pub unsafe fn to_value(value: OpProperties) -> OpProperties { to_value_OpProperties(value) }
}

impl BitField_Opcode_0_16_usize {
    #[inline]
    pub unsafe fn to_value(value: Opcode) -> Opcode { to_value_Opcode(value) }
}

impl BitField_Kind_53_3_usize {
    #[inline]
    pub unsafe fn to_value(value: StoreMap_Kind) -> StoreMap_Kind { bitfield_detail_to_value_Kind_Kind_21_0a00d(value) }
}

impl BitField_Function_53_4_usize {
    #[inline]
    pub unsafe fn to_value(value: Throw_Function) -> Throw_Function { to_value_Function(value) }
}

impl BitField_ConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn to_value(value: ToString_ConversionMode) -> ToString_ConversionMode { to_value_ConversionMode(value) }
}

impl BitField_ValueRepresentation_9_4 {
    #[inline]
    pub unsafe fn to_value(value: ValueRepresentation) -> ValueRepresentation { to_value_ValueRepresentation(value) }
}

impl BitField_Type_1_1 {
    #[inline]
    pub unsafe fn to_value(value: Lookaround_Type) -> Lookaround_Type {
        bitfield_detail_to_value_Type_Type_21_c8d16(value)
    }
}

impl BitField_ParkedGrant_3_2 {
    #[inline]
    pub unsafe fn to_value(value: ParkedGrant) -> ParkedGrant { to_value_ParkedGrant(value) }
}

impl BitField_TriBool_0_2 {
    #[inline]
    pub unsafe fn to_value(value: Trace_TriBool) -> Trace_TriBool { to_value_TriBool(value) }
}

impl BitField_Kind_60_3_usize {
    #[inline]
    pub unsafe fn to_value(value: ConstantExpression_Kind) -> ConstantExpression_Kind {
        bitfield_detail_to_value_Kind_Kind_21_60d60(value)
    }
}

impl IsExactField {
    #[inline]
    pub unsafe fn to_value(value: Exactness) -> Exactness { to_value_Exactness(value) }
}

impl BitField_ExecutionTier_0_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: ExecutionTier) -> ExecutionTier { to_value_ExecutionTier(value) }
}

impl BitField_ExecutionTier_2_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: ExecutionTier) -> ExecutionTier { to_value_ExecutionTier(value) }
}

impl BitField_ExecutionTier_3_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: ExecutionTier) -> ExecutionTier { to_value_ExecutionTier(value) }
}

impl BitField_ExecutionTier_4_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: ExecutionTier) -> ExecutionTier { to_value_ExecutionTier(value) }
}

impl BitField_ForDebugging_5_2_u8 {
    #[inline]
    pub unsafe fn to_value(value: ForDebugging) -> ForDebugging { to_value_ForDebugging(value) }
}

impl IsNullableField {
    #[inline]
    pub unsafe fn to_value(value: Nullability) -> Nullability { to_value_Nullability(value) }
}

impl BitField_Promise_1_1 {
    #[inline]
    pub unsafe fn to_value(value: Promise) -> Promise { to_value_Promise(value) }
}

impl RefTypeKindField {
    #[inline]
    pub unsafe fn to_value(value: RefTypeKind) -> RefTypeKind { to_value_RefTypeKind(value) }
}

impl BitField_Suspend_0_1 {
    #[inline]
    pub unsafe fn to_value(value: Suspend) -> Suspend { to_value_Suspend(value) }
}

impl TypeKindField {
    #[inline]
    pub unsafe fn to_value(value: TypeKind) -> TypeKind { to_value_TypeKind(value) }
}

impl BitField_Kind_0_3_u8 {
    #[inline]
    pub unsafe fn to_value(value: WasmCode_Kind) -> WasmCode_Kind { bitfield_detail_to_value_Kind_Kind_21_f2ff7(value) }
}

impl BitField_Operation_53_5_usize {
    // A type U mask of bit field.  To use all bits of a type U of x bits
    // in a bitfield without compiler warnings we have to compute 2^x
    // without using a shift count of x in the computation.
    pub const kShift: i32 = 53;
}

impl BitField_bool_0_1_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_bool_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_bool_0_1_usize {
    pub const kShift: i32 = 0;
}

impl BitField_bool_0_1_u16 {
    pub const kShift: i32 = 0;
}

impl BitField_bool_1_1_u8 {
    pub const kShift: i32 = 1;
}

impl BitField_bool_1_1 {
    pub const kShift: i32 = 1;
}

impl BitField_bool_1_1_usize {
    pub const kShift: i32 = 1;
}

impl BitField_bool_1_1_u16 {
    pub const kShift: i32 = 1;
}

impl BitField_bool_10_1 {
    pub const kShift: i32 = 10;
}

impl BitField_bool_10_1_u16 {
    pub const kShift: i32 = 10;
}

impl BitField_bool_11_1 {
    pub const kShift: i32 = 11;
}

impl BitField_bool_11_1_u16 {
    pub const kShift: i32 = 11;
}

impl BitField_bool_12_1 {
    pub const kShift: i32 = 12;
}

impl BitField_bool_13_1 {
    pub const kShift: i32 = 13;
}

impl BitField_bool_13_1_usize {
    pub const kShift: i32 = 13;
}

impl BitField_bool_14_1 {
    pub const kShift: i32 = 14;
}

impl BitField_bool_15_1 {
    pub const kShift: i32 = 15;
}

impl BitField_bool_15_1_u16 {
    pub const kShift: i32 = 15;
}

impl BitField_bool_16_1 {
    pub const kShift: i32 = 16;
}

impl BitField_bool_17_1 {
    pub const kShift: i32 = 17;
}

impl BitField_bool_18_1 {
    pub const kShift: i32 = 18;
}

impl BitField_bool_19_1 {
    pub const kShift: i32 = 19;
}

impl BitField_bool_2_1_u8 {
    pub const kShift: i32 = 2;
}

impl BitField_bool_2_1 {
    pub const kShift: i32 = 2;
}

impl BitField_bool_2_1_u16 {
    pub const kShift: i32 = 2;
}

impl BitField_bool_20_1 {
    pub const kShift: i32 = 20;
}

impl BitField_bool_21_1 {
    pub const kShift: i32 = 21;
}

impl BitField_bool_22_1 {
    pub const kShift: i32 = 22;
}

impl BitField_bool_23_1 {
    pub const kShift: i32 = 23;
}

impl BitField_bool_24_1 {
    pub const kShift: i32 = 24;
}

impl BitField_bool_25_1 {
    pub const kShift: i32 = 25;
}

impl BitField_bool_26_1 {
    pub const kShift: i32 = 26;
}

impl BitField_bool_27_1 {
    pub const kShift: i32 = 27;
}

impl BitField_bool_28_1 {
    pub const kShift: i32 = 28;
}

impl BitField_bool_29_1 {
    pub const kShift: i32 = 29;
}

impl BitField_bool_3_1_u8 {
    pub const kShift: i32 = 3;
}

impl BitField_bool_3_1 {
    pub const kShift: i32 = 3;
}

impl BitField_bool_30_1 {
    pub const kShift: i32 = 30;
}

impl BitField_bool_31_1 {
    pub const kShift: i32 = 31;
}

impl BitField_bool_4_1_u8 {
    pub const kShift: i32 = 4;
}

impl BitField_bool_4_1 {
    pub const kShift: i32 = 4;
}

impl BitField_bool_40_1_usize {
    pub const kShift: i32 = 40;
}

impl BitField_bool_5_1_u8 {
    pub const kShift: i32 = 5;
}

impl BitField_bool_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_bool_51_1_usize {
    pub const kShift: i32 = 51;
}

impl BitField_bool_52_1_usize {
    pub const kShift: i32 = 52;
}

impl BitField_bool_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_bool_54_1_usize {
    pub const kShift: i32 = 54;
}

impl BitField_bool_56_1_usize {
    pub const kShift: i32 = 56;
}

impl BitField_bool_57_1_usize {
    pub const kShift: i32 = 57;
}

impl BitField_bool_6_1_u8 {
    pub const kShift: i32 = 6;
}

impl BitField_bool_6_1 {
    pub const kShift: i32 = 6;
}

impl BitField_bool_7_1_u8 {
    pub const kShift: i32 = 7;
}

impl BitField_bool_7_1 {
    pub const kShift: i32 = 7;
}

impl BitField_bool_8_1 {
    pub const kShift: i32 = 8;
}

impl BitField_bool_8_1_u16 {
    pub const kShift: i32 = 8;
}

impl BitField_bool_9_1 {
    pub const kShift: i32 = 9;
}

impl BitField_bool_9_1_u16 {
    pub const kShift: i32 = 9;
}

impl BitField_i32_0_10 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_11 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_13_usize {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_29 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_5_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_0_5 {
    pub const kShift: i32 = 0;
}

impl BitField_i32_1_20_usize {
    pub const kShift: i32 = 1;
}

impl BitField_i32_1_3 {
    pub const kShift: i32 = 1;
}

impl BitField_i32_1_30_usize {
    pub const kShift: i32 = 1;
}

impl BitField_i32_1_31 {
    pub const kShift: i32 = 1;
}

impl BitField_i32_10_10 {
    pub const kShift: i32 = 10;
}

impl BitField_i32_10_11 {
    pub const kShift: i32 = 10;
}

impl BitField_i32_10_20 {
    pub const kShift: i32 = 10;
}

impl BitField_i32_10_4 {
    pub const kShift: i32 = 10;
}

impl BitField_i32_11_19 {
    pub const kShift: i32 = 11;
}

impl BitField_i32_16_10_usize {
    pub const kShift: i32 = 16;
}

impl BitField_i32_2_28 {
    pub const kShift: i32 = 2;
}

impl BitField_i32_21_10_usize {
    pub const kShift: i32 = 21;
}

impl BitField_i32_23_2 {
    pub const kShift: i32 = 23;
}

impl BitField_i32_23_9 {
    pub const kShift: i32 = 23;
}

impl BitField_i32_25_7 {
    pub const kShift: i32 = 25;
}

impl BitField_i32_26_8_usize {
    pub const kShift: i32 = 26;
}

impl BitField_i32_29_3 {
    pub const kShift: i32 = 29;
}

impl BitField_i32_3_23 {
    pub const kShift: i32 = 3;
}

impl BitField_i32_3_29 {
    pub const kShift: i32 = 3;
}

impl BitField_i32_31_16_usize {
    pub const kShift: i32 = 31;
}

impl BitField_i32_32_32_usize {
    pub const kShift: i32 = 32;
}

impl BitField_i32_36_28_usize {
    pub const kShift: i32 = 36;
}

impl BitField_i32_4_20 {
    pub const kShift: i32 = 4;
}

impl BitField_i32_4_27 {
    pub const kShift: i32 = 4;
}

impl BitField_i32_4_28 {
    pub const kShift: i32 = 4;
}

impl BitField_i32_4_3 {
    pub const kShift: i32 = 4;
}

impl BitField_i32_41_6_usize {
    pub const kShift: i32 = 41;
}

impl BitField_i32_47_3_usize {
    pub const kShift: i32 = 47;
}

impl BitField_i32_5_4 {
    pub const kShift: i32 = 5;
}

impl BitField_i32_5_5 {
    pub const kShift: i32 = 5;
}

impl BitField_i32_50_3_usize {
    pub const kShift: i32 = 50;
}

impl BitField_i32_6_6 {
    pub const kShift: i32 = 6;
}

impl BitField_i32_7_3 {
    pub const kShift: i32 = 7;
}

impl BitField_i32_8_6 {
    pub const kShift: i32 = 8;
}

impl BitField_Utf8Variant_0_3 {
    pub const kShift: i32 = 0;
}

impl BitField_u8_0_1_usize {
    pub const kShift: i32 = 0;
}

impl BitField_u8_0_8_u16 {
    pub const kShift: i32 = 0;
}

impl BitField_u8_14_6 {
    pub const kShift: i32 = 14;
}

impl BitField_u8_26_6 {
    pub const kShift: i32 = 26;
}

impl BitField_u8_3_5_u8 {
    pub const kShift: i32 = 3;
}

impl BitField_u8_48_2_usize {
    pub const kShift: i32 = 48;
}

impl BitField_u8_48_8_usize {
    pub const kShift: i32 = 48;
}

impl BitField_u8_50_1_usize {
    pub const kShift: i32 = 50;
}

impl BitField_u32_0_12 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_24 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_29 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_3_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_3_usize {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_30 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_30_usize {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_31 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_32_usize {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_4 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_7_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_0_8 {
    pub const kShift: i32 = 0;
}

impl BitField_u32_1_30 {
    pub const kShift: i32 = 1;
}

impl BitField_u32_1_31 {
    pub const kShift: i32 = 1;
}

impl BitField_u32_11_20 {
    pub const kShift: i32 = 11;
}

impl BitField_u32_12_18 {
    pub const kShift: i32 = 12;
}

impl BitField_u32_13_5 {
    pub const kShift: i32 = 13;
}

impl BitField_u32_15_15 {
    pub const kShift: i32 = 15;
}

impl BitField_u32_16_16 {
    pub const kShift: i32 = 16;
}

impl BitField_u32_17_10_usize {
    pub const kShift: i32 = 17;
}

impl BitField_u32_19_11 {
    pub const kShift: i32 = 19;
}

impl BitField_u32_2_24 {
    pub const kShift: i32 = 2;
}

impl BitField_u32_2_29 {
    pub const kShift: i32 = 2;
}

impl BitField_u32_2_30 {
    pub const kShift: i32 = 2;
}

impl BitField_u32_20_11 {
    pub const kShift: i32 = 20;
}

impl BitField_u32_24_4 {
    pub const kShift: i32 = 24;
}

impl BitField_u32_26_6 {
    pub const kShift: i32 = 26;
}

impl BitField_u32_28_4 {
    pub const kShift: i32 = 28;
}

impl BitField_u32_3_29 {
    pub const kShift: i32 = 3;
}

impl BitField_u32_3_3_usize {
    pub const kShift: i32 = 3;
}

impl BitField_u32_3_32_usize {
    pub const kShift: i32 = 3;
}

impl BitField_u32_30_2 {
    pub const kShift: i32 = 30;
}

impl BitField_u32_30_30_usize {
    pub const kShift: i32 = 30;
}

impl BitField_u32_32_20_usize {
    pub const kShift: i32 = 32;
}

impl BitField_u32_4_28 {
    pub const kShift: i32 = 4;
}

impl BitField_u32_5_26 {
    pub const kShift: i32 = 5;
}

impl BitField_u32_52_11_usize {
    pub const kShift: i32 = 52;
}

impl BitField_u32_53_8_usize {
    pub const kShift: i32 = 53;
}

impl BitField_u32_6_10 {
    pub const kShift: i32 = 6;
}

impl BitField_u32_6_11 {
    pub const kShift: i32 = 6;
}

impl BitField_u32_6_11_usize {
    pub const kShift: i32 = 6;
}

impl BitField_u32_6_25 {
    pub const kShift: i32 = 6;
}

impl BitField_u32_6_3 {
    pub const kShift: i32 = 6;
}

impl BitField_u32_7_16 {
    pub const kShift: i32 = 7;
}

impl BitField_u32_7_23 {
    pub const kShift: i32 = 7;
}

impl BitField_u32_8_23 {
    pub const kShift: i32 = 8;
}

impl BitField_u32_8_24 {
    pub const kShift: i32 = 8;
}

impl BitField_u32_9_10 {
    pub const kShift: i32 = 9;
}

impl BitField_u32_9_21 {
    pub const kShift: i32 = 9;
}

impl BitField_usize_0_15 {
    pub const kShift: i32 = 0;
}

impl BitField_usize_0_16 {
    pub const kShift: i32 = 0;
}

impl BitField_usize_0_26 {
    pub const kShift: i32 = 0;
}

impl BitField_usize_0_48_usize {
    pub const kShift: i32 = 0;
}

impl BitField_usize_0_8 {
    pub const kShift: i32 = 0;
}

impl BitField_usize_1_15_u16 {
    pub const kShift: i32 = 1;
}

impl BitField_usize_16_16_usize {
    pub const kShift: i32 = 16;
}

impl BitField_usize_2_30 {
    pub const kShift: i32 = 2;
}

impl BitField_usize_2_62_usize {
    pub const kShift: i32 = 2;
}

impl BitField_usize_24_6 {
    pub const kShift: i32 = 24;
}

impl BitField_usize_3_61_usize {
    pub const kShift: i32 = 3;
}

impl BitField_usize_8_16 {
    pub const kShift: i32 = 8;
}

impl BitField_usize_8_24 {
    pub const kShift: i32 = 8;
}

impl BitField_u16_0_14_u16 {
    pub const kShift: i32 = 0;
}

impl BitField_u16_19_11 {
    pub const kShift: i32 = 19;
}

impl BitField_u16_2_16 {
    pub const kShift: i32 = 2;
}

impl BitField_ModuleImportPhase_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_PromiseState_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_SideEffectType_2_2 {
    pub const kShift: i32 = 2;
}

impl BitField_SideEffectType_4_2 {
    pub const kShift: i32 = 4;
}

impl BitField_ImmutableFlag_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_ResizableFlag_4_1 {
    pub const kShift: i32 = 4;
}

impl BitField_SharedFlag_29_1 {
    pub const kShift: i32 = 29;
}

impl BitField_SharedFlag_3_1 {
    pub const kShift: i32 = 3;
}

impl BitField_SharedFlag_5_1 {
    pub const kShift: i32 = 5;
}

impl EscapeKindField {
    pub const kShift: i32 = 0;
}

impl BitField_AbortReason_53_7_usize {
    pub const kShift: i32 = 53;
}

impl BitField_AllocationType_53_4_usize {
    pub const kShift: i32 = 53;
}

impl BitField_NodeType_0_6 {
    pub const kShift: i32 = 0;
}

impl BitField_AtomicMemoryOrder_27_1 {
    pub const kShift: i32 = 27;
}

impl BitField_BailoutReason_18_4 {
    pub const kShift: i32 = 18;
}

impl BitField_Builtin_8_20 {
    pub const kShift: i32 = 8;
}

impl BitField_CachedTieringDecision_4_3_u8 {
    pub const kShift: i32 = 4;
}

impl BitField_SpreadPosition_7_2 {
    pub const kShift: i32 = 7;
}

impl BitField_CallFeedbackContent_2_1 {
    pub const kShift: i32 = 2;
}

impl BitField_ValueKind_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_CodeType_29_2 {
    pub const kShift: i32 = 29;
}

impl BitField_CodeKind_0_4 {
    pub const kShift: i32 = 0;
}

impl BitField_ConvertReceiverMode_30_2 {
    pub const kShift: i32 = 30;
}

impl BitField_DeoptimizeReason_53_7_usize {
    pub const kShift: i32 = 53;
}

impl BitField_FastIterableState_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_DisposableStackState_0_1 {
    pub const kShift: i32 = 0;
}

impl DisposeCallTypeBit {
    pub const kShift: i32 = 0;
}

impl DisposeHintBit {
    pub const kShift: i32 = 1;
}

impl BitField_ElementsKind_0_6 {
    pub const kShift: i32 = 0;
}

impl BitField_ElementsKind_2_6_u8 {
    pub const kShift: i32 = 2;
}

impl BitField_ElementsKind_4_3 {
    pub const kShift: i32 = 4;
}

impl BitField_ElementsKind_9_8 {
    pub const kShift: i32 = 9;
}

impl BitField_ExtendedMapKind_0_3_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_ExternalArrayType_53_4_usize {
    pub const kShift: i32 = 53;
}

impl BitField_Encoding_14_2_usize {
    pub const kShift: i32 = 14;
}

impl BitField_FunctionKind_0_5 {
    pub const kShift: i32 = 0;
}

impl BitField_FunctionKind_16_5 {
    pub const kShift: i32 = 16;
}

impl BitField_FunctionSyntaxKind_7_3 {
    pub const kShift: i32 = 7;
}

impl BitField_State_0_2_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_CatchPrediction_0_3 {
    pub const kShift: i32 = 0;
}

impl base_BitField_Type_0_3_7df2b {
    pub const kShift: i32 = 0;
}

impl BitField_HoleCheckMode_12_1 {
    pub const kShift: i32 = 12;
}

impl BitField_InitializationFlag_12_1_u16 {
    pub const kShift: i32 = 12;
}

impl BitField_InitializationFlag_4_1 {
    pub const kShift: i32 = 4;
}

impl BitField_InstanceType_20_12 {
    pub const kShift: i32 = 20;
}

impl BitField_InstanceType_8_12 {
    pub const kShift: i32 = 8;
}

impl BitField_IsStaticFlag_14_1_u16 {
    pub const kShift: i32 = 14;
}

impl BitField_IsStaticFlag_23_1 {
    pub const kShift: i32 = 23;
}

impl BitField_DateTimeStyle_3_3 {
    pub const kShift: i32 = 3;
}

impl BitField_DateTimeStyle_6_3 {
    pub const kShift: i32 = 6;
}

impl BitField_HourCycle_0_3 {
    pub const kShift: i32 = 0;
}

impl BitField_Fallback_2_1 {
    pub const kShift: i32 = 2;
}

impl BitField_LanguageDisplay_3_1 {
    pub const kShift: i32 = 3;
}

impl base_BitField_Style_0_2_f6188 {
    pub const kShift: i32 = 0;
}

impl BitField_Display_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_Display_1_1 {
    pub const kShift: i32 = 1;
}

impl BitField_Display_2_1 {
    pub const kShift: i32 = 2;
}

impl BitField_Display_3_1 {
    pub const kShift: i32 = 3;
}

impl BitField_Display_4_1 {
    pub const kShift: i32 = 4;
}

impl BitField_Display_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_Display_6_1 {
    pub const kShift: i32 = 6;
}

impl BitField_Display_7_1 {
    pub const kShift: i32 = 7;
}

impl BitField_Display_8_1 {
    pub const kShift: i32 = 8;
}

impl BitField_Display_9_1 {
    pub const kShift: i32 = 9;
}

impl BitField_FieldStyle_10_3 {
    pub const kShift: i32 = 10;
}

impl BitField_FieldStyle_13_3 {
    pub const kShift: i32 = 13;
}

impl BitField_FieldStyle_16_3 {
    pub const kShift: i32 = 16;
}

impl BitField_FieldStyle_19_3 {
    pub const kShift: i32 = 19;
}

impl BitField_FieldStyle_2_2 {
    pub const kShift: i32 = 2;
}

impl BitField_FieldStyle_22_3 {
    pub const kShift: i32 = 22;
}

impl BitField_FieldStyle_25_3 {
    pub const kShift: i32 = 25;
}

impl BitField_FieldStyle_4_2 {
    pub const kShift: i32 = 4;
}

impl BitField_FieldStyle_6_2 {
    pub const kShift: i32 = 6;
}

impl BitField_FieldStyle_8_2 {
    pub const kShift: i32 = 8;
}

impl BitField_Separator_28_2 {
    pub const kShift: i32 = 28;
}

impl base_BitField_Style_0_2_7ba3b {
    pub const kShift: i32 = 0;
}

impl base_BitField_Style_0_2_bbfa6 {
    pub const kShift: i32 = 0;
}

impl BitField_Type_2_2 {
    pub const kShift: i32 = 2;
}

impl BitField_Type_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_Numeric_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_Granularity_0_2 {
    pub const kShift: i32 = 0;
}

impl base_BitField_Type_0_2_93e35 {
    pub const kShift: i32 = 0;
}

impl base_BitField_Type_0_2_48b36 {
    pub const kShift: i32 = 0;
}

impl BitField_KeyedAccessStoreMode_6_2 {
    pub const kShift: i32 = 6;
}

impl BitField_LanguageMode_0_1_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_LanguageMode_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_LanguageMode_12_1 {
    pub const kShift: i32 = 12;
}

impl BitField_LanguageMode_4_1 {
    pub const kShift: i32 = 4;
}

impl BitField_LanguageMode_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_LanguageMode_7_1 {
    pub const kShift: i32 = 7;
}

impl BitField_LocationType_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_Type_7_4 {
    pub const kShift: i32 = 7;
}

impl BitField_DepthKind_0_2 {
    pub const kShift: i32 = 0;
}

impl base_BitField_Kind_0_4_7db43 {
    pub const kShift: i32 = 0;
}

impl BitField_CodeTag_0_4 {
    pub const kShift: i32 = 0;
}

impl BitField_MachineRepresentation_0_5 {
    pub const kShift: i32 = 0;
}

impl BitField_MachineRepresentation_4_8_usize {
    pub const kShift: i32 = 4;
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    pub const kShift: i32 = 13;
}

impl BitField_MaybeAssignedFlag_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    pub const kShift: i32 = 55;
}

impl BitField_HashFieldType_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_ParseRestriction_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_ExpressionType_4_4 {
    pub const kShift: i32 = 4;
}

impl base_BitField_Type_0_3_f1c92 {
    pub const kShift: i32 = 0;
}

impl BitField_Type_4_8 {
    pub const kShift: i32 = 4;
}

impl BitField_PrivateSymbolKind_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_PropertyAttributes_2_3 {
    pub const kShift: i32 = 2;
}

impl BitField_PropertyAttributes_6_3 {
    pub const kShift: i32 = 6;
}

impl BitField_PropertyCellType_5_3 {
    pub const kShift: i32 = 5;
}

impl BitField_PropertyConstness_1_1 {
    pub const kShift: i32 = 1;
}

impl BitField_PropertyConstness_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_PropertyKind_0_1 {
    pub const kShift: i32 = 0;
}

impl BitField_PropertyLocation_5_1 {
    pub const kShift: i32 = 5;
}

impl BitField_Kind_17_3 {
    pub const kShift: i32 = 17;
}

impl BitField_Type_6_2 {
    pub const kShift: i32 = 6;
}

impl BitField_ScopeType_0_4 {
    pub const kShift: i32 = 0;
}

impl BitField_CompilationKind_0_3 {
    pub const kShift: i32 = 0;
}

impl BitField_CompilationState_3_1 {
    pub const kShift: i32 = 3;
}

impl BitField_SpecialValueType_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_SlotType_29_3 {
    pub const kShift: i32 = 29;
}

impl BitField_SpeculationMode_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_SpeculationMode_28_2 {
    pub const kShift: i32 = 28;
}

impl base_BitField_Kind_0_4_09084 {
    pub const kShift: i32 = 0;
}

impl BitField_OnAbruptResume_7_1 {
    pub const kShift: i32 = 7;
}

impl BitField_Value_6_8 {
    pub const kShift: i32 = 6;
}

impl BitField_Value_7_7 {
    pub const kShift: i32 = 7;
}

impl BitField_Value_8_7 {
    pub const kShift: i32 = 8;
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_dd00 {
    pub const kShift: i32 = 8;
}

impl BitField_HoleCheckState_10_2_u16 {
    pub const kShift: i32 = 10;
}

impl BitField_VariableAllocationInfo_12_2 {
    pub const kShift: i32 = 12;
}

impl BitField_VariableAllocationInfo_7_2 {
    pub const kShift: i32 = 7;
}

impl BitField_VariableKind_4_3_u16 {
    pub const kShift: i32 = 4;
}

impl BitField_VariableLocation_0_4_u16 {
    pub const kShift: i32 = 0;
}

impl BitField_VariableLocation_7_3_u16 {
    pub const kShift: i32 = 7;
}

impl BitField_VariableMode_0_4 {
    pub const kShift: i32 = 0;
}

impl BitField_VariableMode_0_4_u16 {
    pub const kShift: i32 = 0;
}

impl BitField_VariableMode_4_4_u16 {
    pub const kShift: i32 = 4;
}

impl BitField_WeaknessType_3_2_u8 {
    pub const kShift: i32 = 3;
}

impl AddressingModeField {
    pub const kShift: i32 = 10;
}

impl ArchOpcodeField {
    pub const kShift: i32 = 0;
}

impl AtomicWidthField {
    pub const kShift: i32 = 26;
}

impl BitField_CallFeedbackRelation_26_2 {
    pub const kShift: i32 = 26;
}

impl FlagsConditionField {
    pub const kShift: i32 = 18;
}

impl FlagsModeField {
    pub const kShift: i32 = 15;
}

impl BitField_ImmediateType_3_2_usize {
    pub const kShift: i32 = 3;
}

impl BitField_Kind_0_3_usize {
    pub const kShift: i32 = 0;
}

impl LaneSizeField {
    pub const kShift: i32 = 23;
}

impl BitField_LocationKind_3_1_usize {
    pub const kShift: i32 = 3;
}

impl AccessModeField {
    pub const kShift: i32 = 28;
}

impl RecordWriteModeField {
    pub const kShift: i32 = 23;
}

impl BitField_StackCheckKind_23_2 {
    pub const kShift: i32 = 23;
}

impl BitField_SlotUseKind_20_2 {
    pub const kShift: i32 = 20;
}

impl BitField_SpillType_24_2 {
    pub const kShift: i32 = 24;
}

impl BitField_BasicPolicy_35_1_usize {
    pub const kShift: i32 = 35;
}

impl BitField_ExtendedPolicy_36_3_usize {
    pub const kShift: i32 = 36;
}

impl BitField_Lifetime_39_1_usize {
    pub const kShift: i32 = 39;
}

impl BitField_UsePositionHintType_2_3 {
    pub const kShift: i32 = 2;
}

impl BitField_UsePositionType_0_2 {
    pub const kShift: i32 = 0;
}

impl VectorLengthField {
    pub const kShift: i32 = 25;
}

impl BitField_AssertCondition_60_4_usize {
    pub const kShift: i32 = 60;
}

impl BitField_Mode_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_Mode_53_2_usize {
    pub const kShift: i32 = 53;
}

impl BitField_CheckType_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_LoadType_53_3_usize {
    pub const kShift: i32 = 53;
}

impl BitField_BasicBlockType_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_NumberConversionMode_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_OpProperties_32_16_usize {
    pub const kShift: i32 = 32;
}

impl BitField_AttachedDeoptInfo_1_3 {
    pub const kShift: i32 = 1;
}

impl BitField_Opcode_0_16_usize {
    pub const kShift: i32 = 0;
}

impl BitField_Kind_53_3_usize {
    pub const kShift: i32 = 53;
}

impl BitField_Function_53_4_usize {
    pub const kShift: i32 = 53;
}

impl BitField_ConversionMode_53_1_usize {
    pub const kShift: i32 = 53;
}

impl BitField_ValueRepresentation_9_4 {
    pub const kShift: i32 = 9;
}

impl BitField_Type_1_1 {
    pub const kShift: i32 = 1;
}

impl BitField_ParkedGrant_3_2 {
    pub const kShift: i32 = 3;
}

impl BitField_TriBool_0_2 {
    pub const kShift: i32 = 0;
}

impl BitField_Kind_60_3_usize {
    pub const kShift: i32 = 60;
}

impl IsExactField {
    pub const kShift: i32 = 3;
}

impl BitField_ExecutionTier_0_2_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_ExecutionTier_2_2_u8 {
    pub const kShift: i32 = 2;
}

impl BitField_ExecutionTier_3_2_u8 {
    pub const kShift: i32 = 3;
}

impl BitField_ExecutionTier_4_2_u8 {
    pub const kShift: i32 = 4;
}

impl BitField_ForDebugging_5_2_u8 {
    pub const kShift: i32 = 5;
}

impl IsNullableField {
    pub const kShift: i32 = 2;
}

impl BitField_Promise_1_1 {
    pub const kShift: i32 = 1;
}

impl RefTypeKindField {
    pub const kShift: i32 = 6;
}

impl BitField_Suspend_0_1 {
    pub const kShift: i32 = 0;
}

impl TypeKindField {
    pub const kShift: i32 = 0;
}

impl BitField_Kind_0_3_u8 {
    pub const kShift: i32 = 0;
}

impl BitField_Operation_53_5_usize {
    pub const kSize: i32 = 5;
}

impl BitField_bool_0_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_0_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_0_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_1_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_1_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_1_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_1_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_10_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_10_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_11_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_11_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_12_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_13_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_13_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_14_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_15_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_15_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_16_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_17_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_18_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_19_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_2_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_2_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_2_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_20_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_21_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_22_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_23_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_24_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_25_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_26_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_27_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_28_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_29_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_3_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_3_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_30_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_4_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_4_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_40_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_5_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_51_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_52_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_54_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_56_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_57_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_bool_6_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_6_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_7_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_7_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_8_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_8_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_9_1 {
    pub const kSize: i32 = 1;
}

impl BitField_bool_9_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_i32_0_10 {
    pub const kSize: i32 = 10;
}

impl BitField_i32_0_11 {
    pub const kSize: i32 = 11;
}

impl BitField_i32_0_13_usize {
    pub const kSize: i32 = 13;
}

impl BitField_i32_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_i32_0_29 {
    pub const kSize: i32 = 29;
}

impl BitField_i32_0_5_u8 {
    pub const kSize: i32 = 5;
}

impl BitField_i32_0_5 {
    pub const kSize: i32 = 5;
}

impl BitField_i32_1_20_usize {
    pub const kSize: i32 = 20;
}

impl BitField_i32_1_3 {
    pub const kSize: i32 = 3;
}

impl BitField_i32_1_30_usize {
    pub const kSize: i32 = 30;
}

impl BitField_i32_10_10 {
    pub const kSize: i32 = 10;
}

impl BitField_i32_10_11 {
    pub const kSize: i32 = 11;
}

impl BitField_i32_10_20 {
    pub const kSize: i32 = 20;
}

impl BitField_i32_10_4 {
    pub const kSize: i32 = 4;
}

impl BitField_i32_11_19 {
    pub const kSize: i32 = 19;
}

impl BitField_i32_16_10_usize {
    pub const kSize: i32 = 10;
}

impl BitField_i32_2_28 {
    pub const kSize: i32 = 28;
}

impl BitField_i32_21_10_usize {
    pub const kSize: i32 = 10;
}

impl BitField_i32_23_2 {
    pub const kSize: i32 = 2;
}

impl BitField_i32_23_9 {
    pub const kSize: i32 = 9;
}

impl BitField_i32_25_7 {
    pub const kSize: i32 = 7;
}

impl BitField_i32_26_8_usize {
    pub const kSize: i32 = 8;
}

impl BitField_i32_29_3 {
    pub const kSize: i32 = 3;
}

impl BitField_i32_3_23 {
    pub const kSize: i32 = 23;
}

impl BitField_i32_3_29 {
    pub const kSize: i32 = 29;
}

impl BitField_i32_31_16_usize {
    pub const kSize: i32 = 16;
}

impl BitField_i32_4_20 {
    pub const kSize: i32 = 20;
}

impl BitField_i32_4_27 {
    pub const kSize: i32 = 27;
}

impl BitField_i32_4_28 {
    pub const kSize: i32 = 28;
}

impl BitField_i32_4_3 {
    pub const kSize: i32 = 3;
}

impl BitField_i32_41_6_usize {
    pub const kSize: i32 = 6;
}

impl BitField_i32_47_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_i32_5_4 {
    pub const kSize: i32 = 4;
}

impl BitField_i32_5_5 {
    pub const kSize: i32 = 5;
}

impl BitField_i32_50_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_i32_6_6 {
    pub const kSize: i32 = 6;
}

impl BitField_i32_7_3 {
    pub const kSize: i32 = 3;
}

impl BitField_i32_8_6 {
    pub const kSize: i32 = 6;
}

impl BitField_Utf8Variant_0_3 {
    pub const kSize: i32 = 3;
}

impl BitField_u8_0_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_u8_0_8_u16 {
    pub const kSize: i32 = 8;
}

impl BitField_u8_14_6 {
    pub const kSize: i32 = 6;
}

impl BitField_u8_26_6 {
    pub const kSize: i32 = 6;
}

impl BitField_u8_3_5_u8 {
    pub const kSize: i32 = 5;
}

impl BitField_u8_48_2_usize {
    pub const kSize: i32 = 2;
}

impl BitField_u8_48_8_usize {
    pub const kSize: i32 = 8;
}

impl BitField_u8_50_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_u32_0_12 {
    pub const kSize: i32 = 12;
}

impl BitField_u32_0_24 {
    pub const kSize: i32 = 24;
}

impl BitField_u32_0_29 {
    pub const kSize: i32 = 29;
}

impl BitField_u32_0_3_u8 {
    pub const kSize: i32 = 3;
}

impl BitField_u32_0_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_u32_0_30 {
    pub const kSize: i32 = 30;
}

impl BitField_u32_0_30_usize {
    pub const kSize: i32 = 30;
}

impl BitField_u32_0_31 {
    pub const kSize: i32 = 31;
}

impl BitField_u32_0_32_usize {
    pub const kSize: i32 = 32;
}

impl BitField_u32_0_4 {
    pub const kSize: i32 = 4;
}

impl BitField_u32_0_7_u8 {
    pub const kSize: i32 = 7;
}

impl BitField_u32_0_8 {
    pub const kSize: i32 = 8;
}

impl BitField_u32_1_30 {
    pub const kSize: i32 = 30;
}

impl BitField_u32_1_31 {
    pub const kSize: i32 = 31;
}

impl BitField_u32_11_20 {
    pub const kSize: i32 = 20;
}

impl BitField_u32_12_18 {
    pub const kSize: i32 = 18;
}

impl BitField_u32_13_5 {
    pub const kSize: i32 = 5;
}

impl BitField_u32_15_15 {
    pub const kSize: i32 = 15;
}

impl BitField_u32_16_16 {
    pub const kSize: i32 = 16;
}

impl BitField_u32_17_10_usize {
    pub const kSize: i32 = 10;
}

impl BitField_u32_19_11 {
    pub const kSize: i32 = 11;
}

impl BitField_u32_2_24 {
    pub const kSize: i32 = 24;
}

impl BitField_u32_2_29 {
    pub const kSize: i32 = 29;
}

impl BitField_u32_2_30 {
    pub const kSize: i32 = 30;
}

impl BitField_u32_20_11 {
    pub const kSize: i32 = 11;
}

impl BitField_u32_24_4 {
    pub const kSize: i32 = 4;
}

impl BitField_u32_28_4 {
    pub const kSize: i32 = 4;
}

impl BitField_u32_3_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_u32_3_32_usize {
    pub const kSize: i32 = 32;
}

impl BitField_u32_30_2 {
    pub const kSize: i32 = 2;
}

impl BitField_u32_30_30_usize {
    pub const kSize: i32 = 30;
}

impl BitField_u32_32_20_usize {
    pub const kSize: i32 = 20;
}

impl BitField_u32_4_28 {
    pub const kSize: i32 = 28;
}

impl BitField_u32_5_26 {
    pub const kSize: i32 = 26;
}

impl BitField_u32_52_11_usize {
    pub const kSize: i32 = 11;
}

impl BitField_u32_53_8_usize {
    pub const kSize: i32 = 8;
}

impl BitField_u32_6_10 {
    pub const kSize: i32 = 10;
}

impl BitField_u32_6_11 {
    pub const kSize: i32 = 11;
}

impl BitField_u32_6_11_usize {
    pub const kSize: i32 = 11;
}

impl BitField_u32_6_25 {
    pub const kSize: i32 = 25;
}

impl BitField_u32_6_3 {
    pub const kSize: i32 = 3;
}

impl BitField_u32_7_16 {
    pub const kSize: i32 = 16;
}

impl BitField_u32_7_23 {
    pub const kSize: i32 = 23;
}

impl BitField_u32_8_23 {
    pub const kSize: i32 = 23;
}

impl BitField_u32_8_24 {
    pub const kSize: i32 = 24;
}

impl BitField_u32_9_10 {
    pub const kSize: i32 = 10;
}

impl BitField_u32_9_21 {
    pub const kSize: i32 = 21;
}

impl BitField_usize_0_15 {
    pub const kSize: i32 = 15;
}

impl BitField_usize_0_16 {
    pub const kSize: i32 = 16;
}

impl BitField_usize_0_26 {
    pub const kSize: i32 = 26;
}

impl BitField_usize_0_48_usize {
    pub const kSize: i32 = 48;
}

impl BitField_usize_0_8 {
    pub const kSize: i32 = 8;
}

impl BitField_usize_1_15_u16 {
    pub const kSize: i32 = 15;
}

impl BitField_usize_16_16_usize {
    pub const kSize: i32 = 16;
}

impl BitField_usize_2_30 {
    pub const kSize: i32 = 30;
}

impl BitField_usize_2_62_usize {
    pub const kSize: i32 = 62;
}

impl BitField_usize_24_6 {
    pub const kSize: i32 = 6;
}

impl BitField_usize_8_16 {
    pub const kSize: i32 = 16;
}

impl BitField_usize_8_24 {
    pub const kSize: i32 = 24;
}

impl BitField_u16_0_14_u16 {
    pub const kSize: i32 = 14;
}

impl BitField_u16_19_11 {
    pub const kSize: i32 = 11;
}

impl BitField_u16_2_16 {
    pub const kSize: i32 = 16;
}

impl BitField_ModuleImportPhase_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_PromiseState_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SideEffectType_2_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SideEffectType_4_2 {
    pub const kSize: i32 = 2;
}

impl BitField_ImmutableFlag_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_ResizableFlag_4_1 {
    pub const kSize: i32 = 1;
}

impl BitField_SharedFlag_29_1 {
    pub const kSize: i32 = 1;
}

impl BitField_SharedFlag_3_1 {
    pub const kSize: i32 = 1;
}

impl BitField_SharedFlag_5_1 {
    pub const kSize: i32 = 1;
}

impl EscapeKindField {
    pub const kSize: i32 = 3;
}

impl BitField_AbortReason_53_7_usize {
    pub const kSize: i32 = 7;
}

impl BitField_AllocationType_53_4_usize {
    pub const kSize: i32 = 4;
}

impl BitField_NodeType_0_6 {
    pub const kSize: i32 = 6;
}

impl BitField_AtomicMemoryOrder_27_1 {
    pub const kSize: i32 = 1;
}

impl BitField_BailoutReason_18_4 {
    pub const kSize: i32 = 4;
}

impl BitField_Builtin_8_20 {
    pub const kSize: i32 = 20;
}

impl BitField_CachedTieringDecision_4_3_u8 {
    pub const kSize: i32 = 3;
}

impl BitField_SpreadPosition_7_2 {
    pub const kSize: i32 = 2;
}

impl BitField_CallFeedbackContent_2_1 {
    pub const kSize: i32 = 1;
}

impl BitField_ValueKind_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_CodeType_29_2 {
    pub const kSize: i32 = 2;
}

impl BitField_CodeKind_0_4 {
    pub const kSize: i32 = 4;
}

impl BitField_DeoptimizeReason_53_7_usize {
    pub const kSize: i32 = 7;
}

impl BitField_FastIterableState_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_DisposableStackState_0_1 {
    pub const kSize: i32 = 1;
}

impl DisposeCallTypeBit {
    pub const kSize: i32 = 1;
}

impl DisposeHintBit {
    pub const kSize: i32 = 1;
}

impl BitField_ElementsKind_0_6 {
    pub const kSize: i32 = 6;
}

impl BitField_ElementsKind_2_6_u8 {
    pub const kSize: i32 = 6;
}

impl BitField_ElementsKind_4_3 {
    pub const kSize: i32 = 3;
}

impl BitField_ExtendedMapKind_0_3_u8 {
    pub const kSize: i32 = 3;
}

impl BitField_ExternalArrayType_53_4_usize {
    pub const kSize: i32 = 4;
}

impl BitField_Encoding_14_2_usize {
    pub const kSize: i32 = 2;
}

impl BitField_FunctionKind_0_5 {
    pub const kSize: i32 = 5;
}

impl BitField_FunctionKind_16_5 {
    pub const kSize: i32 = 5;
}

impl BitField_FunctionSyntaxKind_7_3 {
    pub const kSize: i32 = 3;
}

impl BitField_State_0_2_u8 {
    pub const kSize: i32 = 2;
}

impl BitField_CatchPrediction_0_3 {
    pub const kSize: i32 = 3;
}

impl base_BitField_Type_0_3_7df2b {
    pub const kSize: i32 = 3;
}

impl BitField_HoleCheckMode_12_1 {
    pub const kSize: i32 = 1;
}

impl BitField_InitializationFlag_12_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_InitializationFlag_4_1 {
    pub const kSize: i32 = 1;
}

impl BitField_InstanceType_8_12 {
    pub const kSize: i32 = 12;
}

impl BitField_IsStaticFlag_14_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_IsStaticFlag_23_1 {
    pub const kSize: i32 = 1;
}

impl BitField_DateTimeStyle_3_3 {
    pub const kSize: i32 = 3;
}

impl BitField_DateTimeStyle_6_3 {
    pub const kSize: i32 = 3;
}

impl BitField_HourCycle_0_3 {
    pub const kSize: i32 = 3;
}

impl BitField_Fallback_2_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageDisplay_3_1 {
    pub const kSize: i32 = 1;
}

impl base_BitField_Style_0_2_f6188 {
    pub const kSize: i32 = 2;
}

impl BitField_Display_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_1_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_2_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_3_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_4_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_6_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_7_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_8_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Display_9_1 {
    pub const kSize: i32 = 1;
}

impl BitField_FieldStyle_10_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_13_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_16_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_19_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_2_2 {
    pub const kSize: i32 = 2;
}

impl BitField_FieldStyle_22_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_25_3 {
    pub const kSize: i32 = 3;
}

impl BitField_FieldStyle_4_2 {
    pub const kSize: i32 = 2;
}

impl BitField_FieldStyle_6_2 {
    pub const kSize: i32 = 2;
}

impl BitField_FieldStyle_8_2 {
    pub const kSize: i32 = 2;
}

impl BitField_Separator_28_2 {
    pub const kSize: i32 = 2;
}

impl base_BitField_Style_0_2_7ba3b {
    pub const kSize: i32 = 2;
}

impl base_BitField_Style_0_2_bbfa6 {
    pub const kSize: i32 = 2;
}

impl BitField_Type_2_2 {
    pub const kSize: i32 = 2;
}

impl BitField_Type_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Numeric_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Granularity_0_2 {
    pub const kSize: i32 = 2;
}

impl base_BitField_Type_0_2_93e35 {
    pub const kSize: i32 = 2;
}

impl base_BitField_Type_0_2_48b36 {
    pub const kSize: i32 = 2;
}

impl BitField_KeyedAccessStoreMode_6_2 {
    pub const kSize: i32 = 2;
}

impl BitField_LanguageMode_0_1_u8 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageMode_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageMode_12_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageMode_4_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageMode_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LanguageMode_7_1 {
    pub const kSize: i32 = 1;
}

impl BitField_LocationType_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Type_7_4 {
    pub const kSize: i32 = 4;
}

impl BitField_DepthKind_0_2 {
    pub const kSize: i32 = 2;
}

impl base_BitField_Kind_0_4_7db43 {
    pub const kSize: i32 = 4;
}

impl BitField_CodeTag_0_4 {
    pub const kSize: i32 = 4;
}

impl BitField_MachineRepresentation_0_5 {
    pub const kSize: i32 = 5;
}

impl BitField_MachineRepresentation_4_8_usize {
    pub const kSize: i32 = 8;
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    pub const kSize: i32 = 1;
}

impl BitField_MaybeAssignedFlag_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_HashFieldType_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_ParseRestriction_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_ExpressionType_4_4 {
    pub const kSize: i32 = 4;
}

impl base_BitField_Type_0_3_f1c92 {
    pub const kSize: i32 = 3;
}

impl BitField_Type_4_8 {
    pub const kSize: i32 = 8;
}

impl BitField_PrivateSymbolKind_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_PropertyAttributes_2_3 {
    pub const kSize: i32 = 3;
}

impl BitField_PropertyAttributes_6_3 {
    pub const kSize: i32 = 3;
}

impl BitField_PropertyCellType_5_3 {
    pub const kSize: i32 = 3;
}

impl BitField_PropertyConstness_1_1 {
    pub const kSize: i32 = 1;
}

impl BitField_PropertyConstness_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_PropertyKind_0_1 {
    pub const kSize: i32 = 1;
}

impl BitField_PropertyLocation_5_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Type_6_2 {
    pub const kSize: i32 = 2;
}

impl BitField_ScopeType_0_4 {
    pub const kSize: i32 = 4;
}

impl BitField_CompilationKind_0_3 {
    pub const kSize: i32 = 3;
}

impl BitField_CompilationState_3_1 {
    pub const kSize: i32 = 1;
}

impl BitField_SpecialValueType_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SpeculationMode_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SpeculationMode_28_2 {
    pub const kSize: i32 = 2;
}

impl base_BitField_Kind_0_4_09084 {
    pub const kSize: i32 = 4;
}

impl BitField_OnAbruptResume_7_1 {
    pub const kSize: i32 = 1;
}

impl BitField_Value_6_8 {
    pub const kSize: i32 = 8;
}

impl BitField_Value_7_7 {
    pub const kSize: i32 = 7;
}

impl BitField_Value_8_7 {
    pub const kSize: i32 = 7;
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_dd00 {
    pub const kSize: i32 = 2;
}

impl BitField_HoleCheckState_10_2_u16 {
    pub const kSize: i32 = 2;
}

impl BitField_VariableAllocationInfo_12_2 {
    pub const kSize: i32 = 2;
}

impl BitField_VariableAllocationInfo_7_2 {
    pub const kSize: i32 = 2;
}

impl BitField_VariableKind_4_3_u16 {
    pub const kSize: i32 = 3;
}

impl BitField_VariableLocation_0_4_u16 {
    pub const kSize: i32 = 4;
}

impl BitField_VariableLocation_7_3_u16 {
    pub const kSize: i32 = 3;
}

impl BitField_VariableMode_0_4 {
    pub const kSize: i32 = 4;
}

impl BitField_VariableMode_0_4_u16 {
    pub const kSize: i32 = 4;
}

impl BitField_VariableMode_4_4_u16 {
    pub const kSize: i32 = 4;
}

impl BitField_WeaknessType_3_2_u8 {
    pub const kSize: i32 = 2;
}

impl AddressingModeField {
    pub const kSize: i32 = 5;
}

impl ArchOpcodeField {
    pub const kSize: i32 = 10;
}

impl AtomicWidthField {
    pub const kSize: i32 = 1;
}

impl BitField_CallFeedbackRelation_26_2 {
    pub const kSize: i32 = 2;
}

impl FlagsConditionField {
    pub const kSize: i32 = 5;
}

impl FlagsModeField {
    pub const kSize: i32 = 3;
}

impl BitField_ImmediateType_3_2_usize {
    pub const kSize: i32 = 2;
}

impl BitField_Kind_0_3_usize {
    pub const kSize: i32 = 3;
}

impl LaneSizeField {
    pub const kSize: i32 = 2;
}

impl BitField_LocationKind_3_1_usize {
    pub const kSize: i32 = 1;
}

impl AccessModeField {
    pub const kSize: i32 = 1;
}

impl RecordWriteModeField {
    pub const kSize: i32 = 3;
}

impl BitField_StackCheckKind_23_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SlotUseKind_20_2 {
    pub const kSize: i32 = 2;
}

impl BitField_SpillType_24_2 {
    pub const kSize: i32 = 2;
}

impl BitField_BasicPolicy_35_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_ExtendedPolicy_36_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_Lifetime_39_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_UsePositionHintType_2_3 {
    pub const kSize: i32 = 3;
}

impl BitField_UsePositionType_0_2 {
    pub const kSize: i32 = 2;
}

impl VectorLengthField {
    pub const kSize: i32 = 2;
}

impl BitField_Mode_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_Mode_53_2_usize {
    pub const kSize: i32 = 2;
}

impl BitField_CheckType_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_LoadType_53_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_BasicBlockType_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_NumberConversionMode_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_OpProperties_32_16_usize {
    pub const kSize: i32 = 16;
}

impl BitField_AttachedDeoptInfo_1_3 {
    pub const kSize: i32 = 3;
}

impl BitField_Opcode_0_16_usize {
    pub const kSize: i32 = 16;
}

impl BitField_Kind_53_3_usize {
    pub const kSize: i32 = 3;
}

impl BitField_Function_53_4_usize {
    pub const kSize: i32 = 4;
}

impl BitField_ConversionMode_53_1_usize {
    pub const kSize: i32 = 1;
}

impl BitField_ValueRepresentation_9_4 {
    pub const kSize: i32 = 4;
}

impl BitField_Type_1_1 {
    pub const kSize: i32 = 1;
}

impl BitField_ParkedGrant_3_2 {
    pub const kSize: i32 = 2;
}

impl BitField_TriBool_0_2 {
    pub const kSize: i32 = 2;
}

impl BitField_Kind_60_3_usize {
    pub const kSize: i32 = 3;
}

impl IsExactField {
    pub const kSize: i32 = 1;
}

impl BitField_ExecutionTier_0_2_u8 {
    pub const kSize: i32 = 2;
}

impl BitField_ExecutionTier_2_2_u8 {
    pub const kSize: i32 = 2;
}

impl BitField_ExecutionTier_3_2_u8 {
    pub const kSize: i32 = 2;
}

impl BitField_ExecutionTier_4_2_u8 {
    pub const kSize: i32 = 2;
}

impl BitField_ForDebugging_5_2_u8 {
    pub const kSize: i32 = 2;
}

impl IsNullableField {
    pub const kSize: i32 = 1;
}

impl BitField_Promise_1_1 {
    pub const kSize: i32 = 1;
}

impl RefTypeKindField {
    pub const kSize: i32 = 3;
}

impl BitField_Suspend_0_1 {
    pub const kSize: i32 = 1;
}

impl TypeKindField {
    pub const kSize: i32 = 2;
}

impl BitField_Kind_0_3_u8 {
    pub const kSize: i32 = 3;
}

impl BitField_Operation_53_5_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_0_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_0_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_0_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_1_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_1_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_1_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_1_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_10_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_10_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_11_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_11_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_12_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_13_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_13_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_14_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_15_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_15_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_16_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_17_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_18_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_19_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_2_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_2_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_2_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_20_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_21_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_22_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_23_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_24_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_25_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_26_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_27_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_28_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_29_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_3_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_3_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_30_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_31_1 {
    pub const kMask: u32 = 2147483648;
}

impl BitField_bool_4_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_4_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_40_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_5_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_51_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_52_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_54_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_56_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_57_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_6_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_6_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_7_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_bool_7_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_8_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_8_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_bool_9_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_bool_9_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_i32_0_10 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_0_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_0_13_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_0_29 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_0_5_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_i32_0_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_1_20_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_1_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_1_30_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_1_31 {
    pub const kMask: u32 = 0xfffffffe;
}

impl BitField_i32_10_10 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_10_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_10_20 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_10_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_11_19 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_16_10_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_2_28 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_21_10_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_23_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_23_9 {
    pub const kMask: u32 = 0xff800000;
}

impl BitField_i32_25_7 {
    pub const kMask: u32 = 0xfe000000;
}

impl BitField_i32_26_8_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_29_3 {
    pub const kMask: u32 = 3758096384;
}

impl BitField_i32_3_23 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_3_29 {
    pub const kMask: u32 = 0xfffffff8;
}

impl BitField_i32_31_16_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_4_20 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_4_27 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_4_28 {
    pub const kMask: u32 = 0xfffffff0;
}

impl BitField_i32_4_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_41_6_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_47_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_5_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_5_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_50_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_6_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_7_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_i32_8_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Utf8Variant_0_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u8_0_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u8_0_8_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_u8_14_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u8_26_6 {
    pub const kMask: u32 = 0xfc000000;
}

impl BitField_u8_3_5_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_u8_48_2_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u8_48_8_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u8_50_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_12 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_24 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_29 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_3_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_u32_0_30 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_30_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_31 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_32_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_0_7_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_u32_1_30 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_1_31 {
    pub const kMask: u32 = 0xfffffffe;
}

impl BitField_u32_11_20 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_12_18 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_13_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_15_15 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_16_16 {
    pub const kMask: u32 = 0xffff0000;
}

impl BitField_u32_19_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_2_24 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_2_29 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_2_30 {
    pub const kMask: u32 = 0xfffffffc;
}

impl BitField_u32_24_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_28_4 {
    pub const kMask: u32 = 0xf0000000;
}

impl BitField_u32_3_29 {
    pub const kMask: u32 = 0xfffffff8;
}

impl BitField_u32_3_32_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_30_2 {
    pub const kMask: u32 = 3221225472;
}

impl BitField_u32_30_30_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_32_20_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_4_28 {
    pub const kMask: u32 = 0xfffffff0;
}

impl BitField_u32_5_26 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_52_11_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_53_8_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_6_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_6_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_7_16 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_7_23 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_8_23 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_8_24 {
    pub const kMask: u32 = 0xffffff00;
}

impl BitField_u32_9_10 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u32_9_21 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_0_15 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_0_16 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_0_26 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_0_48_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_0_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_1_15_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_usize_16_16_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_2_30 {
    pub const kMask: u32 = 0xfffffffc;
}

impl BitField_usize_2_62_usize {
    pub const kMask: usize = 0xfffffffffffffffc;
}

impl BitField_usize_24_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_usize_3_61_usize {
    pub const kMask: usize = 0xfffffffffffffff8;
}

impl BitField_usize_8_16 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u16_0_14_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_u16_19_11 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_u16_2_16 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ModuleImportPhase_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PromiseState_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SideEffectType_2_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SideEffectType_4_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ImmutableFlag_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ResizableFlag_4_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SharedFlag_29_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SharedFlag_3_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SharedFlag_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl EscapeKindField {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_AbortReason_53_7_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_AllocationType_53_4_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_NodeType_0_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_AtomicMemoryOrder_27_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_BailoutReason_18_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Builtin_8_20 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CachedTieringDecision_4_3_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_SpreadPosition_7_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CallFeedbackContent_2_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ValueKind_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CodeType_29_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CodeKind_0_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ConvertReceiverMode_30_2 {
    pub const kMask: u32 = 3221225472;
}

impl BitField_DeoptimizeReason_53_7_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FastIterableState_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_DisposableStackState_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl DisposeCallTypeBit {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl DisposeHintBit {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ElementsKind_0_6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ElementsKind_2_6_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ElementsKind_4_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ExtendedMapKind_0_3_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ExternalArrayType_53_4_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Encoding_14_2_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FunctionKind_0_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FunctionKind_16_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FunctionSyntaxKind_7_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_State_0_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_CatchPrediction_0_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Type_0_3_7df2b {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_HoleCheckMode_12_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_InitializationFlag_12_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_InitializationFlag_4_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_InstanceType_20_12 {
    pub const kMask: u32 = 0xfff00000;
}

impl BitField_InstanceType_8_12 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_IsStaticFlag_14_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_IsStaticFlag_23_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_DateTimeStyle_3_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_DateTimeStyle_6_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_HourCycle_0_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Fallback_2_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageDisplay_3_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Style_0_2_f6188 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_1_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_2_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_3_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_4_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_6_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_7_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_8_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Display_9_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_10_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_13_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_16_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_19_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_2_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_22_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_25_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_4_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_6_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_FieldStyle_8_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Separator_28_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Style_0_2_7ba3b {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Style_0_2_bbfa6 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_2_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Numeric_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Granularity_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Type_0_2_93e35 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Type_0_2_48b36 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_KeyedAccessStoreMode_6_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageMode_0_1_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_LanguageMode_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageMode_12_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageMode_4_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageMode_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LanguageMode_7_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LocationType_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_7_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_DepthKind_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Kind_0_4_7db43 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CodeTag_0_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_MachineRepresentation_0_5 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_MachineRepresentation_4_8_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_MaybeAssignedFlag_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_HashFieldType_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ParseRestriction_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ExpressionType_4_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Type_0_3_f1c92 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_4_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PrivateSymbolKind_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyAttributes_2_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyAttributes_6_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyCellType_5_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyConstness_1_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyConstness_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyKind_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_PropertyLocation_5_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_6_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ScopeType_0_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CompilationKind_0_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CompilationState_3_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SpecialValueType_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SlotType_29_3 {
    pub const kMask: u32 = 3758096384;
}

impl BitField_SpeculationMode_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SpeculationMode_28_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl base_BitField_Kind_0_4_09084 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_OnAbruptResume_7_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Value_6_8 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Value_7_7 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Value_8_7 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_dd00 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_HoleCheckState_10_2_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_VariableAllocationInfo_12_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_VariableAllocationInfo_7_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_VariableKind_4_3_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_VariableLocation_0_4_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_VariableLocation_7_3_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_VariableMode_0_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_VariableMode_0_4_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_VariableMode_4_4_u16 {
    pub const kMask: u16 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u16;
}

impl BitField_WeaknessType_3_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl AddressingModeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl ArchOpcodeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl AtomicWidthField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CallFeedbackRelation_26_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl FlagsConditionField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl FlagsModeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ImmediateType_3_2_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Kind_0_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl LaneSizeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LocationKind_3_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl AccessModeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl RecordWriteModeField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_StackCheckKind_23_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SlotUseKind_20_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_SpillType_24_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_BasicPolicy_35_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ExtendedPolicy_36_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Lifetime_39_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_UsePositionHintType_2_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_UsePositionType_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl VectorLengthField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_AssertCondition_60_4_usize {
    pub const kMask: usize = 0xf000000000000000;
}

impl BitField_Mode_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Mode_53_2_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_CheckType_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_LoadType_53_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_BasicBlockType_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_NumberConversionMode_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_OpProperties_32_16_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_AttachedDeoptInfo_1_3 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Opcode_0_16_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Kind_53_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Function_53_4_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ConversionMode_53_1_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ValueRepresentation_9_4 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Type_1_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ParkedGrant_3_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_TriBool_0_2 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Kind_60_3_usize {
    pub const kMask: usize = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl IsExactField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_ExecutionTier_0_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ExecutionTier_2_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ExecutionTier_3_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ExecutionTier_4_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_ForDebugging_5_2_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl IsNullableField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Promise_1_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl RefTypeKindField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Suspend_0_1 {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl TypeKindField {
    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}

impl BitField_Kind_0_3_u8 {
    pub const kMask: u8 = ((1i32 << Self::kShift << Self::kSize) - (1 << Self::kShift)) as u8;
}

impl BitField_u32_17_10_usize {
    pub const kLastUsedBit: i32 = Self::kShift + Self::kSize - 1;
}

impl BitField_bool_30_1 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_0_10 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_0_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_0_13_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_0_2 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_0_29 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_0_5_u8 {
    pub const kNumValues: u8 = (1i32 << Self::kSize) as u8;
}

impl BitField_i32_0_5 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_1_20_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_1_3 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_1_30_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_10_10 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_10_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_10_20 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_10_4 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_11_19 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_16_10_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_2_28 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_21_10_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_23_2 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_23_9 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_25_7 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_26_8_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_29_3 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_3_23 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_3_29 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_31_16_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_4_20 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_4_27 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_4_28 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_4_3 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_41_6_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_47_3_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_5_4 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_5_5 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_50_3_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_i32_6_6 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_7_3 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_i32_8_6 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u8_0_1_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u8_14_6 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u8_26_6 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u8_3_5_u8 {
    pub const kNumValues: u8 = (1i32 << Self::kSize) as u8;
}

impl BitField_u8_48_2_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u8_50_1_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_0_12 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_24 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_29 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_3_u8 {
    pub const kNumValues: u8 = (1i32 << Self::kSize) as u8;
}

impl BitField_u32_0_3_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_0_30 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_30_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_0_31 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_4 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_0_7_u8 {
    pub const kNumValues: u8 = (1i32 << Self::kSize) as u8;
}

impl BitField_u32_0_8 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_1_30 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_1_31 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_11_20 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_12_18 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_13_5 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_15_15 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_16_16 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_17_10_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_19_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_2_29 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_2_30 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_20_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_24_4 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_28_4 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_3_3_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_30_2 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_30_30_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_4_28 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_5_26 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_53_8_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_6_10 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_6_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_6_11_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_u32_6_25 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_6_3 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_7_16 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_7_23 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_8_23 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_8_24 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_9_10 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u32_9_21 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_0_15 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_0_16 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_0_26 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_0_48_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_usize_0_8 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_1_15_u16 {
    pub const kNumValues: u16 = (1i32 << Self::kSize) as u16;
}

impl BitField_usize_16_16_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_usize_2_30 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_2_62_usize {
    pub const kNumValues: usize = 1 << Self::kSize;
}

impl BitField_usize_24_6 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_8_16 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_usize_8_24 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_u16_0_14_u16 {
    pub const kNumValues: u16 = (1i32 << Self::kSize) as u16;
}

impl BitField_u16_19_11 {
    pub const kNumValues: u32 = 1 << Self::kSize;
}

impl BitField_bool_30_1 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_0_10 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_0_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_0_13_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_0_2 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_0_29 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_0_5_u8 {
    pub const kMax: u8 = (Self::kNumValues as i32 - 1) as u8;
}

impl BitField_i32_0_5 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_1_20_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_1_3 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_1_30_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_10_10 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_10_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_10_20 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_10_4 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_11_19 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_16_10_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_2_28 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_21_10_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_23_2 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_23_9 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_25_7 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_26_8_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_29_3 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_3_23 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_3_29 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_31_16_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_4_20 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_4_27 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_4_28 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_4_3 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_41_6_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_47_3_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_5_4 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_5_5 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_50_3_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_i32_6_6 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_7_3 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_i32_8_6 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u8_0_1_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u8_14_6 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u8_26_6 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u8_3_5_u8 {
    pub const kMax: u8 = (Self::kNumValues as i32 - 1) as u8;
}

impl BitField_u8_48_2_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u8_50_1_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_0_12 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_24 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_29 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_3_u8 {
    pub const kMax: u8 = (Self::kNumValues as i32 - 1) as u8;
}

impl BitField_u32_0_3_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_0_30 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_30_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_0_31 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_4 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_0_7_u8 {
    pub const kMax: u8 = (Self::kNumValues as i32 - 1) as u8;
}

impl BitField_u32_0_8 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_1_30 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_1_31 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_11_20 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_12_18 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_13_5 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_15_15 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_16_16 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_17_10_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_19_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_2_29 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_2_30 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_20_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_24_4 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_28_4 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_3_3_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_30_2 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_30_30_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_4_28 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_5_26 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_53_8_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_6_10 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_6_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_6_11_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_u32_6_25 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_6_3 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_7_16 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_7_23 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_8_23 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_8_24 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_9_10 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u32_9_21 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_0_15 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_0_16 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_0_26 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_0_48_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_usize_0_8 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_1_15_u16 {
    pub const kMax: u16 = (Self::kNumValues as i32 - 1) as u16;
}

impl BitField_usize_16_16_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_usize_2_30 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_2_62_usize {
    pub const kMax: usize = Self::kNumValues - 1;
}

impl BitField_usize_24_6 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_8_16 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_usize_8_24 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_u16_0_14_u16 {
    pub const kMax: u16 = (Self::kNumValues as i32 - 1) as u16;
}

impl BitField_u16_19_11 {
    pub const kMax: u32 = Self::kNumValues - 1;
}

impl BitField_bool_30_1 {
    // Tells whether the provided value fits into the bit field.
    #[inline]
    pub unsafe fn is_valid(value: bool) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_0_10 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_0_11 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_0_13_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_0_2 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_0_29 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_0_5_u8 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u8 as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_i32_0_5 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_1_20_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_1_3 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_1_30_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_10_10 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_10_11 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_10_20 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_10_4 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_11_19 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_16_10_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_2_28 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_21_10_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_23_2 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_23_9 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_25_7 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_26_8_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_29_3 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_3_23 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_3_29 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_31_16_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_4_20 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_4_27 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_4_28 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_4_3 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_41_6_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_47_3_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_5_4 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_5_5 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_50_3_usize {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_i32_6_6 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_7_3 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_i32_8_6 {
    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_u8_0_1_usize {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u8_14_6 {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_u8_26_6 {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_u8_3_5_u8 {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_u8_48_2_usize {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u8_50_1_usize {
    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_0_12 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_24 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_29 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_3_u8 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as u8 as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_u32_0_3_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_0_30 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_30_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_0_31 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_4 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_0_7_u8 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as u8 as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_u32_0_8 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_1_30 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_1_31 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_11_20 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_12_18 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_13_5 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_15_15 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_16_16 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_17_10_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_19_11 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_2_29 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_2_30 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_20_11 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_24_4 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_28_4 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_3_3_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_30_2 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_30_30_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_4_28 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_5_26 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_53_8_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_6_10 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_6_11 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_6_11_usize {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) as usize & !Self::kMax) == 0 }
}

impl BitField_u32_6_25 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_6_3 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_7_16 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_7_23 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_8_23 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_8_24 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_9_10 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_u32_9_21 {
    #[inline]
    pub unsafe fn is_valid(value: u32) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_usize_0_15 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_0_16 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_0_26 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_0_48_usize {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_usize_0_8 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_1_15_u16 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u16 as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_usize_16_16_usize {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_usize_2_30 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_2_62_usize {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) & !Self::kMax) == 0 }
}

impl BitField_usize_24_6 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_8_16 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_usize_8_24 {
    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_u16_0_14_u16 {
    #[inline]
    pub unsafe fn is_valid(value: u16) -> bool { (Self::to_value(value) as i32 & !(Self::kMax as i32)) == 0 }
}

impl BitField_u16_19_11 {
    #[inline]
    pub unsafe fn is_valid(value: u16) -> bool { (Self::to_value(value) as u32 & !Self::kMax) == 0 }
}

impl BitField_Operation_53_5_usize {
    // Returns a type U with the bit field value encoded.
    #[inline]
    pub unsafe fn encode(value: Operation) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_bool_0_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_0_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_0_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_0_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_1_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_1_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_1_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_10_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_10_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_11_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_11_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_12_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_13_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_13_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_14_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_15_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_16_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_17_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_18_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_19_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_2_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_2_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_2_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_20_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_21_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_22_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_23_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_24_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_25_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_26_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_27_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_28_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_29_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_3_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_3_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_30_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_31_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_4_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_4_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_40_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_5_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_5_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_51_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_52_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_54_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_56_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_57_1_usize {
    #[inline]
    pub unsafe fn encode(value: bool) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_6_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_6_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_7_1_u8 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u8 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8 }
}

impl BitField_bool_7_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_8_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_8_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_bool_9_1 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_bool_9_1_u16 {
    #[inline]
    pub unsafe fn encode(value: bool) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_i32_0_10 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_0_11 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_0_13_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_0_2 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_0_29 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_0_5_u8 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u8 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_i32_0_5 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_1_20_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_1_3 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_1_30_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_10_10 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_10_11 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_10_20 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_10_4 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_11_19 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_16_10_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_2_28 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_21_10_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_23_2 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_23_9 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_25_7 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_26_8_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_29_3 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_3_23 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_3_29 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_31_16_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_4_20 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_4_27 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_4_28 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_4_3 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_41_6_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_47_3_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_5_4 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_5_5 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_50_3_usize {
    #[inline]
    pub unsafe fn encode(value: i32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_6_6 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_7_3 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_i32_8_6 {
    #[inline]
    pub unsafe fn encode(value: i32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Utf8Variant_0_3 {
    #[inline]
    pub unsafe fn encode(value: Utf8Variant) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_u8_0_1_usize {
    #[inline]
    pub unsafe fn encode(value: u8) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u8_0_8_u16 {
    #[inline]
    pub unsafe fn encode(value: u8) -> u16 { (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16 }
}

impl BitField_u8_14_6 {
    #[inline]
    pub unsafe fn encode(value: u8) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u8_26_6 {
    #[inline]
    pub unsafe fn encode(value: u8) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u8_3_5_u8 {
    #[inline]
    pub unsafe fn encode(value: u8) -> u8 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_u8_48_2_usize {
    #[inline]
    pub unsafe fn encode(value: u8) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u8_48_8_usize {
    #[inline]
    pub unsafe fn encode(value: u8) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_u8_50_1_usize {
    #[inline]
    pub unsafe fn encode(value: u8) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_12 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_24 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_29 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_3_u8 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u8 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_u32_0_3_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_30 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_30_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_31 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_32_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_u32_0_4 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_0_7_u8 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u8 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_u32_0_8 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_1_30 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_1_31 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_11_20 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_12_18 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_13_5 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_15_15 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_16_16 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_17_10_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_19_11 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_2_29 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_2_30 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_20_11 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_24_4 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_28_4 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_3_3_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_3_32_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_u32_30_2 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_30_30_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_4_28 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_5_26 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_53_8_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_6_10 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_6_11 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_6_11_usize {
    #[inline]
    pub unsafe fn encode(value: u32) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_6_25 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_6_3 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_7_16 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_7_23 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_8_23 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_8_24 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_9_10 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u32_9_21 {
    #[inline]
    pub unsafe fn encode(value: u32) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_0_15 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_0_16 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_0_26 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_0_48_usize {
    #[inline]
    pub unsafe fn encode(value: usize) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_0_8 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_1_15_u16 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u16 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u16 as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_usize_16_16_usize {
    #[inline]
    pub unsafe fn encode(value: usize) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_2_30 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_2_62_usize {
    #[inline]
    pub unsafe fn encode(value: usize) -> usize {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_24_6 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_8_16 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_usize_8_24 {
    #[inline]
    pub unsafe fn encode(value: usize) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u16_0_14_u16 {
    #[inline]
    pub unsafe fn encode(value: u16) -> u16 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_u16_19_11 {
    #[inline]
    pub unsafe fn encode(value: u16) -> u32 {
        rt::check!(Self::is_valid(value), V8_Fatal, c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_u16_2_16 {
    #[inline]
    pub unsafe fn encode(value: u16) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ModuleImportPhase_0_2 {
    #[inline]
    pub unsafe fn encode(value: ModuleImportPhase) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PromiseState_0_2 {
    #[inline]
    pub unsafe fn encode(value: Promise_PromiseState) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_SideEffectType_2_2 {
    #[inline]
    pub unsafe fn encode(value: SideEffectType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SideEffectType_4_2 {
    #[inline]
    pub unsafe fn encode(value: SideEffectType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ImmutableFlag_5_1 {
    #[inline]
    pub unsafe fn encode(value: ImmutableFlag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ResizableFlag_4_1 {
    #[inline]
    pub unsafe fn encode(value: ResizableFlag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SharedFlag_29_1 {
    #[inline]
    pub unsafe fn encode(value: SharedFlag) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_SharedFlag_3_1 {
    #[inline]
    pub unsafe fn encode(value: SharedFlag) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_SharedFlag_5_1 {
    #[inline]
    pub unsafe fn encode(value: SharedFlag) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_AbortReason_53_7_usize {
    #[inline]
    pub unsafe fn encode(value: AbortReason) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_AllocationType_53_4_usize {
    #[inline]
    pub unsafe fn encode(value: AllocationType) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_NodeType_0_6 {
    #[inline]
    pub unsafe fn encode(value: AstNode_NodeType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_AtomicMemoryOrder_27_1 {
    #[inline]
    pub unsafe fn encode(value: AtomicMemoryOrder) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_BailoutReason_18_4 {
    #[inline]
    pub unsafe fn encode(value: BailoutReason) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Builtin_8_20 {
    #[inline]
    pub unsafe fn encode(value: Builtin) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_CachedTieringDecision_4_3_u8 {
    #[inline]
    pub unsafe fn encode(value: CachedTieringDecision) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_SpreadPosition_7_2 {
    #[inline]
    pub unsafe fn encode(value: CallBase_SpreadPosition) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ValueKind_0_2 {
    #[inline]
    pub unsafe fn encode(value: ClassBoilerplate_ValueKind) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_CodeType_29_2 {
    #[inline]
    pub unsafe fn encode(value: CodeEntry_CodeType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_CodeKind_0_4 {
    #[inline]
    pub unsafe fn encode(value: CodeKind) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ConvertReceiverMode_30_2 {
    #[inline]
    pub unsafe fn encode(value: ConvertReceiverMode) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_DeoptimizeReason_53_7_usize {
    #[inline]
    pub unsafe fn encode(value: DeoptimizeReason) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FastIterableState_0_2 {
    #[inline]
    pub unsafe fn encode(value: DescriptorArray_FastIterableState) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_DisposableStackState_0_1 {
    #[inline]
    pub unsafe fn encode(value: DisposableStackState) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl DisposeCallTypeBit {
    #[inline]
    pub unsafe fn encode(value: DisposeMethodCallType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl DisposeHintBit {
    #[inline]
    pub unsafe fn encode(value: DisposeMethodHint) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ElementsKind_0_6 {
    #[inline]
    pub unsafe fn encode(value: ElementsKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ElementsKind_2_6_u8 {
    #[inline]
    pub unsafe fn encode(value: ElementsKind) -> u8 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ElementsKind_4_3 {
    #[inline]
    pub unsafe fn encode(value: ElementsKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ElementsKind_9_8 {
    #[inline]
    pub unsafe fn encode(value: ElementsKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ExtendedMapKind_0_3_u8 {
    #[inline]
    pub unsafe fn encode(value: ExtendedMapKind) -> u8 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ExternalArrayType_53_4_usize {
    #[inline]
    pub unsafe fn encode(value: ExternalArrayType) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Encoding_14_2_usize {
    #[inline]
    pub unsafe fn encode(value: FieldIndex_Encoding) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FunctionKind_0_5 {
    #[inline]
    pub unsafe fn encode(value: FunctionKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FunctionKind_16_5 {
    #[inline]
    pub unsafe fn encode(value: FunctionKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FunctionSyntaxKind_7_3 {
    #[inline]
    pub unsafe fn encode(value: FunctionSyntaxKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_State_0_2_u8 {
    #[inline]
    pub unsafe fn encode(value: GlobalHandles_Node_State) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_CatchPrediction_0_3 {
    #[inline]
    pub unsafe fn encode(value: HandlerTable_CatchPrediction) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_3_7df2b {
    #[inline]
    pub unsafe fn encode(value: HeapGraphEdge_Type) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_HoleCheckMode_12_1 {
    #[inline]
    pub unsafe fn encode(value: HoleCheckMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_InitializationFlag_12_1_u16 {
    #[inline]
    pub unsafe fn encode(value: InitializationFlag) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_InitializationFlag_4_1 {
    #[inline]
    pub unsafe fn encode(value: InitializationFlag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_InstanceType_20_12 {
    #[inline]
    pub unsafe fn encode(value: InstanceType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_InstanceType_8_12 {
    #[inline]
    pub unsafe fn encode(value: InstanceType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_IsStaticFlag_14_1_u16 {
    #[inline]
    pub unsafe fn encode(value: IsStaticFlag) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_IsStaticFlag_23_1 {
    #[inline]
    pub unsafe fn encode(value: IsStaticFlag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_DateTimeStyle_3_3 {
    #[inline]
    pub unsafe fn encode(value: JSDateTimeFormat_DateTimeStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_DateTimeStyle_6_3 {
    #[inline]
    pub unsafe fn encode(value: JSDateTimeFormat_DateTimeStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_HourCycle_0_3 {
    #[inline]
    pub unsafe fn encode(value: JSDateTimeFormat_HourCycle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Fallback_2_1 {
    #[inline]
    pub unsafe fn encode(value: JSDisplayNames_Fallback) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageDisplay_3_1 {
    #[inline]
    pub unsafe fn encode(value: JSDisplayNames_LanguageDisplay) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Style_0_2_f6188 {
    #[inline]
    pub unsafe fn encode(value: JSDisplayNames_Style) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_0_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_1_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_2_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_3_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_4_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_5_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_6_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_7_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_8_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Display_9_1 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Display) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_10_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_13_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_16_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_19_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_2_2 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_22_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_25_3 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_4_2 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_6_2 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_FieldStyle_8_2 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_FieldStyle) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Separator_28_2 {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Separator) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Style_0_2_7ba3b {
    #[inline]
    pub unsafe fn encode(value: JSDurationFormat_Style) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Style_0_2_bbfa6 {
    #[inline]
    pub unsafe fn encode(value: JSListFormat_Style) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Type_2_2 {
    #[inline]
    pub unsafe fn encode(value: JSListFormat_Type) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Type_0_1 {
    #[inline]
    pub unsafe fn encode(value: JSPluralRules_Type) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Numeric_0_1 {
    #[inline]
    pub unsafe fn encode(value: JSRelativeTimeFormat_Numeric) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Granularity_0_2 {
    #[inline]
    pub unsafe fn encode(value: JSSegmenter_Granularity) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_2_93e35 {
    #[inline]
    pub unsafe fn encode(value: JsonParser_u8_JsonContinuation_Type) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_2_48b36 {
    #[inline]
    pub unsafe fn encode(value: JsonParser_u16_JsonContinuation_Type) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_KeyedAccessStoreMode_6_2 {
    #[inline]
    pub unsafe fn encode(value: KeyedAccessStoreMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageMode_0_1_u8 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u8 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_LanguageMode_0_1 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageMode_12_1 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageMode_4_1 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageMode_5_1 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LanguageMode_7_1 {
    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LocationType_0_1 {
    #[inline]
    pub unsafe fn encode(value: LinkageLocation_LocationType) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Type_7_4 {
    #[inline]
    pub unsafe fn encode(value: Literal_Type) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_DepthKind_0_2 {
    #[inline]
    pub unsafe fn encode(value: LiteralBoilerplateBuilder_DepthKind) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Kind_0_4_7db43 {
    #[inline]
    pub unsafe fn encode(value: LoadHandler_Kind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_CodeTag_0_4 {
    #[inline]
    pub unsafe fn encode(value: LogEventListener_CodeTag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_MachineRepresentation_0_5 {
    #[inline]
    pub unsafe fn encode(value: MachineRepresentation) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_MachineRepresentation_4_8_usize {
    #[inline]
    pub unsafe fn encode(value: MachineRepresentation) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_MaybeAssignedFlag_5_1 {
    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_HashFieldType_0_2 {
    #[inline]
    pub unsafe fn encode(value: Name_HashFieldType) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ParseRestriction_5_1 {
    #[inline]
    pub unsafe fn encode(value: ParseRestriction) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ExpressionType_4_4 {
    #[inline]
    pub unsafe fn encode(value: PreParserExpression_ExpressionType) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_3_f1c92 {
    #[inline]
    pub unsafe fn encode(value: PreParserExpression_Type) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Type_4_8 {
    #[inline]
    pub unsafe fn encode(value: PreParserIdentifier_Type) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PrivateSymbolKind_0_2 {
    #[inline]
    pub unsafe fn encode(value: PrivateSymbolKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyAttributes_2_3 {
    #[inline]
    pub unsafe fn encode(value: PropertyAttributes) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_PropertyAttributes_6_3 {
    #[inline]
    pub unsafe fn encode(value: PropertyAttributes) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_PropertyCellType_5_3 {
    #[inline]
    pub unsafe fn encode(value: PropertyCellType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyConstness_1_1 {
    #[inline]
    pub unsafe fn encode(value: PropertyConstness) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyConstness_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: PropertyConstness) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyKind_0_1 {
    #[inline]
    pub unsafe fn encode(value: PropertyKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_PropertyLocation_5_1 {
    #[inline]
    pub unsafe fn encode(value: PropertyLocation) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Kind_17_3 {
    #[inline]
    pub unsafe fn encode(value: Representation_Kind) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Type_6_2 {
    #[inline]
    pub unsafe fn encode(value: ReturnStatement_Type) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ScopeType_0_4 {
    #[inline]
    pub unsafe fn encode(value: ScopeType) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_CompilationKind_0_3 {
    #[inline]
    pub unsafe fn encode(value: Script_CompilationKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_CompilationState_3_1 {
    #[inline]
    pub unsafe fn encode(value: Script_CompilationState) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SpecialValueType_0_2 {
    #[inline]
    pub unsafe fn encode(value: SerializerReference_SpecialValueType) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SlotType_29_3 {
    #[inline]
    pub unsafe fn encode(value: SlotType) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_SpeculationMode_0_2 {
    #[inline]
    pub unsafe fn encode(value: SpeculationMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SpeculationMode_28_2 {
    #[inline]
    pub unsafe fn encode(value: SpeculationMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl base_BitField_Kind_0_4_09084 {
    #[inline]
    pub unsafe fn encode(value: StoreHandler_Kind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_OnAbruptResume_7_1 {
    #[inline]
    pub unsafe fn encode(value: Suspend_OnAbruptResume) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Value_6_8 {
    #[inline]
    pub unsafe fn encode(value: Token_Value) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Value_7_7 {
    #[inline]
    pub unsafe fn encode(value: Token_Value) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Value_8_7 {
    #[inline]
    pub unsafe fn encode(value: Token_Value) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: TypedArrayAccessMode) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_dd00 {
    #[inline]
    pub unsafe fn encode(value: Variable_ForceHoleInitializationFlag) -> u16 {
        (Self::to_value(value) as u16 as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_HoleCheckState_10_2_u16 {
    #[inline]
    pub unsafe fn encode(value: Variable_HoleCheckState) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_VariableAllocationInfo_12_2 {
    #[inline]
    pub unsafe fn encode(value: VariableAllocationInfo) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_VariableAllocationInfo_7_2 {
    #[inline]
    pub unsafe fn encode(value: VariableAllocationInfo) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_VariableKind_4_3_u16 {
    #[inline]
    pub unsafe fn encode(value: VariableKind) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_VariableLocation_0_4_u16 {
    #[inline]
    pub unsafe fn encode(value: VariableLocation) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_VariableLocation_7_3_u16 {
    #[inline]
    pub unsafe fn encode(value: VariableLocation) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_VariableMode_0_4 {
    #[inline]
    pub unsafe fn encode(value: VariableMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_VariableMode_0_4_u16 {
    #[inline]
    pub unsafe fn encode(value: VariableMode) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_VariableMode_4_4_u16 {
    #[inline]
    pub unsafe fn encode(value: VariableMode) -> u16 {
        (Self::to_value(value) as i32).wrapping_shl(Self::kShift as u32) as u16
    }
}

impl BitField_WeaknessType_3_2_u8 {
    #[inline]
    pub unsafe fn encode(value: WeaknessType) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl AddressingModeField {
    #[inline]
    pub unsafe fn encode(value: AddressingMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl ArchOpcodeField {
    #[inline]
    pub unsafe fn encode(value: ArchOpcode) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl AtomicWidthField {
    #[inline]
    pub unsafe fn encode(value: AtomicWidth) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_CallFeedbackRelation_26_2 {
    #[inline]
    pub unsafe fn encode(value: CallFeedbackRelation) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl FlagsConditionField {
    #[inline]
    pub unsafe fn encode(value: FlagsCondition) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl FlagsModeField {
    #[inline]
    pub unsafe fn encode(value: FlagsMode) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ImmediateType_3_2_usize {
    #[inline]
    pub unsafe fn encode(value: ImmediateOperand_ImmediateType) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Kind_0_3_usize {
    #[inline]
    pub unsafe fn encode(value: InstructionOperand_Kind) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl LaneSizeField {
    #[inline]
    pub unsafe fn encode(value: LaneSize) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_LocationKind_3_1_usize {
    #[inline]
    pub unsafe fn encode(value: LocationOperand_LocationKind) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl AccessModeField {
    #[inline]
    pub unsafe fn encode(value: MemoryAccessMode) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl RecordWriteModeField {
    #[inline]
    pub unsafe fn encode(value: RecordWriteMode) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_StackCheckKind_23_2 {
    #[inline]
    pub unsafe fn encode(value: StackCheckKind) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SlotUseKind_20_2 {
    #[inline]
    pub unsafe fn encode(value: TopLevelLiveRange_SlotUseKind) -> u32 {
        Self::to_value(value).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_SpillType_24_2 {
    #[inline]
    pub unsafe fn encode(value: TopLevelLiveRange_SpillType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_BasicPolicy_35_1_usize {
    #[inline]
    pub unsafe fn encode(value: UnallocatedOperand_BasicPolicy) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ExtendedPolicy_36_3_usize {
    #[inline]
    pub unsafe fn encode(value: UnallocatedOperand_ExtendedPolicy) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Lifetime_39_1_usize {
    #[inline]
    pub unsafe fn encode(value: UnallocatedOperand_Lifetime) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_UsePositionHintType_2_3 {
    #[inline]
    pub unsafe fn encode(value: UsePositionHintType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_UsePositionType_0_2 {
    #[inline]
    pub unsafe fn encode(value: UsePositionType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl VectorLengthField {
    #[inline]
    pub unsafe fn encode(value: VectorLength) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_AssertCondition_60_4_usize {
    #[inline]
    pub unsafe fn encode(value: AssertCondition) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Mode_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Mode_53_2_usize {
    #[inline]
    pub unsafe fn encode(value: CallKnownApiFunction_Mode) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_CheckType_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: CheckType) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_LoadType_53_3_usize {
    #[inline]
    pub unsafe fn encode(value: LoadType) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_BasicBlockType_0_2 {
    #[inline]
    pub unsafe fn encode(value: MergePointInterpreterFrameState_BasicBlockType) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_NumberConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: NumberConversionMode) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_OpProperties_32_16_usize {
    #[inline]
    pub unsafe fn encode(value: OpProperties) -> usize {
        (Self::to_value(value).to_u32() as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Opcode_0_16_usize {
    #[inline]
    pub unsafe fn encode(value: Opcode) -> usize { (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Kind_53_3_usize {
    #[inline]
    pub unsafe fn encode(value: StoreMap_Kind) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Function_53_4_usize {
    #[inline]
    pub unsafe fn encode(value: Throw_Function) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn encode(value: ToString_ConversionMode) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_ValueRepresentation_9_4 {
    #[inline]
    pub unsafe fn encode(value: ValueRepresentation) -> u32 {
        (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32)
    }
}

impl BitField_Type_1_1 {
    #[inline]
    pub unsafe fn encode(value: Lookaround_Type) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ParkedGrant_3_2 {
    #[inline]
    pub unsafe fn encode(value: ParkedGrant) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_TriBool_0_2 {
    #[inline]
    pub unsafe fn encode(value: Trace_TriBool) -> u32 { Self::to_value(value).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Kind_60_3_usize {
    #[inline]
    pub unsafe fn encode(value: ConstantExpression_Kind) -> usize {
        (Self::to_value(value) as usize).wrapping_shl(Self::kShift as u32)
    }
}

impl IsExactField {
    #[inline]
    pub unsafe fn encode(value: Exactness) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_ExecutionTier_0_2_u8 {
    #[inline]
    pub unsafe fn encode(value: ExecutionTier) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ExecutionTier_2_2_u8 {
    #[inline]
    pub unsafe fn encode(value: ExecutionTier) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ExecutionTier_3_2_u8 {
    #[inline]
    pub unsafe fn encode(value: ExecutionTier) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ExecutionTier_4_2_u8 {
    #[inline]
    pub unsafe fn encode(value: ExecutionTier) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_ForDebugging_5_2_u8 {
    #[inline]
    pub unsafe fn encode(value: ForDebugging) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl IsNullableField {
    #[inline]
    pub unsafe fn encode(value: Nullability) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Promise_1_1 {
    #[inline]
    pub unsafe fn encode(value: Promise) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl RefTypeKindField {
    #[inline]
    pub unsafe fn encode(value: RefTypeKind) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Suspend_0_1 {
    #[inline]
    pub unsafe fn encode(value: Suspend) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl TypeKindField {
    #[inline]
    pub unsafe fn encode(value: TypeKind) -> u32 { (Self::to_value(value) as u32).wrapping_shl(Self::kShift as u32) }
}

impl BitField_Kind_0_3_u8 {
    #[inline]
    pub unsafe fn encode(value: WasmCode_Kind) -> u8 {
        (Self::to_value(value) as u8 as i32).wrapping_shl(Self::kShift as u32) as u8
    }
}

impl BitField_Operation_53_5_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: Operation) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_0_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_0_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: bool) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_0_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_1_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_1_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_1_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_10_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_10_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_11_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_11_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_12_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_13_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_14_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_15_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_16_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_17_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_18_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_19_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_2_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_2_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_2_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_20_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_21_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_22_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_23_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_24_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_25_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_26_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_27_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_28_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_29_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_3_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_3_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_30_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_31_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_4_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_4_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_5_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_51_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: bool) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_52_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: bool) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_53_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: bool) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_57_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: bool) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_6_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_6_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_7_1_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: bool) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_7_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_8_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_8_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_9_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: bool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_bool_9_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: bool) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_0_10 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_1_20_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: i32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_1_30_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: i32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_10_10 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_10_11 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_10_20 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_10_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_2_28 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_21_10_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: i32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_29_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_31_16_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: i32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_4_20 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_4_27 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_5_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_6_6 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_i32_8_6 {
    #[inline]
    pub unsafe fn update(previous: u32, value: i32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_0_8_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: u8) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_14_6 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u8) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_3_5_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: u8) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_48_2_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: u8) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_48_8_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: u8) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u8_50_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: u8) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_0_29 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_0_3_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: u32) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_0_30 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_0_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_1_30 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_11_20 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_13_5 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_2_29 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_24_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_3_32_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: u32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_5_26 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_53_8_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: u32) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_6_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_7_16 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_7_23 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_8_23 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_8_24 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_9_10 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_u32_9_21 {
    #[inline]
    pub unsafe fn update(previous: u32, value: u32) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_usize_0_48_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: usize) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_usize_16_16_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: usize) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ModuleImportPhase_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ModuleImportPhase) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_PromiseState_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Promise_PromiseState) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_SideEffectType_2_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: SideEffectType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_SideEffectType_4_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: SideEffectType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ImmutableFlag_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ImmutableFlag) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ResizableFlag_4_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ResizableFlag) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_SharedFlag_3_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: SharedFlag) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_SharedFlag_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: SharedFlag) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_AllocationType_53_4_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: AllocationType) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_BailoutReason_18_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: BailoutReason) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Builtin_8_20 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Builtin) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_CachedTieringDecision_4_3_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: CachedTieringDecision) -> u8 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FastIterableState_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: DescriptorArray_FastIterableState) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_DisposableStackState_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: DisposableStackState) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ElementsKind_0_6 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ElementsKind) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ElementsKind_2_6_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: ElementsKind) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ElementsKind_4_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ElementsKind) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ExtendedMapKind_0_3_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: ExtendedMapKind) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_FunctionKind_0_5 {
    #[inline]
    pub unsafe fn update(previous: u32, value: FunctionKind) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_FunctionKind_16_5 {
    #[inline]
    pub unsafe fn update(previous: u32, value: FunctionKind) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_FunctionSyntaxKind_7_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: FunctionSyntaxKind) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_State_0_2_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: GlobalHandles_Node_State) -> u8 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_HoleCheckMode_12_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: HoleCheckMode) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_InitializationFlag_12_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: InitializationFlag) -> u16 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_InstanceType_20_12 {
    #[inline]
    pub unsafe fn update(previous: u32, value: InstanceType) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_InstanceType_8_12 {
    #[inline]
    pub unsafe fn update(previous: u32, value: InstanceType) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_IsStaticFlag_14_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: IsStaticFlag) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_DateTimeStyle_3_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDateTimeFormat_DateTimeStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_DateTimeStyle_6_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDateTimeFormat_DateTimeStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_HourCycle_0_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDateTimeFormat_HourCycle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Fallback_2_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDisplayNames_Fallback) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_LanguageDisplay_3_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDisplayNames_LanguageDisplay) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl base_BitField_Style_0_2_f6188 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDisplayNames_Style) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_1_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_2_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_3_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_4_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_6_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_7_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_8_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Display_9_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Display) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_10_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_13_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_16_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_19_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_2_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_22_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_25_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_4_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_6_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_FieldStyle_8_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_FieldStyle) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Separator_28_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Separator) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl base_BitField_Style_0_2_7ba3b {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSDurationFormat_Style) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl base_BitField_Style_0_2_bbfa6 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSListFormat_Style) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Type_2_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSListFormat_Type) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Type_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSPluralRules_Type) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Numeric_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSRelativeTimeFormat_Numeric) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Granularity_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JSSegmenter_Granularity) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl base_BitField_Type_0_2_93e35 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JsonParser_u8_JsonContinuation_Type) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl base_BitField_Type_0_2_48b36 {
    #[inline]
    pub unsafe fn update(previous: u32, value: JsonParser_u16_JsonContinuation_Type) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_LanguageMode_12_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LanguageMode) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_LanguageMode_4_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LanguageMode) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_LanguageMode_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LanguageMode) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_LanguageMode_7_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LanguageMode) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Type_7_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Literal_Type) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_DepthKind_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LiteralBoilerplateBuilder_DepthKind) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_CodeTag_0_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: LogEventListener_CodeTag) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_MachineRepresentation_4_8_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: MachineRepresentation) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: MaybeAssignedFlag) -> u16 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ParseRestriction_5_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ParseRestriction) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_PrivateSymbolKind_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: PrivateSymbolKind) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_PropertyAttributes_2_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: PropertyAttributes) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_PropertyAttributes_6_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: PropertyAttributes) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_PropertyCellType_5_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: PropertyCellType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ScopeType_0_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ScopeType) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_CompilationKind_0_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Script_CompilationKind) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_CompilationState_3_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Script_CompilationState) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_SpeculationMode_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: SpeculationMode) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Value_6_8 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Token_Value) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_HoleCheckState_10_2_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: Variable_HoleCheckState) -> u16 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_VariableAllocationInfo_12_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: VariableAllocationInfo) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_VariableAllocationInfo_7_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: VariableAllocationInfo) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_VariableLocation_0_4_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: VariableLocation) -> u16 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_VariableLocation_7_3_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: VariableLocation) -> u16 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_VariableMode_0_4_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: VariableMode) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_VariableMode_4_4_u16 {
    #[inline]
    pub unsafe fn update(previous: u16, value: VariableMode) -> u16 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_WeaknessType_3_2_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: WeaknessType) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Kind_0_3_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: InstructionOperand_Kind) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_SlotUseKind_20_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: TopLevelLiveRange_SlotUseKind) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_SpillType_24_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: TopLevelLiveRange_SpillType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_UsePositionHintType_2_3 {
    #[inline]
    pub unsafe fn update(previous: u32, value: UsePositionHintType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_UsePositionType_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: UsePositionType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_CheckType_53_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: CheckType) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_BasicBlockType_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: MergePointInterpreterFrameState_BasicBlockType) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_NumberConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: NumberConversionMode) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_OpProperties_32_16_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: OpProperties) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Opcode_0_16_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: Opcode) -> usize { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Function_53_4_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: Throw_Function) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn update(previous: usize, value: ToString_ConversionMode) -> usize {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ValueRepresentation_9_4 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ValueRepresentation) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_Type_1_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Lookaround_Type) -> u32 {
        (previous & !Self::kMask) | Self::encode(value)
    }
}

impl BitField_ParkedGrant_3_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: ParkedGrant) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_TriBool_0_2 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Trace_TriBool) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl IsExactField {
    #[inline]
    pub unsafe fn update(previous: u32, value: Exactness) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ExecutionTier_0_2_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: ExecutionTier) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ExecutionTier_2_2_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: ExecutionTier) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_ExecutionTier_4_2_u8 {
    #[inline]
    pub unsafe fn update(previous: u8, value: ExecutionTier) -> u8 { (previous & !Self::kMask) | Self::encode(value) }
}

impl IsNullableField {
    #[inline]
    pub unsafe fn update(previous: u32, value: Nullability) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl RefTypeKindField {
    #[inline]
    pub unsafe fn update(previous: u32, value: RefTypeKind) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Suspend_0_1 {
    #[inline]
    pub unsafe fn update(previous: u32, value: Suspend) -> u32 { (previous & !Self::kMask) | Self::encode(value) }
}

impl BitField_Operation_53_5_usize {
    // Extracts the bit field from the value.
    #[inline]
    pub unsafe fn decode(value: usize) -> Operation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Operation
    }
}

impl BitField_bool_0_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_0_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_0_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_1_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_1_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_1_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_1_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_10_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_10_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_11_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_11_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_12_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_13_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_13_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_14_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_15_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_15_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_16_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_17_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_18_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_19_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_2_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_2_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_2_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_20_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_21_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_22_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_23_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_24_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_25_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_26_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_27_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_28_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_29_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_3_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_3_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_30_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_31_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_4_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_4_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_40_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_5_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_51_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_52_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_54_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_56_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_57_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_6_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_6_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_7_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_7_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_8_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_8_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_9_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_bool_9_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> bool { (value & Self::kMask) != 0 }
}

impl BitField_i32_0_10 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_0_11 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_0_13_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_0_29 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_0_5_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> i32 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) }
}

impl BitField_i32_0_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_1_20_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_1_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_1_30_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_10_10 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_10_11 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_10_20 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_10_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_11_19 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_16_10_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_2_28 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_21_10_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_23_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_23_9 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_25_7 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_26_8_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_29_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_3_23 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_3_29 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_31_16_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_4_20 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_4_27 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_4_28 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_4_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_41_6_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_47_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_5_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_5_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_50_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_6_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_7_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_i32_8_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> i32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as i32 }
}

impl BitField_Utf8Variant_0_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Utf8Variant {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Utf8Variant
    }
}

impl BitField_u8_0_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_0_8_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> u8 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_14_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_26_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_3_5_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> u8 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_48_2_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_48_8_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u8_50_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u8 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u8 }
}

impl BitField_u32_0_12 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_24 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_3_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> u32 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_0_30 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_30_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_0_31 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_32_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_0_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_0_7_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> u32 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_1_30 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_1_31 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_11_20 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_12_18 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_13_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_15_15 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_16_16 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_19_11 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_2_24 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_2_29 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_2_30 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_24_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_28_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_3_29 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_3_32_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_30_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_30_30_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_32_20_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_4_28 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_5_26 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_52_11_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_53_8_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32 }
}

impl BitField_u32_6_11 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_6_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_7_16 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_7_23 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_8_23 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_8_24 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_9_10 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_u32_9_21 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u32 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_usize_0_15 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_0_16 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_0_26 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_0_48_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_usize_0_8 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_1_15_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> usize {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as usize
    }
}

impl BitField_usize_16_16_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_usize_2_30 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_2_62_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_usize_24_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_usize_3_61_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_usize_8_16 {
    #[inline]
    pub unsafe fn decode(value: u32) -> usize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as usize }
}

impl BitField_u16_0_14_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> u16 { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as u16 }
}

impl BitField_u16_19_11 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u16 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u16 }
}

impl BitField_u16_2_16 {
    #[inline]
    pub unsafe fn decode(value: u32) -> u16 { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as u16 }
}

impl BitField_ModuleImportPhase_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ModuleImportPhase {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ModuleImportPhase
    }
}

impl BitField_PromiseState_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Promise_PromiseState { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_SideEffectType_2_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SideEffectType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as SideEffectType
    }
}

impl BitField_SideEffectType_4_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SideEffectType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as SideEffectType
    }
}

impl BitField_ImmutableFlag_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ImmutableFlag { ImmutableFlag::new((value & Self::kMask) != 0) }
}

impl BitField_ResizableFlag_4_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ResizableFlag { ResizableFlag::new((value & Self::kMask) != 0) }
}

impl BitField_SharedFlag_29_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SharedFlag { SharedFlag::base_new_bool_ref_758fd((value & Self::kMask) != 0) }
}

impl BitField_SharedFlag_3_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SharedFlag { SharedFlag::base_new_bool_ref_758fd((value & Self::kMask) != 0) }
}

impl BitField_SharedFlag_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SharedFlag { SharedFlag::base_new_bool_ref_758fd((value & Self::kMask) != 0) }
}

impl EscapeKindField {
    #[inline]
    pub unsafe fn decode(value: u8) -> EscapeKind {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as EscapeKind
    }
}

impl BitField_AbortReason_53_7_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> AbortReason {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AbortReason
    }
}

impl BitField_AllocationType_53_4_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> AllocationType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AllocationType
    }
}

impl BitField_NodeType_0_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> AstNode_NodeType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AstNode_NodeType
    }
}

impl BitField_AtomicMemoryOrder_27_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> AtomicMemoryOrder {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AtomicMemoryOrder
    }
}

impl BitField_BailoutReason_18_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> BailoutReason {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as BailoutReason
    }
}

impl BitField_Builtin_8_20 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Builtin { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Builtin }
}

impl BitField_CachedTieringDecision_4_3_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> CachedTieringDecision {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_SpreadPosition_7_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> CallBase_SpreadPosition {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_CallFeedbackContent_2_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> CallFeedbackContent {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CallFeedbackContent
    }
}

impl BitField_ValueKind_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ClassBoilerplate_ValueKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_CodeType_29_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> CodeEntry_CodeType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CodeEntry_CodeType
    }
}

impl BitField_CodeKind_0_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> CodeKind { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CodeKind }
}

impl BitField_ConvertReceiverMode_30_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ConvertReceiverMode { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_DeoptimizeReason_53_7_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> DeoptimizeReason {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as DeoptimizeReason
    }
}

impl BitField_FastIterableState_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> DescriptorArray_FastIterableState {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as DescriptorArray_FastIterableState
    }
}

impl BitField_DisposableStackState_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> DisposableStackState {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as DisposableStackState
    }
}

impl DisposeCallTypeBit {
    #[inline]
    pub unsafe fn decode(value: u32) -> DisposeMethodCallType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as DisposeMethodCallType
    }
}

impl DisposeHintBit {
    #[inline]
    pub unsafe fn decode(value: u32) -> DisposeMethodHint {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as DisposeMethodHint
    }
}

impl BitField_ElementsKind_0_6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ElementsKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ElementsKind
    }
}

impl BitField_ElementsKind_2_6_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ElementsKind {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ElementsKind
    }
}

impl BitField_ElementsKind_4_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ElementsKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ElementsKind
    }
}

impl BitField_ExtendedMapKind_0_3_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ExtendedMapKind {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ExtendedMapKind
    }
}

impl BitField_ExternalArrayType_53_4_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> ExternalArrayType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ExternalArrayType
    }
}

impl BitField_Encoding_14_2_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> FieldIndex_Encoding {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as FieldIndex_Encoding
    }
}

impl BitField_FunctionKind_0_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> FunctionKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as FunctionKind
    }
}

impl BitField_FunctionKind_16_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> FunctionKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as FunctionKind
    }
}

impl BitField_FunctionSyntaxKind_7_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> FunctionSyntaxKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as FunctionSyntaxKind
    }
}

impl BitField_State_0_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> GlobalHandles_Node_State {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as GlobalHandles_Node_State
    }
}

impl BitField_CatchPrediction_0_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> HandlerTable_CatchPrediction {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_3_7df2b {
    #[inline]
    pub unsafe fn decode(value: u32) -> HeapGraphEdge_Type { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_HoleCheckMode_12_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> HoleCheckMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as HoleCheckMode
    }
}

impl BitField_InitializationFlag_12_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> InitializationFlag {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as InitializationFlag
    }
}

impl BitField_InitializationFlag_4_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> InitializationFlag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as InitializationFlag
    }
}

impl BitField_InstanceType_20_12 {
    #[inline]
    pub unsafe fn decode(value: u32) -> InstanceType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as InstanceType
    }
}

impl BitField_InstanceType_8_12 {
    #[inline]
    pub unsafe fn decode(value: u32) -> InstanceType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as InstanceType
    }
}

impl BitField_IsStaticFlag_14_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> IsStaticFlag {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as IsStaticFlag
    }
}

impl BitField_IsStaticFlag_23_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> IsStaticFlag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as IsStaticFlag
    }
}

impl BitField_DateTimeStyle_3_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDateTimeFormat_DateTimeStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDateTimeFormat_DateTimeStyle
    }
}

impl BitField_DateTimeStyle_6_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDateTimeFormat_DateTimeStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDateTimeFormat_DateTimeStyle
    }
}

impl BitField_HourCycle_0_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDateTimeFormat_HourCycle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDateTimeFormat_HourCycle
    }
}

impl BitField_Fallback_2_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDisplayNames_Fallback {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDisplayNames_Fallback
    }
}

impl BitField_LanguageDisplay_3_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDisplayNames_LanguageDisplay {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDisplayNames_LanguageDisplay
    }
}

impl base_BitField_Style_0_2_f6188 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDisplayNames_Style {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDisplayNames_Style
    }
}

impl BitField_Display_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_1_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_2_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_3_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_4_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_6_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_7_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_8_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_Display_9_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Display {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Display
    }
}

impl BitField_FieldStyle_10_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_13_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_16_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_19_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_2_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_22_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_25_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_4_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_6_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_FieldStyle_8_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_FieldStyle {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_FieldStyle
    }
}

impl BitField_Separator_28_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Separator {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Separator
    }
}

impl base_BitField_Style_0_2_7ba3b {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormat_Style {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSDurationFormat_Style
    }
}

impl base_BitField_Style_0_2_bbfa6 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSListFormat_Style {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSListFormat_Style
    }
}

impl BitField_Type_2_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSListFormat_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSListFormat_Type
    }
}

impl BitField_Type_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSPluralRules_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSPluralRules_Type
    }
}

impl BitField_Numeric_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSRelativeTimeFormat_Numeric {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSRelativeTimeFormat_Numeric
    }
}

impl BitField_Granularity_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JSSegmenter_Granularity {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JSSegmenter_Granularity
    }
}

impl base_BitField_Type_0_2_93e35 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JsonParser_u8_JsonContinuation_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JsonParser_u8_JsonContinuation_Type
    }
}

impl base_BitField_Type_0_2_48b36 {
    #[inline]
    pub unsafe fn decode(value: u32) -> JsonParser_u16_JsonContinuation_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as JsonParser_u16_JsonContinuation_Type
    }
}

impl BitField_KeyedAccessStoreMode_6_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> KeyedAccessStoreMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as KeyedAccessStoreMode
    }
}

impl BitField_LanguageMode_0_1_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LanguageMode_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LanguageMode_12_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LanguageMode_4_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LanguageMode_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LanguageMode_7_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageMode { (value & Self::kMask) != 0 }
}

impl BitField_LocationType_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LinkageLocation_LocationType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_Type_7_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Literal_Type { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_DepthKind_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LiteralBoilerplateBuilder_DepthKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl base_BitField_Kind_0_4_7db43 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LoadHandler_Kind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as LoadHandler_Kind
    }
}

impl BitField_CodeTag_0_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> LogEventListener_CodeTag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as LogEventListener_CodeTag
    }
}

impl BitField_MachineRepresentation_0_5 {
    #[inline]
    pub unsafe fn decode(value: u32) -> MachineRepresentation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MachineRepresentation
    }
}

impl BitField_MachineRepresentation_4_8_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> MachineRepresentation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MachineRepresentation
    }
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> MaybeAssignedFlag {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as MaybeAssignedFlag
    }
}

impl BitField_MaybeAssignedFlag_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> MaybeAssignedFlag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MaybeAssignedFlag
    }
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> MaybeAssignedFlag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MaybeAssignedFlag
    }
}

impl BitField_MaybeAssignedFlag_55_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> MaybeAssignedFlag {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MaybeAssignedFlag
    }
}

impl BitField_HashFieldType_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Name_HashFieldType { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_ParseRestriction_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ParseRestriction { (value & Self::kMask) != 0 }
}

impl BitField_ExpressionType_4_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PreParserExpression_ExpressionType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl base_BitField_Type_0_3_f1c92 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PreParserExpression_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_Type_4_8 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PreParserIdentifier_Type {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PreParserIdentifier_Type
    }
}

impl BitField_PrivateSymbolKind_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PrivateSymbolKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PrivateSymbolKind
    }
}

impl BitField_PropertyAttributes_2_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyAttributes { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_PropertyAttributes_6_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyAttributes { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_PropertyCellType_5_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyCellType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PropertyCellType
    }
}

impl BitField_PropertyConstness_1_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyConstness {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PropertyConstness
    }
}

impl BitField_PropertyConstness_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> PropertyConstness {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PropertyConstness
    }
}

impl BitField_PropertyKind_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PropertyKind
    }
}

impl BitField_PropertyLocation_5_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyLocation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as PropertyLocation
    }
}

impl BitField_Type_6_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ReturnStatement_Type { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_ScopeType_0_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ScopeType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ScopeType
    }
}

impl BitField_CompilationKind_0_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Script_CompilationKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Script_CompilationKind
    }
}

impl BitField_CompilationState_3_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Script_CompilationState {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Script_CompilationState
    }
}

impl BitField_SpecialValueType_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SerializerReference_SpecialValueType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_SlotType_29_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SlotType { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as SlotType }
}

impl BitField_SpeculationMode_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SpeculationMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as SpeculationMode
    }
}

impl BitField_SpeculationMode_28_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> SpeculationMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as SpeculationMode
    }
}

impl base_BitField_Kind_0_4_09084 {
    #[inline]
    pub unsafe fn decode(value: u32) -> StoreHandler_Kind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as StoreHandler_Kind
    }
}

impl BitField_OnAbruptResume_7_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Suspend_OnAbruptResume {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_Value_6_8 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Token_Value {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Token_Value
    }
}

impl BitField_Value_7_7 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Token_Value {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Token_Value
    }
}

impl BitField_Value_8_7 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Token_Value {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Token_Value
    }
}

impl BitField_TypedArrayAccessMode_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> TypedArrayAccessMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as TypedArrayAccessMode
    }
}

impl BitField_dd00 {
    #[inline]
    pub unsafe fn decode(value: u16) -> Variable_ForceHoleInitializationFlag {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as Variable_ForceHoleInitializationFlag
    }
}

impl BitField_HoleCheckState_10_2_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> Variable_HoleCheckState {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as Variable_HoleCheckState
    }
}

impl BitField_VariableAllocationInfo_12_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> VariableAllocationInfo {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as VariableAllocationInfo
    }
}

impl BitField_VariableAllocationInfo_7_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> VariableAllocationInfo {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as VariableAllocationInfo
    }
}

impl BitField_VariableKind_4_3_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> VariableKind {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as VariableKind
    }
}

impl BitField_VariableLocation_0_4_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> VariableLocation {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as VariableLocation
    }
}

impl BitField_VariableLocation_7_3_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> VariableLocation {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as VariableLocation
    }
}

impl BitField_VariableMode_0_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> VariableMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as VariableMode
    }
}

impl BitField_VariableMode_0_4_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> VariableMode {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as VariableMode
    }
}

impl BitField_VariableMode_4_4_u16 {
    #[inline]
    pub unsafe fn decode(value: u16) -> VariableMode {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as VariableMode
    }
}

impl BitField_WeaknessType_3_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> WeaknessType { ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) }
}

impl AddressingModeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> AddressingMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AddressingMode
    }
}

impl ArchOpcodeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> ArchOpcode { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl AtomicWidthField {
    #[inline]
    pub unsafe fn decode(value: u32) -> AtomicWidth {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AtomicWidth
    }
}

impl BitField_CallFeedbackRelation_26_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> CallFeedbackRelation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CallFeedbackRelation
    }
}

impl FlagsConditionField {
    #[inline]
    pub unsafe fn decode(value: u32) -> FlagsCondition {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as FlagsCondition
    }
}

impl FlagsModeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> FlagsMode { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_ImmediateType_3_2_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> ImmediateOperand_ImmediateType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ImmediateOperand_ImmediateType
    }
}

impl BitField_Kind_0_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> InstructionOperand_Kind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as InstructionOperand_Kind
    }
}

impl LaneSizeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> LaneSize { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as LaneSize }
}

impl BitField_LocationKind_3_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> LocationOperand_LocationKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as LocationOperand_LocationKind
    }
}

impl AccessModeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> MemoryAccessMode { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl RecordWriteModeField {
    #[inline]
    pub unsafe fn decode(value: u32) -> RecordWriteMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as RecordWriteMode
    }
}

impl BitField_StackCheckKind_23_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> StackCheckKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as StackCheckKind
    }
}

impl BitField_SlotUseKind_20_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> TopLevelLiveRange_SlotUseKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32)
    }
}

impl BitField_SpillType_24_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> TopLevelLiveRange_SpillType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as TopLevelLiveRange_SpillType
    }
}

impl BitField_BasicPolicy_35_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> UnallocatedOperand_BasicPolicy {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as UnallocatedOperand_BasicPolicy
    }
}

impl BitField_ExtendedPolicy_36_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> UnallocatedOperand_ExtendedPolicy {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as UnallocatedOperand_ExtendedPolicy
    }
}

impl BitField_Lifetime_39_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> UnallocatedOperand_Lifetime {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as UnallocatedOperand_Lifetime
    }
}

impl BitField_UsePositionHintType_2_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> UsePositionHintType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as UsePositionHintType
    }
}

impl BitField_UsePositionType_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> UsePositionType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as UsePositionType
    }
}

impl VectorLengthField {
    #[inline]
    pub unsafe fn decode(value: u32) -> VectorLength {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as VectorLength
    }
}

impl BitField_AssertCondition_60_4_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> AssertCondition {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as AssertCondition
    }
}

impl BitField_Mode_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> BuiltinStringPrototypeCharCodeOrCodePointAt_Mode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as BuiltinStringPrototypeCharCodeOrCodePointAt_Mode
    }
}

impl BitField_Mode_53_2_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> CallKnownApiFunction_Mode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CallKnownApiFunction_Mode
    }
}

impl BitField_CheckType_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> CheckType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as CheckType
    }
}

impl BitField_LoadType_53_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> LoadType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as LoadType
    }
}

impl BitField_BasicBlockType_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> MergePointInterpreterFrameState_BasicBlockType {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as MergePointInterpreterFrameState_BasicBlockType
    }
}

impl BitField_NumberConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> NumberConversionMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as NumberConversionMode
    }
}

impl BitField_OpProperties_32_16_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> OpProperties {
        OpProperties::new((value & Self::kMask).wrapping_shr(Self::kShift as u32) as u32)
    }
}

impl BitField_AttachedDeoptInfo_1_3 {
    #[inline]
    pub unsafe fn decode(value: u32) -> OpProperties_AttachedDeoptInfo {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as OpProperties_AttachedDeoptInfo
    }
}

impl BitField_Opcode_0_16_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> Opcode { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Opcode }
}

impl BitField_Kind_53_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> StoreMap_Kind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as StoreMap_Kind
    }
}

impl BitField_Function_53_4_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> Throw_Function {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Throw_Function
    }
}

impl BitField_ConversionMode_53_1_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> ToString_ConversionMode {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ToString_ConversionMode
    }
}

impl BitField_ValueRepresentation_9_4 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ValueRepresentation {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ValueRepresentation
    }
}

impl BitField_Type_1_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Lookaround_Type { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_ParkedGrant_3_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> ParkedGrant {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ParkedGrant
    }
}

impl BitField_TriBool_0_2 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Trace_TriBool { (value & Self::kMask).wrapping_shr(Self::kShift as u32) }
}

impl BitField_Kind_60_3_usize {
    #[inline]
    pub unsafe fn decode(value: usize) -> ConstantExpression_Kind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as ConstantExpression_Kind
    }
}

impl IsExactField {
    #[inline]
    pub unsafe fn decode(value: u32) -> Exactness { (value & Self::kMask) != 0 }
}

impl BitField_ExecutionTier_0_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ExecutionTier {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ExecutionTier
    }
}

impl BitField_ExecutionTier_2_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ExecutionTier {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ExecutionTier
    }
}

impl BitField_ExecutionTier_3_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ExecutionTier {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ExecutionTier
    }
}

impl BitField_ExecutionTier_4_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ExecutionTier {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ExecutionTier
    }
}

impl BitField_ForDebugging_5_2_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> ForDebugging {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as ForDebugging
    }
}

impl IsNullableField {
    #[inline]
    pub unsafe fn decode(value: u32) -> Nullability { (value & Self::kMask) != 0 }
}

impl BitField_Promise_1_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Promise { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Promise }
}

impl RefTypeKindField {
    #[inline]
    pub unsafe fn decode(value: u32) -> RefTypeKind {
        (value & Self::kMask).wrapping_shr(Self::kShift as u32) as RefTypeKind
    }
}

impl BitField_Suspend_0_1 {
    #[inline]
    pub unsafe fn decode(value: u32) -> Suspend { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as Suspend }
}

impl TypeKindField {
    #[inline]
    pub unsafe fn decode(value: u32) -> TypeKind { (value & Self::kMask).wrapping_shr(Self::kShift as u32) as TypeKind }
}

impl BitField_Kind_0_3_u8 {
    #[inline]
    pub unsafe fn decode(value: u8) -> WasmCode_Kind {
        ((value & Self::kMask) as i32).wrapping_shr(Self::kShift as u32) as WasmCode_Kind
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldUnion_9d51 {
    pub _empty: u8,
}

impl BitFieldUnion_9d51 {
    pub const kShift: i32 = 0;

    pub const kMask: i32 = BitField_u32_0_3_u8::kMask as i32 | BitField_bool_3_1_u8::kMask as i32;
}

// ----------------------------------------------------------------------------
// BitSetComputer is a help template for encoding and decoding information for
// a variable number of items in an array.
//
// To encode boolean data in a smi array you would use:
//  using BoolComputer = BitSetComputer<bool, 1, kSmiValueSize, uint32_t>;
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer_FeedbackSlotKind_5_32_u32 {
    pub _empty: u8,
}

impl BitSetComputer_FeedbackSlotKind_5_32_u32 {
    #[inline]
    pub unsafe fn to_value(value: FeedbackSlotKind) -> FeedbackSlotKind { to_value_FeedbackSlotKind(value) }

    pub const kItemsPerWord: i32 = 32 / 5;

    pub const kMask: i32 = (1 << 5) - 1;

    // The number of array elements required to embed T information for each item.
    #[inline]
    pub unsafe fn word_count(items: i32) -> i32 {
        if items == 0 {
            return 0;
        }
        (items.wrapping_sub(1) / Self::kItemsPerWord).wrapping_add(1)
    }

    // The array index to look at for item.
    #[inline]
    pub unsafe fn index(base_index: i32, item: i32) -> i32 { base_index.wrapping_add(item / Self::kItemsPerWord) }

    // Extract T data for a given item from data.
    #[inline]
    pub unsafe fn decode(data: u32, item: i32) -> FeedbackSlotKind {
        (data.wrapping_shr(Self::shift(item) as u32) & Self::kMask as u32) as FeedbackSlotKind
    }

    // Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode(previous: u32, item: i32, value: FeedbackSlotKind) -> u32 {
        let shift_value = Self::shift(item);
        let value_val = Self::to_value(value);
        let set_bits: i32 = (value_val as i32).wrapping_shl(shift_value as u32);
        (previous & !Self::kMask.wrapping_shl(shift_value as u32) as u32) | set_bits as u32
    }

    #[inline]
    pub unsafe fn shift(item: i32) -> i32 { (item % Self::kItemsPerWord).wrapping_mul(5) }
}
