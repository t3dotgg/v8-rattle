// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::PromiseState;
use crate::opaque::{ImmutableFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::ast::ast::{
    AstNodeNodeType, DepthKind, HoleCheckMode, LiteralType, OnAbruptResume, ReturnStatementType, SpreadPosition,
};
use crate::src::ast::variables::{ForceHoleInitializationFlag, HoleCheckState};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason};
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::linkage_location::LocationType;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::{
    AllocationType, CachedTieringDecision, CallFeedbackContent, ConvertReceiverMode, ExtendedMapKind,
    ExternalArrayType, InitializationFlag, IsStaticFlag, KeyedAccessStoreMode, LanguageMode, MaybeAssignedFlag,
    ParseRestriction, ScopeType, SpeculationMode, TypedArrayAccessMode, VariableAllocationInfo, VariableKind,
    VariableLocation, VariableMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::{
    BasicPolicy, ExtendedPolicy, ImmediateType, InstructionOperandKind, LocationKind, UnallocatedOperandLifetime,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, FlagsMode, LaneSize, MemoryAccessMode, RecordWriteMode,
    VectorLength,
};
use crate::src::compiler::backend::register_allocator::{SlotUseKind, SpillType, UsePositionHintType, UsePositionType};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::global_handles::{GlobalHandlesNodeState, WeaknessType};
use crate::src::heap::slot_set::SlotType;
use crate::src::ic::handler_configuration::{LoadHandlerKind, StoreHandlerKind};
use crate::src::json::json_parser::{EscapeKind, JsonContinuationType};
use crate::src::logging::code_events::CodeTag;
use crate::src::maglev::maglev_interpreter_frame_state::BasicBlockType;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AttachedDeoptInfo, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallKnownApiFunctionMode,
    CheckType, ConversionMode, LoadType, NumberConversionMode, OpProperties, Opcode, StoreMapKind, ThrowFunction,
    ValueRepresentation,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::descriptor_array::FastIterableState;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::field_index::FieldIndexEncoding;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_date_time_format::{DateTimeStyle, HourCycle};
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesStyle, LanguageDisplay};
use crate::src::objects::js_disposable_stack::{DisposableStackState, DisposeMethodCallType, DisposeMethodHint};
use crate::src::objects::js_duration_format::{
    FieldStyle, JSDurationFormatDisplay, JSDurationFormatSeparator, JSDurationFormatStyle,
};
use crate::src::objects::js_list_format::{JSListFormatStyle, JSListFormatType};
use crate::src::objects::js_plural_rules::JSPluralRulesType;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormatNumeric;
use crate::src::objects::js_segmenter::JSSegmenterGranularity;
use crate::src::objects::literal_objects::ClassBoilerplateValueKind;
use crate::src::objects::name::{HashFieldType, PrivateSymbolKind};
use crate::src::objects::property_details::{
    PropertyAttributes, PropertyCellType, PropertyConstness, PropertyKind, PropertyLocation, RepresentationKind,
};
use crate::src::objects::script::{CompilationKind, ScriptCompilationState};
use crate::src::parsing::preparser::{ExpressionType, PreParserExpressionType, PreParserIdentifierType};
use crate::src::parsing::token::TokenValue;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdgeType;
use crate::src::profiler::profile_generator::CodeEntryCodeType;
use crate::src::regexp::regexp_ast::LookaroundType;
use crate::src::regexp::regexp_compiler::TriBool;
use crate::src::regexp::regexp_nodes::ParkedGrant;
use crate::src::snapshot::references::SpecialValueType;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::constant_expression::ConstantExpressionKind;
use crate::src::wasm::module_instantiate::{Promise, Suspend};
use crate::src::wasm::value_type::{Exactness, Nullability, RefTypeKind, TypeKind};
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::copies::src::base::bit_field::{
    SIZE_BOOL_STATIC, SIZE_INITIALIZATION_FLAG_STATIC, SIZE_IS_STATIC_FLAG_STATIC, SIZE_MAYBE_ASSIGNED_FLAG_STATIC,
    SIZE_U32_STATIC, SIZE_VARIABLE_MODE_STATIC,
};

#[inline]
pub unsafe fn to_value<T: Copy>(value: T) -> T { value }

#[inline]
pub unsafe fn to_value_strong_alias<T: Copy>(mut value: StrongAlias<T, bool>) -> bool {
    *StrongAlias::<T, bool>::value(&raw mut value)
}

// ----------------------------------------------------------------------------
// BitField is a help template for encoding and decode bitfield with
// unsigned content.
// Instantiate them via 'using', which is cheaper than deriving a new class:
// using MyBitField = base::BitField<MyEnum, 4, 2>;
// The BitField class is final to enforce this style over derivation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField<T, const SHIFT: i32, const SIZE: i32, U = u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type BitFieldOperation = BitField<Operation, 53, 5, usize>;

pub type BitFieldBool0U8 = BitField<bool, 0, 1, u8>;

pub type BitFieldBool0U32 = BitField<bool, 0, 1>;

pub type BitFieldBool0Usize = BitField<bool, 0, 1, usize>;

pub type BitFieldBool0U16 = BitField<bool, 0, 1, u16>;

pub type BitFieldBool1U8 = BitField<bool, 1, 1, u8>;

pub type BitFieldBool1U32 = BitField<bool, 1, 1>;

pub type BitFieldBool1Usize = BitField<bool, 1, 1, usize>;

pub type BitFieldBool1U16 = BitField<bool, 1, 1, u16>;

pub type BitFieldBool10U32 = BitField<bool, 10, 1>;

pub type BitFieldBool10U16 = BitField<bool, 10, 1, u16>;

pub type BitFieldBool11U32 = BitField<bool, 11, 1>;

pub type BitFieldBool11U16 = BitField<bool, 11, 1, u16>;

pub type BitFieldBool12 = BitField<bool, 12, 1>;

pub type BitFieldBool13U32 = BitField<bool, 13, 1>;

pub type BitFieldBool13Usize = BitField<bool, 13, 1, usize>;

pub type BitFieldBool14 = BitField<bool, 14, 1>;

pub type BitFieldBool15U32 = BitField<bool, 15, 1>;

pub type BitFieldBool15U16 = BitField<bool, 15, 1, u16>;

pub type BitFieldBool16 = BitField<bool, 16, 1>;

pub type BitFieldBool17 = BitField<bool, 17, 1>;

pub type BitFieldBool18 = BitField<bool, 18, 1>;

pub type BitFieldBool19 = BitField<bool, 19, 1>;

pub type BitFieldBool2U8 = BitField<bool, 2, 1, u8>;

pub type BitFieldBool2U32 = BitField<bool, 2, 1>;

pub type BitFieldBool2U16 = BitField<bool, 2, 1, u16>;

pub type BitFieldBool20 = BitField<bool, 20, 1>;

pub type BitFieldBool21 = BitField<bool, 21, 1>;

pub type BitFieldBool22 = BitField<bool, 22, 1>;

pub type BitFieldBool23 = BitField<bool, 23, 1>;

pub type BitFieldBool24 = BitField<bool, 24, 1>;

pub type BitFieldBool25 = BitField<bool, 25, 1>;

pub type BitFieldBool26 = BitField<bool, 26, 1>;

pub type BitFieldBool27 = BitField<bool, 27, 1>;

pub type BitFieldBool28 = BitField<bool, 28, 1>;

pub type BitFieldBool29 = BitField<bool, 29, 1>;

pub type BitFieldBool3U8 = BitField<bool, 3, 1, u8>;

pub type BitFieldBool3U32 = BitField<bool, 3, 1>;

pub type BitFieldBool30 = BitField<bool, 30, 1>;

pub type BitFieldBool31 = BitField<bool, 31, 1>;

pub type BitFieldBool4U8 = BitField<bool, 4, 1, u8>;

pub type BitFieldBool4U32 = BitField<bool, 4, 1>;

pub type BitFieldBool40 = BitField<bool, 40, 1, usize>;

pub type BitFieldBool5U8 = BitField<bool, 5, 1, u8>;

pub type BitFieldBool5U32 = BitField<bool, 5, 1>;

pub type BitFieldBool51 = BitField<bool, 51, 1, usize>;

pub type BitFieldBool52 = BitField<bool, 52, 1, usize>;

pub type BitFieldBool53 = BitField<bool, 53, 1, usize>;

pub type BitFieldBool54 = BitField<bool, 54, 1, usize>;

pub type BitFieldBool56 = BitField<bool, 56, 1, usize>;

pub type BitFieldBool57 = BitField<bool, 57, 1, usize>;

pub type BitFieldBool6U8 = BitField<bool, 6, 1, u8>;

pub type BitFieldBool6U32 = BitField<bool, 6, 1>;

pub type BitFieldBool7U8 = BitField<bool, 7, 1, u8>;

pub type BitFieldBool7U32 = BitField<bool, 7, 1>;

pub type BitFieldBool8U32 = BitField<bool, 8, 1>;

pub type BitFieldBool8U16 = BitField<bool, 8, 1, u16>;

pub type BitFieldBool9U32 = BitField<bool, 9, 1>;

pub type BitFieldBool9U16 = BitField<bool, 9, 1, u16>;

pub type BitFieldI32_0_10 = BitField<i32, 0, 10>;

pub type BitFieldI32_0_11 = BitField<i32, 0, 11>;

pub type BitFieldI32_0_13 = BitField<i32, 0, 13, usize>;

pub type BitFieldI32_0_2 = BitField<i32, 0, 2>;

pub type BitFieldI32_0_29 = BitField<i32, 0, 29>;

pub type BitFieldI32_0_5 = BitField<i32, 0, 5, u8>;

pub type BitFieldI32_0_5_2 = BitField<i32, 0, 5>;

pub type BitFieldI32_1_20 = BitField<i32, 1, 20, usize>;

pub type BitFieldI32_1_3 = BitField<i32, 1, 3>;

pub type BitFieldI32_1_30 = BitField<i32, 1, 30, usize>;

pub type BitFieldI32_1_31 = BitField<i32, 1, 31>;

pub type BitFieldI32_10_10 = BitField<i32, 10, 10>;

pub type BitFieldI32_10_11 = BitField<i32, 10, 11>;

pub type BitFieldI32_10_20 = BitField<i32, 10, 20>;

pub type BitFieldI32_10_4 = BitField<i32, 10, 4>;

pub type BitFieldI32_11 = BitField<i32, 11, 19>;

pub type BitFieldI32_16 = BitField<i32, 16, 10, usize>;

pub type BitFieldI32_2 = BitField<i32, 2, 28>;

pub type BitFieldI32_21 = BitField<i32, 21, 10, usize>;

pub type BitFieldI32_23_2 = BitField<i32, 23, 2>;

pub type BitFieldI32_23_9 = BitField<i32, 23, 9>;

pub type BitFieldI32_25 = BitField<i32, 25, 7>;

pub type BitFieldI32_26 = BitField<i32, 26, 8, usize>;

pub type BitFieldI32_29 = BitField<i32, 29, 3>;

pub type BitFieldI32_3_23 = BitField<i32, 3, 23>;

pub type BitFieldI32_3_29 = BitField<i32, 3, 29>;

pub type BitFieldI32_31_16 = BitField<i32, 31, 16, usize>;

pub type BitFieldI32_31_2 = BitField<i32, 31, 2, usize>;

pub type BitFieldI32_32 = BitField<i32, 32, 32, usize>;

pub type BitFieldI32_36 = BitField<i32, 36, 28, usize>;

pub type BitFieldI32_4_20 = BitField<i32, 4, 20>;

pub type BitFieldI32_4_27 = BitField<i32, 4, 27>;

pub type BitFieldI32_4_28 = BitField<i32, 4, 28>;

pub type BitFieldI32_4_3 = BitField<i32, 4, 3>;

pub type BitFieldI32_41 = BitField<i32, 41, 6, usize>;

pub type BitFieldI32_47 = BitField<i32, 47, 3, usize>;

pub type BitFieldI32_5_4 = BitField<i32, 5, 4>;

pub type BitFieldI32_5_5 = BitField<i32, 5, 5>;

pub type BitFieldI32_50 = BitField<i32, 50, 3, usize>;

pub type BitFieldI32_6 = BitField<i32, 6, 6>;

pub type BitFieldI32_61 = BitField<i32, 61, 3, usize>;

pub type BitFieldI32_7 = BitField<i32, 7, 3>;

pub type BitFieldI32_8 = BitField<i32, 8, 6>;

pub type BitFieldUtf8Variant = BitField<Utf8Variant, 0, 3>;

pub type BitFieldU8_0_1 = BitField<u8, 0, 1, usize>;

pub type BitFieldU8_0_8 = BitField<u8, 0, 8, u16>;

pub type BitFieldU8_14 = BitField<u8, 14, 6>;

pub type BitFieldU8_26 = BitField<u8, 26, 6>;

pub type BitFieldU8_3 = BitField<u8, 3, 5, u8>;

pub type BitFieldU8_48_2 = BitField<u8, 48, 2, usize>;

pub type BitFieldU8_48_8 = BitField<u8, 48, 8, usize>;

pub type BitFieldU8_50 = BitField<u8, 50, 1, usize>;

pub type BitFieldU32_0_1 = BitField<u32, 0, 1, u32>;

pub type BitFieldU32_0_12 = BitField<u32, 0, 12, u32>;

pub type BitFieldU32_0_24 = BitField<u32, 0, 24, u32>;

pub type BitFieldU32_0_29 = BitField<u32, 0, 29, u32>;

pub type BitFieldU32_0_3 = BitField<u32, 0, 3, u8>;

pub type BitFieldU32_0_3_2 = BitField<u32, 0, 3, usize>;

pub type BitFieldU32_0_30 = BitField<u32, 0, 30, u32>;

pub type BitFieldU32_0_30_2 = BitField<u32, 0, 30, usize>;

pub type BitFieldU32_0_31 = BitField<u32, 0, 31, u32>;

pub type BitFieldU32_0_32 = BitField<u32, 0, 32, usize>;

pub type BitFieldU32_0_4 = BitField<u32, 0, 4, u32>;

pub type BitFieldU32_0_7 = BitField<u32, 0, 7, u8>;

pub type BitFieldU32_0_8 = BitField<u32, 0, 8, u32>;

pub type BitFieldU32_1_30 = BitField<u32, 1, 30, u32>;

pub type BitFieldU32_1_31 = BitField<u32, 1, 31, u32>;

pub type BitFieldU32_11 = BitField<u32, 11, 20, u32>;

pub type BitFieldU32_12 = BitField<u32, 12, 18, u32>;

pub type BitFieldU32_13_5 = BitField<u32, 13, 5, u32>;

pub type BitFieldU32_13_8 = BitField<u32, 13, 8, u32>;

pub type BitFieldU32_15 = BitField<u32, 15, 15, u32>;

pub type BitFieldU32_16 = BitField<u32, 16, 16, u32>;

pub type BitFieldU32_17 = BitField<u32, 17, 10, usize>;

pub type BitFieldU32_19 = BitField<u32, 19, 11, u32>;

pub type BitFieldU32_2_24 = BitField<u32, 2, 24, u32>;

pub type BitFieldU32_2_29 = BitField<u32, 2, 29, u32>;

pub type BitFieldU32_2_30 = BitField<u32, 2, 30, u32>;

pub type BitFieldU32_20 = BitField<u32, 20, 11, u32>;

pub type BitFieldU32_24 = BitField<u32, 24, 4, u32>;

pub type BitFieldU32_26 = BitField<u32, 26, 6, u32>;

pub type BitFieldU32_28 = BitField<u32, 28, 4, u32>;

pub type BitFieldU32_3_29 = BitField<u32, 3, 29, u32>;

pub type BitFieldU32_3_3 = BitField<u32, 3, 3, u32>;

pub type BitFieldU32_3_3_2 = BitField<u32, 3, 3, usize>;

pub type BitFieldU32_3_32 = BitField<u32, 3, 32, usize>;

pub type BitFieldU32_30_2 = BitField<u32, 30, 2, u32>;

pub type BitFieldU32_30_30 = BitField<u32, 30, 30, usize>;

pub type BitFieldU32_32 = BitField<u32, 32, 20, usize>;

pub type BitFieldU32_4 = BitField<u32, 4, 28, u32>;

pub type BitFieldU32_5 = BitField<u32, 5, 26, u32>;

pub type BitFieldU32_52 = BitField<u32, 52, 11, usize>;

pub type BitFieldU32_53 = BitField<u32, 53, 8, usize>;

pub type BitFieldU32_6_10 = BitField<u32, 6, 10, u32>;

pub type BitFieldU32_6_11 = BitField<u32, 6, 11, u32>;

pub type BitFieldU32_6_11_2 = BitField<u32, 6, 11, usize>;

pub type BitFieldU32_6_25 = BitField<u32, 6, 25, u32>;

pub type BitFieldU32_6_3 = BitField<u32, 6, 3, u32>;

pub type BitFieldU32_7_1 = BitField<u32, 7, 1, u32>;

pub type BitFieldU32_7_16 = BitField<u32, 7, 16, u32>;

pub type BitFieldU32_7_23 = BitField<u32, 7, 23, u32>;

pub type BitFieldU32_8_23 = BitField<u32, 8, 23, u32>;

pub type BitFieldU32_8_24 = BitField<u32, 8, 24, u32>;

pub type BitFieldU32_9_10 = BitField<u32, 9, 10, u32>;

pub type BitFieldU32_9_21 = BitField<u32, 9, 21, u32>;

pub type BitFieldUsize15_0 = BitField<usize, 0, 15>;

pub type BitFieldUsize16_0 = BitField<usize, 0, 16>;

pub type BitFieldUsize26 = BitField<usize, 0, 26>;

pub type BitFieldUsize48 = BitField<usize, 0, 48, usize>;

pub type BitFieldUsize8 = BitField<usize, 0, 8>;

pub type BitFieldUsize15_1 = BitField<usize, 1, 15, u16>;

pub type BitFieldUsize16_16 = BitField<usize, 16, 16, usize>;

pub type BitFieldUsize30 = BitField<usize, 2, 30>;

pub type BitFieldUsize62 = BitField<usize, 2, 62, usize>;

pub type BitFieldUsize6 = BitField<usize, 24, 6>;

pub type BitFieldUsize61 = BitField<usize, 3, 61, usize>;

pub type BitFieldUsize16_8 = BitField<usize, 8, 16>;

pub type BitFieldUsize24 = BitField<usize, 8, 24>;

pub type BitFieldU16_0 = BitField<u16, 0, 14, u16>;

pub type BitFieldU16_19 = BitField<u16, 19, 11>;

pub type BitFieldU16_2 = BitField<u16, 2, 16>;

pub type BitFieldModuleImportPhase = BitField<ModuleImportPhase, 0, 2>;

pub type BitFieldPromiseState = BitField<PromiseState, 0, 2>;

pub type BitFieldSideEffectType2 = BitField<SideEffectType, 2, 2>;

pub type BitFieldSideEffectType4 = BitField<SideEffectType, 4, 2>;

pub type BitFieldImmutableFlag = BitField<StrongAlias<ImmutableFlagTag, bool>, 5, 1>;

pub type BitFieldResizableFlag = BitField<StrongAlias<ResizableFlagTag, bool>, 4, 1>;

pub type BitFieldSharedFlag29 = BitField<StrongAlias<SharedFlagTag, bool>, 29, 1>;

pub type BitFieldSharedFlag3 = BitField<StrongAlias<SharedFlagTag, bool>, 3, 1>;

pub type BitFieldSharedFlag5 = BitField<StrongAlias<SharedFlagTag, bool>, 5, 1>;

pub type BitFieldEscapeKind = BitField<EscapeKind, 0, 3, u8>;

pub type BitFieldAbortReason = BitField<AbortReason, 53, 7, usize>;

pub type BitFieldAllocationType = BitField<AllocationType, 53, 4, usize>;

pub type BitFieldNodeType = BitField<AstNodeNodeType, 0, 6>;

pub type BitFieldAtomicMemoryOrder = BitField<AtomicMemoryOrder, 27, 1>;

pub type BitFieldBailoutReason = BitField<BailoutReason, 18, 4>;

pub type BitFieldBuiltin = BitField<Builtin, 8, 20>;

pub type BitFieldCachedTieringDecision = BitField<CachedTieringDecision, 4, 3, u8>;

pub type BitFieldSpreadPosition = BitField<SpreadPosition, 7, 2>;

pub type BitFieldCallFeedbackContent = BitField<CallFeedbackContent, 2, 1>;

pub type BitFieldValueKind = BitField<ClassBoilerplateValueKind, 0, 2>;

pub type BitFieldCodeType = BitField<CodeEntryCodeType, 29, 2>;

pub type BitFieldCodeKind = BitField<CodeKind, 0, 4>;

pub type BitFieldConvertReceiverMode = BitField<ConvertReceiverMode, 30, 2>;

pub type BitFieldDeoptimizeReason = BitField<DeoptimizeReason, 53, 7, usize>;

pub type BitFieldFastIterableState = BitField<FastIterableState, 0, 2>;

pub type BitFieldDisposableStackState = BitField<DisposableStackState, 0, 1>;

pub type BitFieldDisposeMethodCallType = BitField<DisposeMethodCallType, 0, 1>;

pub type BitFieldDisposeMethodHint = BitField<DisposeMethodHint, 1, 1>;

pub type BitFieldElementsKind0 = BitField<ElementsKind, 0, 6>;

pub type BitFieldElementsKind2 = BitField<ElementsKind, 2, 6, u8>;

pub type BitFieldElementsKind4 = BitField<ElementsKind, 4, 3>;

pub type BitFieldElementsKind9 = BitField<ElementsKind, 9, 8>;

pub type BitFieldExtendedMapKind = BitField<ExtendedMapKind, 0, 3, u8>;

pub type BitFieldExternalArrayType = BitField<ExternalArrayType, 53, 4, usize>;

pub type BitFieldFieldIndexEncoding = BitField<FieldIndexEncoding, 14, 2, usize>;

pub type BitFieldFunctionKind0 = BitField<FunctionKind, 0, 5>;

pub type BitFieldFunctionKind16 = BitField<FunctionKind, 16, 5>;

pub type BitFieldFunctionSyntaxKind = BitField<FunctionSyntaxKind, 7, 3>;

pub type BitFieldNodeState = BitField<GlobalHandlesNodeState, 0, 2, u8>;

pub type BitFieldCatchPrediction = BitField<CatchPrediction, 0, 3>;

pub type BitFieldHeapGraphEdgeType = BitField<HeapGraphEdgeType, 0, 3>;

pub type BitFieldHoleCheckMode = BitField<HoleCheckMode, 12, 1>;

pub type BitFieldInitializationFlag12 = BitField<InitializationFlag, 12, 1, u16>;

pub type BitFieldInitializationFlag4 = BitField<InitializationFlag, 4, 1>;

pub type BitFieldInstanceType20 = BitField<InstanceType, 20, 12>;

pub type BitFieldInstanceType8 = BitField<InstanceType, 8, 12>;

pub type BitFieldIsStaticFlag14 = BitField<IsStaticFlag, 14, 1, u16>;

pub type BitFieldIsStaticFlag23 = BitField<IsStaticFlag, 23, 1>;

pub type BitFieldDateTimeStyle3 = BitField<DateTimeStyle, 3, 3>;

pub type BitFieldDateTimeStyle6 = BitField<DateTimeStyle, 6, 3>;

pub type BitFieldHourCycle = BitField<HourCycle, 0, 3>;

pub type BitFieldJSDisplayNamesFallback = BitField<JSDisplayNamesFallback, 2, 1>;

pub type BitFieldLanguageDisplay = BitField<LanguageDisplay, 3, 1>;

pub type BitFieldJSDisplayNamesStyle = BitField<JSDisplayNamesStyle, 0, 2>;

pub type BitFieldJSDurationFormatDisplay0 = BitField<JSDurationFormatDisplay, 0, 1>;

pub type BitFieldJSDurationFormatDisplay1 = BitField<JSDurationFormatDisplay, 1, 1>;

pub type BitFieldJSDurationFormatDisplay2 = BitField<JSDurationFormatDisplay, 2, 1>;

pub type BitFieldJSDurationFormatDisplay3 = BitField<JSDurationFormatDisplay, 3, 1>;

pub type BitFieldJSDurationFormatDisplay4 = BitField<JSDurationFormatDisplay, 4, 1>;

pub type BitFieldJSDurationFormatDisplay5 = BitField<JSDurationFormatDisplay, 5, 1>;

pub type BitFieldJSDurationFormatDisplay6 = BitField<JSDurationFormatDisplay, 6, 1>;

pub type BitFieldJSDurationFormatDisplay7 = BitField<JSDurationFormatDisplay, 7, 1>;

pub type BitFieldJSDurationFormatDisplay8 = BitField<JSDurationFormatDisplay, 8, 1>;

pub type BitFieldJSDurationFormatDisplay9 = BitField<JSDurationFormatDisplay, 9, 1>;

pub type BitFieldFieldStyle10 = BitField<FieldStyle, 10, 3>;

pub type BitFieldFieldStyle13 = BitField<FieldStyle, 13, 3>;

pub type BitFieldFieldStyle16 = BitField<FieldStyle, 16, 3>;

pub type BitFieldFieldStyle19 = BitField<FieldStyle, 19, 3>;

pub type BitFieldFieldStyle2 = BitField<FieldStyle, 2, 2>;

pub type BitFieldFieldStyle22 = BitField<FieldStyle, 22, 3>;

pub type BitFieldFieldStyle25 = BitField<FieldStyle, 25, 3>;

pub type BitFieldFieldStyle4 = BitField<FieldStyle, 4, 2>;

pub type BitFieldFieldStyle6 = BitField<FieldStyle, 6, 2>;

pub type BitFieldFieldStyle8 = BitField<FieldStyle, 8, 2>;

pub type BitFieldJSDurationFormatSeparator = BitField<JSDurationFormatSeparator, 28, 2>;

pub type BitFieldJSDurationFormatStyle = BitField<JSDurationFormatStyle, 0, 2>;

pub type BitFieldJSListFormatStyle = BitField<JSListFormatStyle, 0, 2>;

pub type BitFieldJSListFormatType = BitField<JSListFormatType, 2, 2>;

pub type BitFieldJSPluralRulesType = BitField<JSPluralRulesType, 0, 1>;

pub type BitFieldJSRelativeTimeFormatNumeric = BitField<JSRelativeTimeFormatNumeric, 0, 1>;

pub type BitFieldJSSegmenterGranularity = BitField<JSSegmenterGranularity, 0, 2>;

pub type BitFieldJsonContinuationType = BitField<JsonContinuationType, 0, 2>;

pub type BitFieldKeyedAccessStoreMode = BitField<KeyedAccessStoreMode, 6, 2>;

pub type BitFieldLanguageMode0U8 = BitField<LanguageMode, 0, 1, u8>;

pub type BitFieldLanguageMode0U32 = BitField<LanguageMode, 0, 1>;

pub type BitFieldLanguageMode12 = BitField<LanguageMode, 12, 1>;

pub type BitFieldLanguageMode4 = BitField<LanguageMode, 4, 1>;

pub type BitFieldLanguageMode5 = BitField<LanguageMode, 5, 1>;

pub type BitFieldLanguageMode7 = BitField<LanguageMode, 7, 1>;

pub type BitFieldLocationType = BitField<LocationType, 0, 1>;

pub type BitFieldLiteralType = BitField<LiteralType, 7, 4>;

pub type BitFieldDepthKind = BitField<DepthKind, 0, 2>;

pub type BitFieldLoadHandlerKind = BitField<LoadHandlerKind, 0, 4>;

pub type BitFieldCodeTag = BitField<CodeTag, 0, 4>;

pub type BitFieldMachineRepresentation0 = BitField<MachineRepresentation, 0, 5>;

pub type BitFieldMachineRepresentation4 = BitField<MachineRepresentation, 4, 8, usize>;

pub type BitFieldMaybeAssignedFlag13 = BitField<MaybeAssignedFlag, 13, 1, u16>;

pub type BitFieldMaybeAssignedFlag5 = BitField<MaybeAssignedFlag, 5, 1>;

pub type BitFieldMaybeAssignedFlag53 = BitField<MaybeAssignedFlag, 53, 1, usize>;

pub type BitFieldMaybeAssignedFlag55 = BitField<MaybeAssignedFlag, 55, 1, usize>;

pub type BitFieldHashFieldType = BitField<HashFieldType, 0, 2>;

pub type BitFieldParseRestriction = BitField<ParseRestriction, 5, 1>;

pub type BitFieldExpressionType = BitField<ExpressionType, 4, 4>;

pub type BitFieldPreParserExpressionType = BitField<PreParserExpressionType, 0, 3>;

pub type BitFieldPreParserIdentifierType = BitField<PreParserIdentifierType, 4, 8>;

pub type BitFieldPrivateSymbolKind = BitField<PrivateSymbolKind, 0, 2>;

pub type BitFieldPropertyAttributes = BitField<PropertyAttributes, 2, 3, u32>;

pub type BitFieldPropertyCellType = BitField<PropertyCellType, 5, 3>;

pub type BitFieldPropertyConstness1 = BitField<PropertyConstness, 1, 1>;

pub type BitFieldPropertyConstness53 = BitField<PropertyConstness, 53, 1, usize>;

pub type BitFieldPropertyKind = BitField<PropertyKind, 0, 1>;

pub type BitFieldPropertyLocation = BitField<PropertyLocation, 5, 1>;

pub type BitFieldRepresentationKind = BitField<RepresentationKind, 17, 3>;

pub type BitFieldReturnStatementType = BitField<ReturnStatementType, 6, 2>;

pub type BitFieldScopeType = BitField<ScopeType, 0, 4>;

pub type BitFieldCompilationKind = BitField<CompilationKind, 0, 3>;

pub type BitFieldCompilationState = BitField<ScriptCompilationState, 3, 1>;

pub type BitFieldSpecialValueType = BitField<SpecialValueType, 0, 2>;

pub type BitFieldSlotType = BitField<SlotType, 29, 3>;

pub type BitFieldSpeculationMode0 = BitField<SpeculationMode, 0, 2>;

pub type BitFieldSpeculationMode28 = BitField<SpeculationMode, 28, 2>;

pub type BitFieldStoreHandlerKind = BitField<StoreHandlerKind, 0, 4>;

pub type BitFieldOnAbruptResume = BitField<OnAbruptResume, 7, 1>;

pub type BitFieldTokenValue6 = BitField<TokenValue, 6, 8>;

pub type BitFieldTokenValue7 = BitField<TokenValue, 7, 7>;

pub type BitFieldTokenValue8 = BitField<TokenValue, 8, 7>;

pub type BitFieldTypedArrayAccessMode = BitField<TypedArrayAccessMode, 53, 1, usize>;

pub type BitFieldForceHoleInitializationFlag = BitField<ForceHoleInitializationFlag, 8, 2, u16>;

pub type BitFieldHoleCheckState = BitField<HoleCheckState, 10, 2, u16>;

pub type BitFieldVariableAllocationInfo12 = BitField<VariableAllocationInfo, 12, 2>;

pub type BitFieldVariableAllocationInfo7 = BitField<VariableAllocationInfo, 7, 2>;

pub type BitFieldVariableKind = BitField<VariableKind, 4, 3, u16>;

pub type BitFieldVariableLocation0 = BitField<VariableLocation, 0, 4, u16>;

pub type BitFieldVariableLocation7 = BitField<VariableLocation, 7, 3, u16>;

pub type BitFieldVariableMode0U32 = BitField<VariableMode, 0, 4>;

pub type BitFieldVariableMode0U16 = BitField<VariableMode, 0, 4, u16>;

pub type BitFieldVariableMode4 = BitField<VariableMode, 4, 4, u16>;

pub type BitFieldWeaknessType = BitField<WeaknessType, 3, 2, u8>;

pub type BitFieldAddressingMode = BitField<AddressingMode, 10, 5>;

pub type BitFieldArchOpcode = BitField<ArchOpcode, 0, 10>;

pub type BitFieldAtomicWidth = BitField<AtomicWidth, 26, 1>;

pub type BitFieldCallFeedbackRelation = BitField<CallFeedbackRelation, 26, 2>;

pub type BitFieldFlagsCondition = BitField<FlagsCondition, 18, 5>;

pub type BitFieldFlagsMode = BitField<FlagsMode, 15, 3>;

pub type BitFieldImmediateType = BitField<ImmediateType, 3, 2, usize>;

pub type BitFieldInstructionOperandKind = BitField<InstructionOperandKind, 0, 3, usize>;

pub type BitFieldLaneSize = BitField<LaneSize, 23, 2>;

pub type BitFieldLocationKind = BitField<LocationKind, 3, 1, usize>;

pub type BitFieldMemoryAccessMode = BitField<MemoryAccessMode, 28, 1>;

pub type BitFieldRecordWriteMode = BitField<RecordWriteMode, 23, 3>;

pub type BitFieldStackCheckKind = BitField<StackCheckKind, 23, 2>;

pub type BitFieldSlotUseKind = BitField<SlotUseKind, 20, 2>;

pub type BitFieldSpillType = BitField<SpillType, 24, 2>;

pub type BitFieldBasicPolicy = BitField<BasicPolicy, 35, 1, usize>;

pub type BitFieldExtendedPolicy = BitField<ExtendedPolicy, 36, 3, usize>;

pub type BitFieldUnallocatedOperandLifetime = BitField<UnallocatedOperandLifetime, 39, 1, usize>;

pub type BitFieldUsePositionHintType = BitField<UsePositionHintType, 2, 3>;

pub type BitFieldUsePositionType = BitField<UsePositionType, 0, 2>;

pub type BitFieldVectorLength = BitField<VectorLength, 25, 2>;

pub type BitFieldAssertCondition = BitField<AssertCondition, 60, 4, usize>;

pub type BitFieldBuiltinStringPrototypeCharCodeOrCodePointAtMode =
    BitField<BuiltinStringPrototypeCharCodeOrCodePointAtMode, 53, 1, usize>;

pub type BitFieldCallKnownApiFunctionMode = BitField<CallKnownApiFunctionMode, 53, 2, usize>;

pub type BitFieldCheckType = BitField<CheckType, 53, 1, usize>;

pub type BitFieldLoadType = BitField<LoadType, 53, 3, usize>;

pub type BitFieldBasicBlockType = BitField<BasicBlockType, 0, 2>;

pub type BitFieldNumberConversionMode = BitField<NumberConversionMode, 53, 1, usize>;

pub type BitFieldOpProperties = BitField<OpProperties, 32, 16, usize>;

pub type BitFieldAttachedDeoptInfo = BitField<AttachedDeoptInfo, 1, 3>;

pub type BitFieldOpcode = BitField<Opcode, 0, 16, usize>;

pub type BitFieldStoreMapKind = BitField<StoreMapKind, 53, 3, usize>;

pub type BitFieldThrowFunction = BitField<ThrowFunction, 53, 4, usize>;

pub type BitFieldConversionMode = BitField<ConversionMode, 53, 1, usize>;

pub type BitFieldValueRepresentation = BitField<ValueRepresentation, 9, 4>;

pub type BitFieldLookaroundType = BitField<LookaroundType, 1, 1>;

pub type BitFieldParkedGrant = BitField<ParkedGrant, 3, 2>;

pub type BitFieldTriBool = BitField<TriBool, 0, 2>;

pub type BitFieldConstantExpressionKind = BitField<ConstantExpressionKind, 60, 3, usize>;

pub type BitFieldExactness = BitField<Exactness, 3, 1>;

pub type BitFieldExecutionTier0 = BitField<ExecutionTier, 0, 2, u8>;

pub type BitFieldExecutionTier2 = BitField<ExecutionTier, 2, 2, u8>;

pub type BitFieldExecutionTier3 = BitField<ExecutionTier, 3, 2, u8>;

pub type BitFieldExecutionTier4 = BitField<ExecutionTier, 4, 2, u8>;

pub type BitFieldForDebugging = BitField<ForDebugging, 5, 2, u8>;

pub type BitFieldNullability = BitField<Nullability, 2, 1>;

pub type BitFieldPromise = BitField<Promise, 1, 1>;

pub type BitFieldRefTypeKind = BitField<RefTypeKind, 6, 3>;

pub type BitFieldSuspend = BitField<Suspend, 0, 1>;

pub type BitFieldTypeKind = BitField<TypeKind, 0, 2>;

pub type BitFieldWasmCodeKind = BitField<WasmCodeKind, 0, 3, u8>;

impl<T: Copy, const SHIFT: i32, const SIZE: i32, U: Copy> BitField<T, SHIFT, SIZE, U> {
    #[inline]
    pub unsafe fn to_value(value: T) -> T { to_value::<T>(value) }
}

impl<T: Copy, const SHIFT: i32> BitField<StrongAlias<T, bool>, SHIFT, 1> {
    #[inline]
    pub unsafe fn to_value_2(value: StrongAlias<T, bool>) -> bool { to_value_strong_alias::<T>(value) }

    /// Returns a type U with the bit field value encoded.
    #[inline]
    pub unsafe fn encode_4<const N: i32>(value: StrongAlias<T, bool>) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value_2(value) as u32) << N
    }

    /// Extracts the bit field from the value.
    #[inline]
    pub unsafe fn decode_u32_7<const N: u32>(value: u32) -> StrongAlias<T, bool> {
        StrongAlias::<T, bool>::from_move((value & N) != 0)
    }
}

/// A type U mask of bit field.  To use all bits of a type U of x bits
/// in a bitfield without compiler warnings we have to compute 2^x
/// without using a shift count of x in the computation.
pub const BIT_FIELD_SHIFT_53: i32 = 53;

pub const BIT_FIELD_SHIFT_0: i32 = 0;

pub const BIT_FIELD_SHIFT_1: i32 = 1;

pub const BIT_FIELD_SHIFT_10: i32 = 10;

pub const BIT_FIELD_SHIFT_11: i32 = 11;

pub const BIT_FIELD_SHIFT_12: i32 = 12;

pub const BIT_FIELD_SHIFT_13: i32 = 13;

pub const BIT_FIELD_SHIFT_14: i32 = 14;

pub const BIT_FIELD_SHIFT_15: i32 = 15;

pub const BIT_FIELD_SHIFT_16: i32 = 16;

pub const BIT_FIELD_SHIFT_17: i32 = 17;

pub const BIT_FIELD_SHIFT_18: i32 = 18;

pub const BIT_FIELD_SHIFT_19: i32 = 19;

pub const BIT_FIELD_SHIFT_2: i32 = 2;

pub const BIT_FIELD_SHIFT_20: i32 = 20;

pub const BIT_FIELD_SHIFT_21: i32 = 21;

pub const BIT_FIELD_SHIFT_22: i32 = 22;

pub const BIT_FIELD_SHIFT_23: i32 = 23;

pub const BIT_FIELD_SHIFT_24: i32 = 24;

pub const BIT_FIELD_SHIFT_25: i32 = 25;

pub const BIT_FIELD_SHIFT_26: i32 = 26;

pub const BIT_FIELD_SHIFT_27: i32 = 27;

pub const BIT_FIELD_SHIFT_28: i32 = 28;

pub const BIT_FIELD_SHIFT_29: i32 = 29;

pub const BIT_FIELD_SHIFT_3: i32 = 3;

pub const BIT_FIELD_SHIFT_30: i32 = 30;

pub const BIT_FIELD_SHIFT_31: i32 = 31;

pub const BIT_FIELD_SHIFT_4: i32 = 4;

impl BitFieldBool40 {
    pub const SHIFT: i32 = 40;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_5: i32 = 5;

impl BitFieldBool51 {
    pub const SHIFT: i32 = 51;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_52: i32 = 52;

impl BitFieldBool54 {
    pub const SHIFT: i32 = 54;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitFieldBool56 {
    pub const SHIFT: i32 = 56;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitFieldBool57 {
    pub const SHIFT: i32 = 57;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_6: i32 = 6;

pub const BIT_FIELD_SHIFT_7: i32 = 7;

pub const BIT_FIELD_SHIFT_8: i32 = 8;

pub const BIT_FIELD_SHIFT_9: i32 = 9;

pub const BIT_FIELD_SHIFT_32: i32 = 32;

pub const BIT_FIELD_SHIFT_36: i32 = 36;

impl BitFieldI32_41 {
    pub const SHIFT: i32 = 41;

    pub const MASK_I32: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_6) - (1 << Self::SHIFT);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_47 {
    pub const SHIFT: i32 = 47;

    pub const MASK_I32: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_3) - (1 << Self::SHIFT);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SHIFT_50: i32 = 50;

pub const BIT_FIELD_SHIFT_48: i32 = 48;

impl BitFieldMaybeAssignedFlag55 {
    pub const SHIFT: i32 = 55;

    pub const MASK_MAYBE_ASSIGNED_FLAG: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitFieldBasicPolicy {
    pub const SHIFT: i32 = 35;

    pub const MASK_BASIC_POLICY: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);

    #[inline]
    pub unsafe fn encode_basic_policy(value: BasicPolicy) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << Self::SHIFT
    }

    #[inline]
    pub unsafe fn decode_basic_policy(value: usize) -> BasicPolicy {
        BasicPolicy::basic_policy(((value & Self::MASK_BASIC_POLICY) >> Self::SHIFT) as u32)
    }
}

impl BitFieldUnallocatedOperandLifetime {
    pub const SHIFT: i32 = 39;

    pub const MASK_UNALLOCATED_OPERAND_LIFETIME: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);

    #[inline]
    pub unsafe fn encode_unallocated_operand_lifetime(value: UnallocatedOperandLifetime) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << Self::SHIFT
    }

    #[inline]
    pub unsafe fn decode_unallocated_operand_lifetime(value: usize) -> UnallocatedOperandLifetime {
        UnallocatedOperandLifetime::lifetime(((value & Self::MASK_UNALLOCATED_OPERAND_LIFETIME) >> Self::SHIFT) as u32)
    }
}

pub const BIT_FIELD_SHIFT_60: i32 = 60;

pub const BIT_FIELD_SIZE_5: i32 = 5;

pub const BIT_FIELD_SIZE_1: i32 = 1;

pub const BIT_FIELD_SIZE_10: i32 = 10;

pub const BIT_FIELD_SIZE_11: i32 = 11;

impl BitFieldI32_0_13 {
    pub const SIZE: i32 = 13;

    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_0 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << Self::SIZE;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_2: i32 = 2;

pub const BIT_FIELD_SIZE_29: i32 = 29;

pub const BIT_FIELD_SIZE_20: i32 = 20;

pub const BIT_FIELD_SIZE_3: i32 = 3;

pub const BIT_FIELD_SIZE_30: i32 = 30;

pub const BIT_FIELD_SIZE_4: i32 = 4;

impl BitFieldI32_11 {
    pub const SIZE: i32 = 19;

    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_11 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_11);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_28: i32 = 28;

impl BitFieldI32_23_9 {
    pub const SIZE: i32 = 9;

    pub const MASK_I32: u32 = 0xff800000;

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_7: i32 = 7;

pub const BIT_FIELD_SIZE_8: i32 = 8;

pub const BIT_FIELD_SIZE_23: i32 = 23;

pub const BIT_FIELD_SIZE_16: i32 = 16;

impl BitFieldI32_4_27 {
    pub const SIZE: i32 = 27;

    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_4 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_4);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_6: i32 = 6;

pub const BIT_FIELD_SIZE_12: i32 = 12;

pub const BIT_FIELD_SIZE_24: i32 = 24;

pub const BIT_FIELD_SIZE_31: i32 = 31;

pub const BIT_FIELD_SIZE_32: i32 = 32;

impl BitFieldU32_12 {
    pub const SIZE: i32 = 18;

    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_12 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_12);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_15: i32 = 15;

pub const BIT_FIELD_SIZE_26: i32 = 26;

impl BitFieldU32_6_25 {
    pub const SIZE: i32 = 25;

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_9_21 {
    pub const SIZE: i32 = 21;

    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_9 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_9);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize48 {
    pub const SIZE: i32 = 48;

    pub const MASK_USIZE: usize = (1 << BIT_FIELD_SHIFT_0 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << Self::SIZE;

    pub const MAX: usize = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn encode_usize_0(value: usize) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_usize_2::<{ Self::MAX }>(value), c"is_valid(value)");
        Self::to_value(value) << BIT_FIELD_SHIFT_0
    }
}

impl BitFieldUsize62 {
    pub const SIZE: i32 = 62;

    pub const MASK_USIZE: usize = 0xfffffffffffffffc;

    pub const NUM_VALUES: usize = 1 << Self::SIZE;

    pub const MAX: usize = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn encode_usize_2(value: usize) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_usize_2::<{ Self::MAX }>(value), c"is_valid(value)");
        Self::to_value(value) << BIT_FIELD_SHIFT_2
    }
}

impl BitFieldU16_0 {
    pub const SIZE: i32 = 14;

    pub const MASK_U16: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_0)) as u16;

    pub const NUM_VALUES: u16 = (1i32 << Self::SIZE) as u16;

    pub const MAX: u16 = Self::NUM_VALUES.wrapping_sub(1);

    /// Tells whether the provided value fits into the bit field.
    #[inline]
    pub unsafe fn is_valid_u16(value: u16) -> bool { (Self::to_value(value) as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode_u16(value: u16) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u16(value), c"is_valid(value)");
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_0) as u16
    }

    #[inline]
    pub unsafe fn decode_u16_0(value: u16) -> u16 { ((value & Self::MASK_U16) as i32 >> BIT_FIELD_SHIFT_0) as u16 }
}

impl BitFieldOperation {
    pub const MASK_OPERATION: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_operation(value: Operation) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_operation(value: usize) -> Operation {
        Operation::operation(((value & Self::MASK_OPERATION) >> BIT_FIELD_SHIFT_53) as u8)
    }
}

impl BitFieldBool0U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u8;
}

impl BitFieldBool0U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldBool0Usize {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldBool0U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitFieldBool1U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1)) as u8;
}

impl BitFieldBool1U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitFieldBool1Usize {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitFieldBool1U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1)) as u16;
}

impl BitFieldBool10U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_10);
}

impl BitFieldBool10U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_10)) as u16;
}

impl BitFieldBool11U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_11);
}

impl BitFieldBool11U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_11)) as u16;
}

impl BitFieldBool12 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitFieldBool13U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitFieldBool13Usize {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitFieldBool14 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_14);
}

impl BitFieldBool15U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_15);
}

impl BitFieldBool15U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_15)) as u16;
}

impl BitFieldBool16 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitFieldBool17 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_17 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_17);
}

impl BitFieldBool18 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_18);
}

impl BitFieldBool19 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_19);
}

impl BitFieldBool2U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2)) as u8;
}

impl BitFieldBool2U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldBool2U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2)) as u16;
}

impl BitFieldBool20 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_20);
}

impl BitFieldBool21 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_21 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_21);
}

impl BitFieldBool22 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_22 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_22);
}

impl BitFieldBool23 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_23);
}

impl BitFieldBool24 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_24);
}

impl BitFieldBool25 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_25);
}

impl BitFieldBool26 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_26);
}

impl BitFieldBool27 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_27 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_27);
}

impl BitFieldBool28 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_28);
}

impl BitFieldBool29 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_29);
}

impl BitFieldBool3U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3)) as u8;
}

impl BitFieldBool3U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitFieldBool30 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_30 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_30);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: u32 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid_bool(value: bool) -> bool { (Self::to_value(value) as u32 & !Self::MAX) == 0 }
}

impl BitFieldBool31 {
    pub const MASK_BOOL: u32 = 2147483648;
}

impl BitFieldBool4U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4)) as u8;
}

impl BitFieldBool4U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldBool5U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5)) as u8;
}

impl BitFieldBool5U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitFieldBool52 {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_52 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_52);
}

impl BitFieldBool53 {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitFieldBool6U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6)) as u8;
}

impl BitFieldBool6U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldBool7U8 {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7)) as u8;
}

impl BitFieldBool7U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitFieldBool8U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitFieldBool8U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8)) as u16;
}

impl BitFieldBool9U32 {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitFieldBool9U16 {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9)) as u16;
}

impl BitFieldI32_0_10 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_0_11 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_0_2 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_0_29 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_0_5 {
    pub const MASK_I32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_5) as u8;

    pub const MAX: u8 = Self::NUM_VALUES.wrapping_sub(1);

    #[inline]
    pub unsafe fn is_valid_i32_0(value: i32) -> bool { (Self::to_value(value) as u8 as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode_i32_0(value: i32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_i32_0(value), c"is_valid(value)");
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_i32(value: u8) -> i32 { (value & Self::MASK_I32) as i32 >> BIT_FIELD_SHIFT_0 }
}

impl BitFieldI32_0_5_2 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_1_20 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_1_3 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_1_30 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_1: u32 = 0xfffffffe;

impl BitFieldI32_10_10 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_10_11 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_10_20 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_10_4 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_16 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_16);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_2 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_28) - (1 << BIT_FIELD_SHIFT_2);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_21 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_21 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_21);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_23_2 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_25 {
    pub const MASK_I32: u32 = 0xfe000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_7;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_26 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_26);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_29: u32 = 3758096384;

impl BitFieldI32_3_23 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_3);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_3: u32 = 0xfffffff8;

impl BitFieldI32_31_16 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_31 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_31);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_4_20 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_4);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_4: u32 = 0xfffffff0;

impl BitFieldI32_4_3 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_5_4 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_5_5 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_50 {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_50 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_50);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_6 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_7 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_8 {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUtf8Variant {
    pub const MASK_UTF8_VARIANT: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_utf8_variant(value: Utf8Variant) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_utf8_variant(value: u32) -> Utf8Variant {
        Utf8Variant::utf8_variant(((value & Self::MASK_UTF8_VARIANT) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldU8_0_1 {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU8_0_8 {
    pub const MASK_U8: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0)) as u16;

    #[inline]
    pub unsafe fn encode_u8_0(value: u8) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_0) as u16
    }

    #[inline]
    pub unsafe fn decode_u8_0(value: u16) -> u8 { ((value & Self::MASK_U8) as i32 >> BIT_FIELD_SHIFT_0) as u8 }
}

impl BitFieldU8_14 {
    pub const MASK_U8: u32 = (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_14);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU8_26 {
    pub const MASK_U8: u32 = 0xfc000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU8_3 {
    pub const MASK_U8: u8 = ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_3)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_5) as u8;

    pub const MAX: u8 = Self::NUM_VALUES.wrapping_sub(1);

    #[inline]
    pub unsafe fn is_valid_u8_3(value: u8) -> bool { (Self::to_value(value) as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode_u8_3(value: u8) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u8_3(value), c"is_valid(value)");
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_3) as u8
    }

    #[inline]
    pub unsafe fn decode_u8_3_2(value: u8) -> u8 { ((value & Self::MASK_U8) as i32 >> BIT_FIELD_SHIFT_3) as u8 }
}

impl BitFieldU8_48_2 {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_48 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_48);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU8_48_8 {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_48 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_48);

    #[inline]
    pub unsafe fn encode_u8_48(value: u8) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_48
    }

    /// Returns a type U with the bit field value updated.
    #[inline]
    pub unsafe fn update_u8_48(previous: usize, value: u8) -> usize {
        (previous & !Self::MASK_U8) | Self::encode_u8_48(value)
    }
}

impl BitFieldU8_50 {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_50 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_50);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_12 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_12) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_12;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_24 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_24) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_29 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_3 {
    pub const MASK_U32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_3) as u8;

    pub const MAX: u8 = Self::NUM_VALUES.wrapping_sub(1);
}

impl BitFieldU32_0_30 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_30_2 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_31 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_31) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_31;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_32 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_32) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldU32_0_4 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_7 {
    pub const MASK_U32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_7) as u8;

    pub const MAX: u8 = Self::NUM_VALUES.wrapping_sub(1);
}

impl BitFieldU32_1_30 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_11 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_11);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_13_5 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_13);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_15 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_15);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_15;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_16 {
    pub const MASK_U32: u32 = 0xffff0000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_19 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_19);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_2_24 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_24) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldU32_2_29 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_2);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_2: u32 = 0xfffffffc;

impl BitFieldU32_24 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_24);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_28 {
    pub const MASK_U32: u32 = 0xf0000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_3_32 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_32) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn update_u32_3(previous: usize, value: u32) -> usize {
        (previous & !Self::MASK_U32) | Self::encode_2::<{ BIT_FIELD_SHIFT_3 }>(value)
    }
}

pub const BIT_FIELD_MASK_30: u32 = 3221225472;

impl BitFieldU32_30_30 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_30 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_30);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_32 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_32 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_32);
}

impl BitFieldU32_5 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_26) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_26;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_52 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_52 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_52);
}

impl BitFieldU32_53 {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_53);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_6_11 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_6_3 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    pub const MASK_PROPERTY_ATTRIBUTES: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_7_16 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_7_23 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_8_23 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_8: u32 = 0xffffff00;

impl BitFieldU32_9_10 {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_9);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize15_0 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_15;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize16_0 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize26 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_26) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_26;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize8 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize15_1 {
    pub const MASK_USIZE: u16 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_1)) as u16;

    pub const NUM_VALUES: u16 = (1i32 << BIT_FIELD_SIZE_15) as u16;

    pub const MAX: u16 = Self::NUM_VALUES.wrapping_sub(1);

    #[inline]
    pub unsafe fn is_valid_usize_1(value: usize) -> bool {
        (Self::to_value(value) as u16 as i32 & !(Self::MAX as i32)) == 0
    }

    #[inline]
    pub unsafe fn encode_usize_1(value: usize) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_usize_1(value), c"is_valid(value)");
        ((Self::to_value(value) as u16 as i32) << BIT_FIELD_SHIFT_1) as u16
    }

    #[inline]
    pub unsafe fn decode_usize_1(value: u16) -> usize {
        ((value & Self::MASK_USIZE) as i32 >> BIT_FIELD_SHIFT_1) as usize
    }
}

impl BitFieldUsize16_16 {
    pub const MASK_USIZE: usize = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_16);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: usize = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn encode_usize_16(value: usize) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_usize_2::<{ Self::MAX }>(value), c"is_valid(value)");
        Self::to_value(value) << BIT_FIELD_SHIFT_16
    }
}

impl BitFieldUsize6 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_24);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize61 {
    pub const MASK_USIZE: usize = 0xfffffffffffffff8;
}

impl BitFieldUsize16_8 {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU16_19 {
    pub const MASK_U16: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_19);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid_u16(value: u16) -> bool { (Self::to_value(value) as u32 & !Self::MAX) == 0 }

    #[inline]
    pub unsafe fn encode_u16(value: u16) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u16(value), c"is_valid(value)");
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_19
    }
}

impl BitFieldU16_2 {
    pub const MASK_U16: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldModuleImportPhase {
    pub const MASK_MODULE_IMPORT_PHASE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_module_import_phase(value: ModuleImportPhase) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_module_import_phase(value: u32) -> ModuleImportPhase {
        ModuleImportPhase::module_import_phase(((value & Self::MASK_MODULE_IMPORT_PHASE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldPromiseState {
    pub const MASK_PROMISE_STATE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_promise_state(value: PromiseState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_promise_state(value: u32) -> PromiseState {
        PromiseState::promise_state((value & Self::MASK_PROMISE_STATE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldSideEffectType2 {
    pub const MASK_SIDE_EFFECT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldSideEffectType4 {
    pub const MASK_SIDE_EFFECT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldImmutableFlag {
    pub const MASK_IMMUTABLE_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitFieldResizableFlag {
    pub const MASK_RESIZABLE_FLAG: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldSharedFlag29 {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_29);
}

impl BitFieldSharedFlag3 {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitFieldSharedFlag5 {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitFieldEscapeKind {
    pub const MASK_ESCAPE_KIND: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn decode_escape_kind(value: u8) -> EscapeKind {
        EscapeKind::escape_kind(((value & Self::MASK_ESCAPE_KIND) as i32 >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldAbortReason {
    pub const MASK_ABORT_REASON: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_abort_reason(value: AbortReason) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_abort_reason(value: usize) -> AbortReason {
        AbortReason::abort_reason(((value & Self::MASK_ABORT_REASON) >> BIT_FIELD_SHIFT_53) as u8)
    }
}

impl BitFieldAllocationType {
    pub const MASK_ALLOCATION_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_allocation_type(value: AllocationType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_allocation_type(value: usize) -> AllocationType {
        AllocationType::allocation_type(((value & Self::MASK_ALLOCATION_TYPE) >> BIT_FIELD_SHIFT_53) as u8)
    }
}

impl BitFieldNodeType {
    pub const MASK_NODE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_node_type(value: AstNodeNodeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_node_type(value: u32) -> AstNodeNodeType {
        AstNodeNodeType::node_type(((value & Self::MASK_NODE_TYPE) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldAtomicMemoryOrder {
    pub const MASK_ATOMIC_MEMORY_ORDER: u32 = (1 << BIT_FIELD_SHIFT_27 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_27);

    #[inline]
    pub unsafe fn encode_atomic_memory_order(value: AtomicMemoryOrder) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_27
    }
}

impl BitFieldBailoutReason {
    pub const MASK_BAILOUT_REASON: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_18);

    #[inline]
    pub unsafe fn encode_bailout_reason(value: BailoutReason) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_18
    }

    #[inline]
    pub unsafe fn decode_bailout_reason(value: u32) -> BailoutReason {
        BailoutReason::bailout_reason(((value & Self::MASK_BAILOUT_REASON) >> BIT_FIELD_SHIFT_18) as u8)
    }
}

impl BitFieldBuiltin {
    pub const MASK_BUILTIN: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_8);

    #[inline]
    pub unsafe fn encode_builtin(value: Builtin) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_8
    }
}

impl BitFieldCachedTieringDecision {
    pub const MASK_CACHED_TIERING_DECISION: u8 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4)) as u8;

    #[inline]
    pub unsafe fn encode_cached_tiering_decision(value: CachedTieringDecision) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_4) as u8
    }

    #[inline]
    pub unsafe fn decode_cached_tiering_decision(value: u8) -> CachedTieringDecision {
        CachedTieringDecision::cached_tiering_decision(
            (value & Self::MASK_CACHED_TIERING_DECISION) as i32 >> BIT_FIELD_SHIFT_4,
        )
    }
}

impl BitFieldSpreadPosition {
    pub const MASK_SPREAD_POSITION: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode_spread_position(value: SpreadPosition) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_7
    }

    #[inline]
    pub unsafe fn decode_spread_position(value: u32) -> SpreadPosition {
        SpreadPosition::spread_position((value & Self::MASK_SPREAD_POSITION) >> BIT_FIELD_SHIFT_7)
    }
}

impl BitFieldCallFeedbackContent {
    pub const MASK_CALL_FEEDBACK_CONTENT: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn decode_call_feedback_content(value: u32) -> CallFeedbackContent {
        CallFeedbackContent::call_feedback_content(
            ((value & Self::MASK_CALL_FEEDBACK_CONTENT) >> BIT_FIELD_SHIFT_2) as i32,
        )
    }
}

impl BitFieldValueKind {
    pub const MASK_VALUE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_value_kind(value: ClassBoilerplateValueKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_value_kind(value: u32) -> ClassBoilerplateValueKind {
        ClassBoilerplateValueKind::value_kind((value & Self::MASK_VALUE_KIND) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldCodeType {
    pub const MASK_CODE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_29);

    #[inline]
    pub unsafe fn encode_code_type(value: CodeEntryCodeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_29
    }

    #[inline]
    pub unsafe fn decode_code_type(value: u32) -> CodeEntryCodeType {
        CodeEntryCodeType::code_type(((value & Self::MASK_CODE_TYPE) >> BIT_FIELD_SHIFT_29) as i32)
    }
}

impl BitFieldCodeKind {
    pub const MASK_CODE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_code_kind(value: CodeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_code_kind(value: u32) -> CodeKind {
        CodeKind::code_kind(((value & Self::MASK_CODE_KIND) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldDeoptimizeReason {
    pub const MASK_DEOPTIMIZE_REASON: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_deoptimize_reason(value: DeoptimizeReason) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_deoptimize_reason(value: usize) -> DeoptimizeReason {
        DeoptimizeReason::deoptimize_reason(((value & Self::MASK_DEOPTIMIZE_REASON) >> BIT_FIELD_SHIFT_53) as u8)
    }
}

impl BitFieldFastIterableState {
    pub const MASK_FAST_ITERABLE_STATE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_fast_iterable_state(value: FastIterableState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_fast_iterable_state(value: u32) -> FastIterableState {
        FastIterableState::fast_iterable_state(((value & Self::MASK_FAST_ITERABLE_STATE) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldDisposableStackState {
    pub const MASK_DISPOSABLE_STACK_STATE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_disposable_stack_state(value: DisposableStackState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn update_disposable_stack_state(previous: u32, value: DisposableStackState) -> u32 {
        (previous & !Self::MASK_DISPOSABLE_STACK_STATE) | Self::encode_disposable_stack_state(value)
    }

    #[inline]
    pub unsafe fn decode_disposable_stack_state(value: u32) -> DisposableStackState {
        DisposableStackState::disposable_stack_state(
            ((value & Self::MASK_DISPOSABLE_STACK_STATE) >> BIT_FIELD_SHIFT_0) as i32,
        )
    }
}

impl BitFieldDisposeMethodCallType {
    pub const MASK_DISPOSE_METHOD_CALL_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_dispose_method_call_type(value: DisposeMethodCallType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_dispose_method_call_type(value: u32) -> DisposeMethodCallType {
        DisposeMethodCallType::dispose_method_call_type(
            ((value & Self::MASK_DISPOSE_METHOD_CALL_TYPE) >> BIT_FIELD_SHIFT_0) as i32,
        )
    }
}

impl BitFieldDisposeMethodHint {
    pub const MASK_DISPOSE_METHOD_HINT: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode_dispose_method_hint(value: DisposeMethodHint) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_1
    }

    #[inline]
    pub unsafe fn decode_dispose_method_hint(value: u32) -> DisposeMethodHint {
        DisposeMethodHint::dispose_method_hint(((value & Self::MASK_DISPOSE_METHOD_HINT) >> BIT_FIELD_SHIFT_1) as i32)
    }
}

impl BitFieldElementsKind0 {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldElementsKind2 {
    pub const MASK_ELEMENTS_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_2)) as u8;

    #[inline]
    pub unsafe fn encode_elements_kind_2(value: ElementsKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_2) as u8
    }

    #[inline]
    pub unsafe fn decode_elements_kind(value: u8) -> ElementsKind {
        ElementsKind::elements_kind(((value & Self::MASK_ELEMENTS_KIND) as i32 >> BIT_FIELD_SHIFT_2) as u8)
    }
}

impl BitFieldElementsKind4 {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldExtendedMapKind {
    pub const MASK_EXTENDED_MAP_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode_extended_map_kind(value: ExtendedMapKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_extended_map_kind(value: u8) -> ExtendedMapKind {
        ExtendedMapKind::extended_map_kind(((value & Self::MASK_EXTENDED_MAP_KIND) as i32 >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldExternalArrayType {
    pub const MASK_EXTERNAL_ARRAY_TYPE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitFieldFieldIndexEncoding {
    pub const MASK_FIELD_INDEX_ENCODING: usize =
        (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_14);

    #[inline]
    pub unsafe fn encode_field_index_encoding(value: FieldIndexEncoding) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_14
    }

    #[inline]
    pub unsafe fn decode_field_index_encoding(value: usize) -> FieldIndexEncoding {
        FieldIndexEncoding::encoding(((value & Self::MASK_FIELD_INDEX_ENCODING) >> BIT_FIELD_SHIFT_14) as u32)
    }
}

impl BitFieldFunctionKind0 {
    pub const MASK_FUNCTION_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldFunctionKind16 {
    pub const MASK_FUNCTION_KIND: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitFieldFunctionSyntaxKind {
    pub const MASK_FUNCTION_SYNTAX_KIND: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode_function_syntax_kind(value: FunctionSyntaxKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_7
    }

    #[inline]
    pub unsafe fn decode_function_syntax_kind(value: u32) -> FunctionSyntaxKind {
        FunctionSyntaxKind::function_syntax_kind(((value & Self::MASK_FUNCTION_SYNTAX_KIND) >> BIT_FIELD_SHIFT_7) as u8)
    }
}

impl BitFieldNodeState {
    pub const MASK_NODE_STATE: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode_node_state(value: GlobalHandlesNodeState) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_node_state(value: u8) -> GlobalHandlesNodeState {
        GlobalHandlesNodeState::state(((value & Self::MASK_NODE_STATE) as i32 >> BIT_FIELD_SHIFT_0) as u32)
    }
}

impl BitFieldCatchPrediction {
    pub const MASK_CATCH_PREDICTION: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_catch_prediction(value: CatchPrediction) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_catch_prediction(value: u32) -> CatchPrediction {
        CatchPrediction::catch_prediction((value & Self::MASK_CATCH_PREDICTION) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldHeapGraphEdgeType {
    pub const MASK_HEAP_GRAPH_EDGE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_heap_graph_edge_type(value: HeapGraphEdgeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_heap_graph_edge_type(value: u32) -> HeapGraphEdgeType {
        HeapGraphEdgeType::type_((value & Self::MASK_HEAP_GRAPH_EDGE_TYPE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldHoleCheckMode {
    pub const MASK_HOLE_CHECK_MODE: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);

    #[inline]
    pub unsafe fn encode_hole_check_mode(value: HoleCheckMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_12
    }

    #[inline]
    pub unsafe fn update_hole_check_mode(previous: u32, value: HoleCheckMode) -> u32 {
        (previous & !Self::MASK_HOLE_CHECK_MODE) | Self::encode_hole_check_mode(value)
    }

    #[inline]
    pub unsafe fn decode_hole_check_mode(value: u32) -> HoleCheckMode {
        HoleCheckMode::hole_check_mode(((value & Self::MASK_HOLE_CHECK_MODE) >> BIT_FIELD_SHIFT_12) as i32)
    }
}

impl BitFieldInitializationFlag12 {
    pub const MASK_INITIALIZATION_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12)) as u16;

    #[inline]
    pub unsafe fn encode_initialization_flag(value: InitializationFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_12) as u16
    }

    #[inline]
    pub unsafe fn decode_initialization_flag(value: u16) -> InitializationFlag {
        InitializationFlag::initialization_flag(
            ((value & Self::MASK_INITIALIZATION_FLAG) as i32 >> BIT_FIELD_SHIFT_12) as u8,
        )
    }
}

impl BitFieldInitializationFlag4 {
    pub const MASK_INITIALIZATION_FLAG: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode_initialization_flag(value: InitializationFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_4
    }

    #[inline]
    pub unsafe fn decode_initialization_flag(value: u32) -> InitializationFlag {
        InitializationFlag::initialization_flag(((value & Self::MASK_INITIALIZATION_FLAG) >> BIT_FIELD_SHIFT_4) as u8)
    }
}

impl BitFieldInstanceType20 {
    pub const MASK_INSTANCE_TYPE: u32 = 0xfff00000;
}

impl BitFieldInstanceType8 {
    pub const MASK_INSTANCE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_12) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitFieldIsStaticFlag14 {
    pub const MASK_IS_STATIC_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_14)) as u16;

    #[inline]
    pub unsafe fn encode_is_static_flag(value: IsStaticFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_14) as u16
    }

    #[inline]
    pub unsafe fn decode_is_static_flag(value: u16) -> IsStaticFlag {
        IsStaticFlag::is_static_flag(((value & Self::MASK_IS_STATIC_FLAG) as i32 >> BIT_FIELD_SHIFT_14) as u8)
    }
}

impl BitFieldIsStaticFlag23 {
    pub const MASK_IS_STATIC_FLAG: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode_is_static_flag(value: IsStaticFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_23
    }

    #[inline]
    pub unsafe fn decode_is_static_flag(value: u32) -> IsStaticFlag {
        IsStaticFlag::is_static_flag(((value & Self::MASK_IS_STATIC_FLAG) >> BIT_FIELD_SHIFT_23) as u8)
    }
}

impl BitFieldDateTimeStyle3 {
    pub const MASK_DATE_TIME_STYLE: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitFieldDateTimeStyle6 {
    pub const MASK_DATE_TIME_STYLE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldHourCycle {
    pub const MASK_HOUR_CYCLE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_hour_cycle(value: HourCycle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_hour_cycle(value: u32) -> HourCycle {
        HourCycle::hour_cycle(((value & Self::MASK_HOUR_CYCLE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJSDisplayNamesFallback {
    pub const MASK_JS_DISPLAY_NAMES_FALLBACK: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode_js_display_names_fallback(value: JSDisplayNamesFallback) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_2
    }

    #[inline]
    pub unsafe fn update_js_display_names_fallback(previous: u32, value: JSDisplayNamesFallback) -> u32 {
        (previous & !Self::MASK_JS_DISPLAY_NAMES_FALLBACK) | Self::encode_js_display_names_fallback(value)
    }

    #[inline]
    pub unsafe fn decode_js_display_names_fallback(value: u32) -> JSDisplayNamesFallback {
        JSDisplayNamesFallback::fallback(((value & Self::MASK_JS_DISPLAY_NAMES_FALLBACK) >> BIT_FIELD_SHIFT_2) as i32)
    }
}

impl BitFieldLanguageDisplay {
    pub const MASK_LANGUAGE_DISPLAY: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_language_display(value: LanguageDisplay) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn update_language_display(previous: u32, value: LanguageDisplay) -> u32 {
        (previous & !Self::MASK_LANGUAGE_DISPLAY) | Self::encode_language_display(value)
    }

    #[inline]
    pub unsafe fn decode_language_display(value: u32) -> LanguageDisplay {
        LanguageDisplay::language_display(((value & Self::MASK_LANGUAGE_DISPLAY) >> BIT_FIELD_SHIFT_3) as i32)
    }
}

impl BitFieldJSDisplayNamesStyle {
    pub const MASK_JS_DISPLAY_NAMES_STYLE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_display_names_style(value: JSDisplayNamesStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_js_display_names_style(value: u32) -> JSDisplayNamesStyle {
        JSDisplayNamesStyle::style(((value & Self::MASK_JS_DISPLAY_NAMES_STYLE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJSDurationFormatDisplay0 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldJSDurationFormatDisplay1 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitFieldJSDurationFormatDisplay2 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldJSDurationFormatDisplay3 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitFieldJSDurationFormatDisplay4 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldJSDurationFormatDisplay5 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitFieldJSDurationFormatDisplay6 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldJSDurationFormatDisplay7 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitFieldJSDurationFormatDisplay8 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitFieldJSDurationFormatDisplay9 {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitFieldFieldStyle10 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_10);
}

impl BitFieldFieldStyle13 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitFieldFieldStyle16 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitFieldFieldStyle19 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_19);
}

impl BitFieldFieldStyle2 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldFieldStyle22 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_22 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_22);
}

impl BitFieldFieldStyle25 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_25);
}

impl BitFieldFieldStyle4 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldFieldStyle6 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitFieldFieldStyle8 {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitFieldJSDurationFormatSeparator {
    pub const MASK_JS_DURATION_FORMAT_SEPARATOR: u32 =
        (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_28);

    #[inline]
    pub unsafe fn encode_js_duration_format_separator(value: JSDurationFormatSeparator) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_28
    }

    #[inline]
    pub unsafe fn decode_js_duration_format_separator(value: u32) -> JSDurationFormatSeparator {
        JSDurationFormatSeparator::separator(
            ((value & Self::MASK_JS_DURATION_FORMAT_SEPARATOR) >> BIT_FIELD_SHIFT_28) as i32,
        )
    }
}

impl BitFieldJSDurationFormatStyle {
    pub const MASK_JS_DURATION_FORMAT_STYLE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_duration_format_style(value: JSDurationFormatStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_js_duration_format_style(value: u32) -> JSDurationFormatStyle {
        JSDurationFormatStyle::style(((value & Self::MASK_JS_DURATION_FORMAT_STYLE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJSListFormatStyle {
    pub const MASK_JS_LIST_FORMAT_STYLE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_list_format_style(value: JSListFormatStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_js_list_format_style(value: u32) -> JSListFormatStyle {
        JSListFormatStyle::style(((value & Self::MASK_JS_LIST_FORMAT_STYLE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJSListFormatType {
    pub const MASK_JS_LIST_FORMAT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode_js_list_format_type(value: JSListFormatType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_2
    }

    #[inline]
    pub unsafe fn decode_js_list_format_type(value: u32) -> JSListFormatType {
        JSListFormatType::type_(((value & Self::MASK_JS_LIST_FORMAT_TYPE) >> BIT_FIELD_SHIFT_2) as i32)
    }
}

impl BitFieldJSPluralRulesType {
    pub const MASK_JS_PLURAL_RULES_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_plural_rules_type(value: JSPluralRulesType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn update_js_plural_rules_type(previous: u32, value: JSPluralRulesType) -> u32 {
        (previous & !Self::MASK_JS_PLURAL_RULES_TYPE) | Self::encode_js_plural_rules_type(value)
    }

    #[inline]
    pub unsafe fn decode_js_plural_rules_type(value: u32) -> JSPluralRulesType {
        JSPluralRulesType::type_(((value & Self::MASK_JS_PLURAL_RULES_TYPE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJSRelativeTimeFormatNumeric {
    pub const MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_relative_time_format_numeric(value: JSRelativeTimeFormatNumeric) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn update_js_relative_time_format_numeric(previous: u32, value: JSRelativeTimeFormatNumeric) -> u32 {
        (previous & !Self::MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC) | Self::encode_js_relative_time_format_numeric(value)
    }

    #[inline]
    pub unsafe fn decode_js_relative_time_format_numeric(value: u32) -> JSRelativeTimeFormatNumeric {
        JSRelativeTimeFormatNumeric::numeric(
            ((value & Self::MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC) >> BIT_FIELD_SHIFT_0) as i32,
        )
    }
}

impl BitFieldJSSegmenterGranularity {
    pub const MASK_JS_SEGMENTER_GRANULARITY: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_js_segmenter_granularity(value: JSSegmenterGranularity) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_js_segmenter_granularity(value: u32) -> JSSegmenterGranularity {
        JSSegmenterGranularity::granularity(((value & Self::MASK_JS_SEGMENTER_GRANULARITY) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldJsonContinuationType {
    pub const MASK_JSON_CONTINUATION_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    pub const MASK_JSON_CONTINUATION_TYPE_2: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn decode_json_continuation_type(value: u32) -> JsonContinuationType {
        JsonContinuationType::type_u8(((value & Self::MASK_JSON_CONTINUATION_TYPE) >> BIT_FIELD_SHIFT_0) as u8)
    }

    #[inline]
    pub unsafe fn decode_json_continuation_type_2(value: u32) -> JsonContinuationType {
        JsonContinuationType::type_u16(((value & Self::MASK_JSON_CONTINUATION_TYPE_2) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldKeyedAccessStoreMode {
    pub const MASK_KEYED_ACCESS_STORE_MODE: u32 =
        (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode_keyed_access_store_mode(value: KeyedAccessStoreMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_6
    }

    #[inline]
    pub unsafe fn decode_keyed_access_store_mode(value: u32) -> KeyedAccessStoreMode {
        KeyedAccessStoreMode::keyed_access_store_mode(
            ((value & Self::MASK_KEYED_ACCESS_STORE_MODE) >> BIT_FIELD_SHIFT_6) as u8,
        )
    }
}

impl BitFieldLanguageMode0U8 {
    pub const MASK_LANGUAGE_MODE: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode_language_mode_0(value: LanguageMode) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_language_mode(value: u8) -> LanguageMode {
        LanguageMode::language_mode(((value & Self::MASK_LANGUAGE_MODE) != 0) as u8)
    }
}

impl BitFieldLanguageMode0U32 {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldLanguageMode12 {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitFieldLanguageMode4 {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitFieldLanguageMode5 {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitFieldLanguageMode7 {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitFieldLocationType {
    pub const MASK_LOCATION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_location_type(value: LocationType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_location_type(value: u32) -> LocationType {
        LocationType::location_type((value & Self::MASK_LOCATION_TYPE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldLiteralType {
    pub const MASK_LITERAL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode_literal_type(value: LiteralType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_7
    }

    #[inline]
    pub unsafe fn decode_literal_type(value: u32) -> LiteralType {
        LiteralType::type_((value & Self::MASK_LITERAL_TYPE) >> BIT_FIELD_SHIFT_7)
    }
}

impl BitFieldDepthKind {
    pub const MASK_DEPTH_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_depth_kind(value: DepthKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_depth_kind(value: u32) -> DepthKind {
        DepthKind::depth_kind((value & Self::MASK_DEPTH_KIND) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldLoadHandlerKind {
    pub const MASK_LOAD_HANDLER_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_load_handler_kind(value: LoadHandlerKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_load_handler_kind(value: u32) -> LoadHandlerKind {
        LoadHandlerKind::kind(((value & Self::MASK_LOAD_HANDLER_KIND) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldCodeTag {
    pub const MASK_CODE_TAG: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_code_tag(value: CodeTag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_code_tag(value: u32) -> CodeTag {
        CodeTag::code_tag(((value & Self::MASK_CODE_TAG) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldMachineRepresentation0 {
    pub const MASK_MACHINE_REPRESENTATION: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_machine_representation(value: MachineRepresentation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_machine_representation(value: u32) -> MachineRepresentation {
        MachineRepresentation::machine_representation(
            ((value & Self::MASK_MACHINE_REPRESENTATION) >> BIT_FIELD_SHIFT_0) as u8,
        )
    }
}

impl BitFieldMachineRepresentation4 {
    pub const MASK_MACHINE_REPRESENTATION: usize =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode_machine_representation(value: MachineRepresentation) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_4
    }

    #[inline]
    pub unsafe fn decode_machine_representation(value: usize) -> MachineRepresentation {
        MachineRepresentation::machine_representation(
            ((value & Self::MASK_MACHINE_REPRESENTATION) >> BIT_FIELD_SHIFT_4) as u8,
        )
    }
}

impl BitFieldMaybeAssignedFlag13 {
    pub const MASK_MAYBE_ASSIGNED_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13)) as u16;

    #[inline]
    pub unsafe fn encode_maybe_assigned_flag_13(value: MaybeAssignedFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_13) as u16
    }

    #[inline]
    pub unsafe fn decode_maybe_assigned_flag(value: u16) -> MaybeAssignedFlag {
        MaybeAssignedFlag::maybe_assigned_flag(
            ((value & Self::MASK_MAYBE_ASSIGNED_FLAG) as i32 >> BIT_FIELD_SHIFT_13) as u8,
        )
    }
}

impl BitFieldMaybeAssignedFlag5 {
    pub const MASK_MAYBE_ASSIGNED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode_maybe_assigned_flag_5(value: MaybeAssignedFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_5
    }

    #[inline]
    pub unsafe fn decode_maybe_assigned_flag(value: u32) -> MaybeAssignedFlag {
        MaybeAssignedFlag::maybe_assigned_flag(((value & Self::MASK_MAYBE_ASSIGNED_FLAG) >> BIT_FIELD_SHIFT_5) as u8)
    }
}

impl BitFieldMaybeAssignedFlag53 {
    pub const MASK_MAYBE_ASSIGNED_FLAG: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitFieldHashFieldType {
    pub const MASK_HASH_FIELD_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_hash_field_type(value: HashFieldType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_hash_field_type(value: u32) -> HashFieldType {
        HashFieldType::hash_field_type((value & Self::MASK_HASH_FIELD_TYPE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldParseRestriction {
    pub const MASK_PARSE_RESTRICTION: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode_parse_restriction(value: ParseRestriction) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_5
    }

    #[inline]
    pub unsafe fn update_parse_restriction(previous: u32, value: ParseRestriction) -> u32 {
        (previous & !Self::MASK_PARSE_RESTRICTION) | Self::encode_parse_restriction(value)
    }

    #[inline]
    pub unsafe fn decode_parse_restriction(value: u32) -> ParseRestriction {
        ParseRestriction::parse_restriction(((value & Self::MASK_PARSE_RESTRICTION) != 0) as u8)
    }
}

impl BitFieldExpressionType {
    pub const MASK_EXPRESSION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode_expression_type(value: ExpressionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_4
    }

    #[inline]
    pub unsafe fn decode_expression_type(value: u32) -> ExpressionType {
        ExpressionType::expression_type((value & Self::MASK_EXPRESSION_TYPE) >> BIT_FIELD_SHIFT_4)
    }
}

impl BitFieldPreParserExpressionType {
    pub const MASK_PRE_PARSER_EXPRESSION_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_pre_parser_expression_type(value: PreParserExpressionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_pre_parser_expression_type(value: u32) -> PreParserExpressionType {
        PreParserExpressionType::type_((value & Self::MASK_PRE_PARSER_EXPRESSION_TYPE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldPreParserIdentifierType {
    pub const MASK_PRE_PARSER_IDENTIFIER_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode_pre_parser_identifier_type(value: PreParserIdentifierType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_4
    }

    #[inline]
    pub unsafe fn decode_pre_parser_identifier_type(value: u32) -> PreParserIdentifierType {
        PreParserIdentifierType::type_(((value & Self::MASK_PRE_PARSER_IDENTIFIER_TYPE) >> BIT_FIELD_SHIFT_4) as u8)
    }
}

impl BitFieldPrivateSymbolKind {
    pub const MASK_PRIVATE_SYMBOL_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_private_symbol_kind(value: PrivateSymbolKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_private_symbol_kind(value: u32) -> PrivateSymbolKind {
        PrivateSymbolKind::private_symbol_kind(((value & Self::MASK_PRIVATE_SYMBOL_KIND) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldPropertyAttributes {
    pub const MASK_PROPERTY_ATTRIBUTES: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitFieldPropertyCellType {
    pub const MASK_PROPERTY_CELL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode_property_cell_type(value: PropertyCellType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_5
    }

    #[inline]
    pub unsafe fn decode_property_cell_type(value: u32) -> PropertyCellType {
        PropertyCellType::property_cell_type(((value & Self::MASK_PROPERTY_CELL_TYPE) >> BIT_FIELD_SHIFT_5) as i32)
    }
}

impl BitFieldPropertyConstness1 {
    pub const MASK_PROPERTY_CONSTNESS: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode_property_constness(value: PropertyConstness) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_1
    }

    #[inline]
    pub unsafe fn decode_property_constness(value: u32) -> PropertyConstness {
        PropertyConstness::property_constness(((value & Self::MASK_PROPERTY_CONSTNESS) >> BIT_FIELD_SHIFT_1) as i32)
    }
}

impl BitFieldPropertyConstness53 {
    pub const MASK_PROPERTY_CONSTNESS: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_property_constness(value: PropertyConstness) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_property_constness(value: usize) -> PropertyConstness {
        PropertyConstness::property_constness(((value & Self::MASK_PROPERTY_CONSTNESS) >> BIT_FIELD_SHIFT_53) as i32)
    }
}

impl BitFieldPropertyKind {
    pub const MASK_PROPERTY_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_property_kind(value: PropertyKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_property_kind(value: u32) -> PropertyKind {
        PropertyKind::property_kind(((value & Self::MASK_PROPERTY_KIND) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldPropertyLocation {
    pub const MASK_PROPERTY_LOCATION: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode_property_location(value: PropertyLocation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_5
    }

    #[inline]
    pub unsafe fn decode_property_location(value: u32) -> PropertyLocation {
        PropertyLocation::property_location(((value & Self::MASK_PROPERTY_LOCATION) >> BIT_FIELD_SHIFT_5) as i32)
    }
}

impl BitFieldReturnStatementType {
    pub const MASK_RETURN_STATEMENT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode_return_statement_type(value: ReturnStatementType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_6
    }

    #[inline]
    pub unsafe fn decode_return_statement_type(value: u32) -> ReturnStatementType {
        ReturnStatementType::type_((value & Self::MASK_RETURN_STATEMENT_TYPE) >> BIT_FIELD_SHIFT_6)
    }
}

impl BitFieldScopeType {
    pub const MASK_SCOPE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_scope_type(value: ScopeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_scope_type(value: u32) -> ScopeType {
        ScopeType::scope_type(((value & Self::MASK_SCOPE_TYPE) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldCompilationKind {
    pub const MASK_COMPILATION_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_compilation_kind(value: CompilationKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_compilation_kind(value: u32) -> CompilationKind {
        CompilationKind::compilation_kind(((value & Self::MASK_COMPILATION_KIND) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldCompilationState {
    pub const MASK_COMPILATION_STATE: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_compilation_state(value: ScriptCompilationState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn update_compilation_state(previous: u32, value: ScriptCompilationState) -> u32 {
        (previous & !Self::MASK_COMPILATION_STATE) | Self::encode_compilation_state(value)
    }

    #[inline]
    pub unsafe fn decode_compilation_state(value: u32) -> ScriptCompilationState {
        ScriptCompilationState::compilation_state(((value & Self::MASK_COMPILATION_STATE) >> BIT_FIELD_SHIFT_3) as i32)
    }
}

impl BitFieldSpecialValueType {
    pub const MASK_SPECIAL_VALUE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_special_value_type(value: SpecialValueType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_special_value_type(value: u32) -> SpecialValueType {
        SpecialValueType::special_value_type((value & Self::MASK_SPECIAL_VALUE_TYPE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldSpeculationMode0 {
    pub const MASK_SPECULATION_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitFieldSpeculationMode28 {
    pub const MASK_SPECULATION_MODE: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_28);
}

impl BitFieldStoreHandlerKind {
    pub const MASK_STORE_HANDLER_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_store_handler_kind(value: StoreHandlerKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_store_handler_kind(value: u32) -> StoreHandlerKind {
        StoreHandlerKind::kind(((value & Self::MASK_STORE_HANDLER_KIND) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldOnAbruptResume {
    pub const MASK_ON_ABRUPT_RESUME: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode_on_abrupt_resume(value: OnAbruptResume) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_7
    }

    #[inline]
    pub unsafe fn decode_on_abrupt_resume(value: u32) -> OnAbruptResume {
        OnAbruptResume::on_abrupt_resume((value & Self::MASK_ON_ABRUPT_RESUME) >> BIT_FIELD_SHIFT_7)
    }
}

impl BitFieldTokenValue6 {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn update_token_value(previous: u32, value: TokenValue) -> u32 {
        (previous & !Self::MASK_TOKEN_VALUE) | Self::encode_token_value::<{ BIT_FIELD_SHIFT_6 }>(value)
    }
}

impl BitFieldTokenValue7 {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitFieldTokenValue8 {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitFieldTypedArrayAccessMode {
    pub const MASK_TYPED_ARRAY_ACCESS_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_typed_array_access_mode(value: TypedArrayAccessMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_typed_array_access_mode(value: usize) -> TypedArrayAccessMode {
        TypedArrayAccessMode::typed_array_access_mode(
            ((value & Self::MASK_TYPED_ARRAY_ACCESS_MODE) >> BIT_FIELD_SHIFT_53) as i32,
        )
    }
}

impl BitFieldForceHoleInitializationFlag {
    pub const MASK_FORCE_HOLE_INITIALIZATION_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_8)) as u16;

    #[inline]
    pub unsafe fn encode_force_hole_initialization_flag(value: ForceHoleInitializationFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u16 as i32) << BIT_FIELD_SHIFT_8) as u16
    }

    #[inline]
    pub unsafe fn decode_force_hole_initialization_flag(value: u16) -> ForceHoleInitializationFlag {
        ForceHoleInitializationFlag::force_hole_initialization_flag(
            ((value & Self::MASK_FORCE_HOLE_INITIALIZATION_FLAG) as i32 >> BIT_FIELD_SHIFT_8) as u32,
        )
    }
}

impl BitFieldHoleCheckState {
    pub const MASK_HOLE_CHECK_STATE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_10)) as u16;

    #[inline]
    pub unsafe fn encode_hole_check_state(value: HoleCheckState) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_10) as u16
    }

    #[inline]
    pub unsafe fn decode_hole_check_state(value: u16) -> HoleCheckState {
        HoleCheckState::hole_check_state(((value & Self::MASK_HOLE_CHECK_STATE) as i32 >> BIT_FIELD_SHIFT_10) as u8)
    }
}

impl BitFieldVariableAllocationInfo12 {
    pub const MASK_VARIABLE_ALLOCATION_INFO: u32 =
        (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitFieldVariableAllocationInfo7 {
    pub const MASK_VARIABLE_ALLOCATION_INFO: u32 =
        (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitFieldVariableKind {
    pub const MASK_VARIABLE_KIND: u16 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4)) as u16;

    #[inline]
    pub unsafe fn encode_variable_kind(value: VariableKind) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << BIT_FIELD_SHIFT_4) as u16
    }

    #[inline]
    pub unsafe fn decode_variable_kind(value: u16) -> VariableKind {
        VariableKind::variable_kind(((value & Self::MASK_VARIABLE_KIND) as i32 >> BIT_FIELD_SHIFT_4) as u8)
    }
}

impl BitFieldVariableLocation0 {
    pub const MASK_VARIABLE_LOCATION: u16 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitFieldVariableLocation7 {
    pub const MASK_VARIABLE_LOCATION: u16 =
        ((1i32 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7)) as u16;
}

impl BitFieldVariableMode0U32 {
    pub const MASK_VARIABLE_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_variable_mode_0(value: VariableMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_variable_mode(value: u32) -> VariableMode {
        VariableMode::variable_mode(((value & Self::MASK_VARIABLE_MODE) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldVariableMode0U16 {
    pub const MASK_VARIABLE_MODE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitFieldVariableMode4 {
    pub const MASK_VARIABLE_MODE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_4)) as u16;
}

impl BitFieldWeaknessType {
    pub const MASK_WEAKNESS_TYPE: u8 =
        ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3)) as u8;

    #[inline]
    pub unsafe fn encode_weakness_type(value: WeaknessType) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_3) as u8
    }

    #[inline]
    pub unsafe fn decode_weakness_type(value: u8) -> WeaknessType {
        WeaknessType::weakness_type((value & Self::MASK_WEAKNESS_TYPE) as i32 >> BIT_FIELD_SHIFT_3)
    }
}

impl BitFieldAddressingMode {
    pub const MASK_ADDRESSING_MODE: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_10);

    #[inline]
    pub unsafe fn encode_addressing_mode(value: AddressingMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_10
    }

    #[inline]
    pub unsafe fn decode_addressing_mode(value: u32) -> AddressingMode {
        AddressingMode::addressing_mode(((value & Self::MASK_ADDRESSING_MODE) >> BIT_FIELD_SHIFT_10) as u8)
    }
}

impl BitFieldArchOpcode {
    pub const MASK_ARCH_OPCODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_arch_opcode(value: ArchOpcode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_arch_opcode(value: u32) -> ArchOpcode {
        ArchOpcode::arch_opcode((value & Self::MASK_ARCH_OPCODE) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldAtomicWidth {
    pub const MASK_ATOMIC_WIDTH: u32 = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_26);

    #[inline]
    pub unsafe fn encode_atomic_width(value: AtomicWidth) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_26
    }

    #[inline]
    pub unsafe fn decode_atomic_width(value: u32) -> AtomicWidth {
        AtomicWidth::atomic_width(((value & Self::MASK_ATOMIC_WIDTH) >> BIT_FIELD_SHIFT_26) as i32)
    }
}

impl BitFieldCallFeedbackRelation {
    pub const MASK_CALL_FEEDBACK_RELATION: u32 =
        (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_26);

    #[inline]
    pub unsafe fn encode_call_feedback_relation(value: CallFeedbackRelation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_26
    }

    #[inline]
    pub unsafe fn decode_call_feedback_relation(value: u32) -> CallFeedbackRelation {
        CallFeedbackRelation::call_feedback_relation(
            ((value & Self::MASK_CALL_FEEDBACK_RELATION) >> BIT_FIELD_SHIFT_26) as i32,
        )
    }
}

impl BitFieldFlagsCondition {
    pub const MASK_FLAGS_CONDITION: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_18);

    #[inline]
    pub unsafe fn encode_flags_condition(value: FlagsCondition) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_18
    }

    #[inline]
    pub unsafe fn decode_flags_condition(value: u32) -> FlagsCondition {
        FlagsCondition::flags_condition(((value & Self::MASK_FLAGS_CONDITION) >> BIT_FIELD_SHIFT_18) as u8)
    }
}

impl BitFieldFlagsMode {
    pub const MASK_FLAGS_MODE: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_15);

    #[inline]
    pub unsafe fn encode_flags_mode(value: FlagsMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_15
    }

    #[inline]
    pub unsafe fn decode_flags_mode(value: u32) -> FlagsMode {
        FlagsMode::flags_mode((value & Self::MASK_FLAGS_MODE) >> BIT_FIELD_SHIFT_15)
    }
}

impl BitFieldImmediateType {
    pub const MASK_IMMEDIATE_TYPE: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_immediate_type(value: ImmediateType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn decode_immediate_type(value: usize) -> ImmediateType {
        ImmediateType::immediate_type(((value & Self::MASK_IMMEDIATE_TYPE) >> BIT_FIELD_SHIFT_3) as u32)
    }
}

impl BitFieldInstructionOperandKind {
    pub const MASK_INSTRUCTION_OPERAND_KIND: usize =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_instruction_operand_kind(value: InstructionOperandKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_instruction_operand_kind(value: usize) -> InstructionOperandKind {
        InstructionOperandKind::kind(((value & Self::MASK_INSTRUCTION_OPERAND_KIND) >> BIT_FIELD_SHIFT_0) as u32)
    }
}

impl BitFieldLaneSize {
    pub const MASK_LANE_SIZE: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode_lane_size(value: LaneSize) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_23
    }

    #[inline]
    pub unsafe fn decode_lane_size(value: u32) -> LaneSize {
        LaneSize::lane_size(((value & Self::MASK_LANE_SIZE) >> BIT_FIELD_SHIFT_23) as u8)
    }
}

impl BitFieldLocationKind {
    pub const MASK_LOCATION_KIND: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_location_kind(value: LocationKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn decode_location_kind(value: usize) -> LocationKind {
        LocationKind::location_kind(((value & Self::MASK_LOCATION_KIND) >> BIT_FIELD_SHIFT_3) as u32)
    }
}

impl BitFieldMemoryAccessMode {
    pub const MASK_MEMORY_ACCESS_MODE: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_28);

    #[inline]
    pub unsafe fn encode_memory_access_mode(value: MemoryAccessMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_28
    }

    #[inline]
    pub unsafe fn decode_memory_access_mode(value: u32) -> MemoryAccessMode {
        MemoryAccessMode::memory_access_mode((value & Self::MASK_MEMORY_ACCESS_MODE) >> BIT_FIELD_SHIFT_28)
    }
}

impl BitFieldRecordWriteMode {
    pub const MASK_RECORD_WRITE_MODE: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode_record_write_mode(value: RecordWriteMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_23
    }

    #[inline]
    pub unsafe fn decode_record_write_mode(value: u32) -> RecordWriteMode {
        RecordWriteMode::record_write_mode(((value & Self::MASK_RECORD_WRITE_MODE) >> BIT_FIELD_SHIFT_23) as i32)
    }
}

impl BitFieldStackCheckKind {
    pub const MASK_STACK_CHECK_KIND: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode_stack_check_kind(value: StackCheckKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_23
    }

    #[inline]
    pub unsafe fn decode_stack_check_kind(value: u32) -> StackCheckKind {
        StackCheckKind::stack_check_kind(((value & Self::MASK_STACK_CHECK_KIND) >> BIT_FIELD_SHIFT_23) as u8)
    }
}

impl BitFieldSlotUseKind {
    pub const MASK_SLOT_USE_KIND: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_20);

    #[inline]
    pub unsafe fn encode_slot_use_kind(value: SlotUseKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_20
    }

    #[inline]
    pub unsafe fn decode_slot_use_kind(value: u32) -> SlotUseKind {
        SlotUseKind::slot_use_kind((value & Self::MASK_SLOT_USE_KIND) >> BIT_FIELD_SHIFT_20)
    }
}

impl BitFieldSpillType {
    pub const MASK_SPILL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_24);

    #[inline]
    pub unsafe fn encode_spill_type(value: SpillType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_24
    }

    #[inline]
    pub unsafe fn decode_spill_type(value: u32) -> SpillType {
        SpillType::spill_type(((value & Self::MASK_SPILL_TYPE) >> BIT_FIELD_SHIFT_24) as u8)
    }
}

impl BitFieldExtendedPolicy {
    pub const MASK_EXTENDED_POLICY: usize = (1 << BIT_FIELD_SHIFT_36 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_36);

    #[inline]
    pub unsafe fn encode_extended_policy(value: ExtendedPolicy) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_36
    }

    #[inline]
    pub unsafe fn decode_extended_policy(value: usize) -> ExtendedPolicy {
        ExtendedPolicy::extended_policy(((value & Self::MASK_EXTENDED_POLICY) >> BIT_FIELD_SHIFT_36) as u32)
    }
}

impl BitFieldUsePositionHintType {
    pub const MASK_USE_POSITION_HINT_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode_use_position_hint_type(value: UsePositionHintType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_2
    }

    #[inline]
    pub unsafe fn decode_use_position_hint_type(value: u32) -> UsePositionHintType {
        UsePositionHintType::use_position_hint_type(
            ((value & Self::MASK_USE_POSITION_HINT_TYPE) >> BIT_FIELD_SHIFT_2) as u8,
        )
    }
}

impl BitFieldUsePositionType {
    pub const MASK_USE_POSITION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_use_position_type(value: UsePositionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_use_position_type(value: u32) -> UsePositionType {
        UsePositionType::use_position_type(((value & Self::MASK_USE_POSITION_TYPE) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldVectorLength {
    pub const MASK_VECTOR_LENGTH: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_25);

    #[inline]
    pub unsafe fn encode_vector_length(value: VectorLength) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_25
    }

    #[inline]
    pub unsafe fn decode_vector_length(value: u32) -> VectorLength {
        VectorLength::vector_length(((value & Self::MASK_VECTOR_LENGTH) >> BIT_FIELD_SHIFT_25) as u8)
    }
}

impl BitFieldAssertCondition {
    pub const MASK_ASSERT_CONDITION: usize = 0xf000000000000000;

    #[inline]
    pub unsafe fn encode_assert_condition(value: AssertCondition) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_60
    }

    #[inline]
    pub unsafe fn decode_assert_condition(value: usize) -> AssertCondition {
        AssertCondition::assert_condition(((value & Self::MASK_ASSERT_CONDITION) >> BIT_FIELD_SHIFT_60) as i32)
    }
}

impl BitFieldBuiltinStringPrototypeCharCodeOrCodePointAtMode {
    pub const MASK_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_builtin_string_prototype_char_code_or_code_point_at_mode(
        value: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    ) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_builtin_string_prototype_char_code_or_code_point_at_mode(
        value: usize,
    ) -> BuiltinStringPrototypeCharCodeOrCodePointAtMode {
        BuiltinStringPrototypeCharCodeOrCodePointAtMode::mode(
            ((value & Self::MASK_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT_MODE) >> BIT_FIELD_SHIFT_53)
                as u32,
        )
    }
}

impl BitFieldCallKnownApiFunctionMode {
    pub const MASK_CALL_KNOWN_API_FUNCTION_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_call_known_api_function_mode(value: CallKnownApiFunctionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_call_known_api_function_mode(value: usize) -> CallKnownApiFunctionMode {
        CallKnownApiFunctionMode::mode(((value & Self::MASK_CALL_KNOWN_API_FUNCTION_MODE) >> BIT_FIELD_SHIFT_53) as u32)
    }
}

impl BitFieldCheckType {
    pub const MASK_CHECK_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_check_type(value: CheckType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_check_type(value: usize) -> CheckType {
        CheckType::check_type(((value & Self::MASK_CHECK_TYPE) >> BIT_FIELD_SHIFT_53) as i32)
    }
}

impl BitFieldLoadType {
    pub const MASK_LOAD_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_load_type(value: LoadType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_load_type(value: usize) -> LoadType {
        LoadType::load_type(((value & Self::MASK_LOAD_TYPE) >> BIT_FIELD_SHIFT_53) as i32)
    }
}

impl BitFieldBasicBlockType {
    pub const MASK_BASIC_BLOCK_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_basic_block_type(value: BasicBlockType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_basic_block_type(value: u32) -> BasicBlockType {
        BasicBlockType::basic_block_type(((value & Self::MASK_BASIC_BLOCK_TYPE) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldNumberConversionMode {
    pub const MASK_NUMBER_CONVERSION_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_number_conversion_mode(value: NumberConversionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_number_conversion_mode(value: usize) -> NumberConversionMode {
        NumberConversionMode::number_conversion_mode(
            ((value & Self::MASK_NUMBER_CONVERSION_MODE) >> BIT_FIELD_SHIFT_53) as i32,
        )
    }
}

impl BitFieldOpProperties {
    pub const MASK_OP_PROPERTIES: usize = (1 << BIT_FIELD_SHIFT_32 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_32);

    #[inline]
    pub unsafe fn encode_op_properties(value: OpProperties) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value).to_u32() as usize) << BIT_FIELD_SHIFT_32
    }

    #[inline]
    pub unsafe fn decode_op_properties(value: usize) -> OpProperties {
        OpProperties::new(((value & Self::MASK_OP_PROPERTIES) >> BIT_FIELD_SHIFT_32) as u32)
    }
}

impl BitFieldAttachedDeoptInfo {
    pub const MASK_ATTACHED_DEOPT_INFO: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn decode_attached_deopt_info(value: u32) -> AttachedDeoptInfo {
        AttachedDeoptInfo::attached_deopt_info(((value & Self::MASK_ATTACHED_DEOPT_INFO) >> BIT_FIELD_SHIFT_1) as i32)
    }
}

impl BitFieldOpcode {
    pub const MASK_OPCODE: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_opcode(value: Opcode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_opcode(value: usize) -> Opcode {
        Opcode::opcode(((value & Self::MASK_OPCODE) >> BIT_FIELD_SHIFT_0) as u16)
    }
}

impl BitFieldStoreMapKind {
    pub const MASK_STORE_MAP_KIND: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_store_map_kind(value: StoreMapKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_store_map_kind(value: usize) -> StoreMapKind {
        StoreMapKind::kind(((value & Self::MASK_STORE_MAP_KIND) >> BIT_FIELD_SHIFT_53) as i32)
    }
}

impl BitFieldThrowFunction {
    pub const MASK_THROW_FUNCTION: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_throw_function(value: ThrowFunction) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_throw_function(value: usize) -> ThrowFunction {
        ThrowFunction::function(((value & Self::MASK_THROW_FUNCTION) >> BIT_FIELD_SHIFT_53) as u8)
    }
}

impl BitFieldConversionMode {
    pub const MASK_CONVERSION_MODE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode_conversion_mode(value: ConversionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_53
    }

    #[inline]
    pub unsafe fn decode_conversion_mode(value: usize) -> ConversionMode {
        ConversionMode::conversion_mode(((value & Self::MASK_CONVERSION_MODE) >> BIT_FIELD_SHIFT_53) as u32)
    }
}

impl BitFieldValueRepresentation {
    pub const MASK_VALUE_REPRESENTATION: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_9);

    #[inline]
    pub unsafe fn encode_value_representation(value: ValueRepresentation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_9
    }

    #[inline]
    pub unsafe fn decode_value_representation(value: u32) -> ValueRepresentation {
        ValueRepresentation::value_representation(
            ((value & Self::MASK_VALUE_REPRESENTATION) >> BIT_FIELD_SHIFT_9) as u8,
        )
    }
}

impl BitFieldLookaroundType {
    pub const MASK_LOOKAROUND_TYPE: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode_lookaround_type(value: LookaroundType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_1
    }

    #[inline]
    pub unsafe fn update_lookaround_type(previous: u32, value: LookaroundType) -> u32 {
        (previous & !Self::MASK_LOOKAROUND_TYPE) | Self::encode_lookaround_type(value)
    }

    #[inline]
    pub unsafe fn decode_lookaround_type(value: u32) -> LookaroundType {
        LookaroundType::type_((value & Self::MASK_LOOKAROUND_TYPE) >> BIT_FIELD_SHIFT_1)
    }
}

impl BitFieldParkedGrant {
    pub const MASK_PARKED_GRANT: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_parked_grant(value: ParkedGrant) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn decode_parked_grant(value: u32) -> ParkedGrant {
        ParkedGrant::parked_grant(((value & Self::MASK_PARKED_GRANT) >> BIT_FIELD_SHIFT_3) as u8)
    }
}

impl BitFieldTriBool {
    pub const MASK_TRI_BOOL: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_tri_bool(value: TriBool) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_tri_bool(value: u32) -> TriBool {
        TriBool::tri_bool((value & Self::MASK_TRI_BOOL) >> BIT_FIELD_SHIFT_0)
    }
}

impl BitFieldConstantExpressionKind {
    pub const MASK_CONSTANT_EXPRESSION_KIND: usize =
        (1 << BIT_FIELD_SHIFT_60 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_60);

    #[inline]
    pub unsafe fn encode_constant_expression_kind(value: ConstantExpressionKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << BIT_FIELD_SHIFT_60
    }

    #[inline]
    pub unsafe fn decode_constant_expression_kind(value: usize) -> ConstantExpressionKind {
        ConstantExpressionKind::kind(((value & Self::MASK_CONSTANT_EXPRESSION_KIND) >> BIT_FIELD_SHIFT_60) as i32)
    }
}

impl BitFieldExactness {
    pub const MASK_EXACTNESS: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode_exactness(value: Exactness) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_3
    }

    #[inline]
    pub unsafe fn update_exactness(previous: u32, value: Exactness) -> u32 {
        (previous & !Self::MASK_EXACTNESS) | Self::encode_exactness(value)
    }

    #[inline]
    pub unsafe fn decode_exactness(value: u32) -> Exactness {
        Exactness::exactness(((value & Self::MASK_EXACTNESS) != 0) as u8)
    }
}

impl BitFieldExecutionTier0 {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0)) as u8;
}

impl BitFieldExecutionTier2 {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2)) as u8;
}

impl BitFieldExecutionTier3 {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3)) as u8;
}

impl BitFieldExecutionTier4 {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4)) as u8;
}

impl BitFieldForDebugging {
    pub const MASK_FOR_DEBUGGING: u8 =
        ((1i32 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_5)) as u8;

    #[inline]
    pub unsafe fn encode_for_debugging(value: ForDebugging) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_5) as u8
    }

    #[inline]
    pub unsafe fn decode_for_debugging(value: u8) -> ForDebugging {
        ForDebugging::for_debugging(((value & Self::MASK_FOR_DEBUGGING) as i32 >> BIT_FIELD_SHIFT_5) as i8)
    }
}

impl BitFieldNullability {
    pub const MASK_NULLABILITY: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode_nullability(value: Nullability) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_2
    }

    #[inline]
    pub unsafe fn update_nullability(previous: u32, value: Nullability) -> u32 {
        (previous & !Self::MASK_NULLABILITY) | Self::encode_nullability(value)
    }

    #[inline]
    pub unsafe fn decode_nullability(value: u32) -> Nullability {
        Nullability::nullability(((value & Self::MASK_NULLABILITY) != 0) as u8)
    }
}

impl BitFieldPromise {
    pub const MASK_PROMISE: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode_promise(value: Promise) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_1
    }

    #[inline]
    pub unsafe fn decode_promise(value: u32) -> Promise {
        Promise::promise(((value & Self::MASK_PROMISE) >> BIT_FIELD_SHIFT_1) as i32)
    }
}

impl BitFieldRefTypeKind {
    pub const MASK_REF_TYPE_KIND: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode_ref_type_kind(value: RefTypeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_6
    }

    #[inline]
    pub unsafe fn decode_ref_type_kind(value: u32) -> RefTypeKind {
        RefTypeKind::ref_type_kind(((value & Self::MASK_REF_TYPE_KIND) >> BIT_FIELD_SHIFT_6) as u8)
    }
}

impl BitFieldSuspend {
    pub const MASK_SUSPEND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_suspend(value: Suspend) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn update_suspend(previous: u32, value: Suspend) -> u32 {
        (previous & !Self::MASK_SUSPEND) | Self::encode_suspend(value)
    }

    #[inline]
    pub unsafe fn decode_suspend(value: u32) -> Suspend {
        Suspend::suspend(((value & Self::MASK_SUSPEND) >> BIT_FIELD_SHIFT_0) as i32)
    }
}

impl BitFieldTypeKind {
    pub const MASK_TYPE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode_type_kind(value: TypeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }

    #[inline]
    pub unsafe fn decode_type_kind(value: u32) -> TypeKind {
        TypeKind::type_kind(((value & Self::MASK_TYPE_KIND) >> BIT_FIELD_SHIFT_0) as u8)
    }
}

impl BitFieldWasmCodeKind {
    pub const MASK_WASM_CODE_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode_wasm_code_kind(value: WasmCodeKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_wasm_code_kind(value: u8) -> WasmCodeKind {
        WasmCodeKind::kind(((value & Self::MASK_WASM_CODE_KIND) as i32 >> BIT_FIELD_SHIFT_0) as u32)
    }
}

impl BitFieldU32_17 {
    pub const LAST_USED_BIT: i32 = BIT_FIELD_SHIFT_17 + BIT_FIELD_SIZE_10 - 1;

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldI32_29 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_3_29 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldI32_4_28 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_3_2 {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_0_8 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_1_31 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_31;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_2_30 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_20 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_3_3_2 {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_30_2 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_4 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_6_10 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldU32_6_11_2 {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitFieldU32_8_24 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize30 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitFieldUsize24 {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn is_valid_i32<const N: u32>(value: i32) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode_i32<const N: u32, const M: i32>(value: i32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_i32::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32) << M
    }

    #[inline]
    pub unsafe fn update_u32_i32<const N: u32, const M: u32, const K: i32>(previous: u32, value: i32) -> u32 {
        (previous & !N) | Self::encode_i32::<M, K>(value)
    }

    #[inline]
    pub unsafe fn decode_u32<const N: u32, const M: i32>(value: u32) -> i32 { ((value & N) >> M) as i32 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid_i32_2<const N: usize>(value: i32) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode_i32_2<const N: usize, const M: i32>(value: i32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_i32_2::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize) << M
    }

    #[inline]
    pub unsafe fn decode_usize_2<const N: usize, const M: i32>(value: usize) -> i32 { ((value & N) >> M) as i32 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid_u8<const N: usize>(value: u8) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode_u8<const N: usize, const M: i32>(value: u8) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u8::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize) << M
    }

    #[inline]
    pub unsafe fn decode_usize_3<const N: usize, const M: i32>(value: usize) -> u8 { ((value & N) >> M) as u8 }
}

impl<const SHIFT: i32> BitField<u8, SHIFT, 6> {
    #[inline]
    pub unsafe fn is_valid_u8_2<const N: u32>(value: u8) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode_u8_2<const N: u32, const M: i32>(value: u8) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u8_2::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32) << M
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn is_valid<const N: u32>(value: u32) -> bool { (Self::to_value(value) & !N) == 0 }

    #[inline]
    pub unsafe fn encode_u32<const N: u32, const M: i32>(value: u32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        Self::to_value(value) << M
    }

    #[inline]
    pub unsafe fn update_u32_u32<const N: u32, const M: u32, const K: i32>(previous: u32, value: u32) -> u32 {
        (previous & !N) | Self::encode_u32::<M, K>(value)
    }

    #[inline]
    pub unsafe fn decode_u32_3<const N: u32, const M: i32>(value: u32) -> u32 { (value & N) >> M }
}

impl<const SIZE: i32> BitField<u32, 0, SIZE, u8> {
    #[inline]
    pub unsafe fn is_valid_u32<const N: u8>(value: u32) -> bool {
        (Self::to_value(value) as u8 as i32 & !(N as i32)) == 0
    }

    #[inline]
    pub unsafe fn encode_u32_2<const N: u8>(value: u32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u32::<N>(value), c"is_valid(value)");
        ((Self::to_value(value) as u8 as i32) << BIT_FIELD_SHIFT_0) as u8
    }

    #[inline]
    pub unsafe fn decode_u8_2<const N: u8>(value: u8) -> u32 { ((value & N) as i32 >> BIT_FIELD_SHIFT_0) as u32 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid_u32_2<const N: usize>(value: u32) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode_u32_3<const N: usize, const M: i32>(value: u32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_u32_2::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize) << M
    }

    #[inline]
    pub unsafe fn encode_2<const N: i32>(value: u32) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << N
    }

    #[inline]
    pub unsafe fn decode_usize_4<const N: usize, const M: i32>(value: usize) -> u32 { ((value & N) >> M) as u32 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn is_valid_usize<const N: u32>(value: usize) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode_usize<const N: u32, const M: i32>(value: usize) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid_usize::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32) << M
    }

    #[inline]
    pub unsafe fn decode_u32_4<const N: u32, const M: i32>(value: u32) -> usize { ((value & N) >> M) as usize }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid_usize_2<const N: usize>(value: usize) -> bool { (Self::to_value(value) & !N) == 0 }

    #[inline]
    pub unsafe fn decode_usize_5<const N: usize, const M: i32>(value: usize) -> usize { (value & N) >> M }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u8> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: bool) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << N) as u8
    }

    #[inline]
    pub unsafe fn decode_u8<const N: u8>(value: u8) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode_bool<const N: i32>(value: bool) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode<const N: u32>(value: u32) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, usize> {
    #[inline]
    pub unsafe fn encode_bool_2<const N: i32>(value: bool) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << N
    }

    #[inline]
    pub unsafe fn decode_usize<const N: usize>(value: usize) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u16> {
    #[inline]
    pub unsafe fn encode_bool_3<const N: i32>(value: bool) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << N) as u16
    }

    #[inline]
    pub unsafe fn decode_u16<const N: u16>(value: u16) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u16, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode_3<const N: i32>(value: u16) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_5<const N: u32, const M: i32>(value: u32) -> u16 { ((value & N) >> M) as u16 }
}

impl<const SHIFT: i32> BitField<SideEffectType, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode_side_effect_type<const N: i32>(value: SideEffectType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_6<const N: u32, const M: i32>(value: u32) -> SideEffectType {
        SideEffectType::side_effect_type(((value & N) >> M) as i32)
    }
}

impl BitFieldConvertReceiverMode {
    #[inline]
    pub unsafe fn encode_convert_receiver_mode(value: ConvertReceiverMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_30
    }

    #[inline]
    pub unsafe fn decode_convert_receiver_mode(value: u32) -> ConvertReceiverMode {
        ConvertReceiverMode::convert_receiver_mode((value & BIT_FIELD_MASK_30) >> BIT_FIELD_SHIFT_30)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<ElementsKind, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode_elements_kind<const N: i32>(value: ElementsKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn update_u32_elements_kind<const N: u32, const M: i32>(previous: u32, value: ElementsKind) -> u32 {
        (previous & !N) | Self::encode_elements_kind::<M>(value)
    }

    #[inline]
    pub unsafe fn decode_u32_8<const N: u32, const M: i32>(value: u32) -> ElementsKind {
        ElementsKind::elements_kind(((value & N) >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<FunctionKind, SHIFT, 5> {
    #[inline]
    pub unsafe fn encode_function_kind<const N: i32>(value: FunctionKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_9<const N: u32, const M: i32>(value: u32) -> FunctionKind {
        FunctionKind::function_kind(((value & N) >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<DateTimeStyle, SHIFT, 3> {
    #[inline]
    pub unsafe fn encode_date_time_style<const N: i32>(value: DateTimeStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_10<const N: u32, const M: i32>(value: u32) -> DateTimeStyle {
        DateTimeStyle::date_time_style(((value & N) >> M) as i32)
    }
}

impl<const SHIFT: i32> BitField<JSDurationFormatDisplay, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode_js_duration_format_display<const N: i32>(value: JSDurationFormatDisplay) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn update_u32_js_duration_format_display<const N: u32, const M: i32>(
        previous: u32,
        value: JSDurationFormatDisplay,
    ) -> u32 {
        (previous & !N) | Self::encode_js_duration_format_display::<M>(value)
    }

    #[inline]
    pub unsafe fn decode_u32_11<const N: u32, const M: i32>(value: u32) -> JSDurationFormatDisplay {
        JSDurationFormatDisplay::display(((value & N) >> M) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<FieldStyle, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode_field_style<const N: i32>(value: FieldStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn update_u32_field_style<const N: u32, const M: i32>(previous: u32, value: FieldStyle) -> u32 {
        (previous & !N) | Self::encode_field_style::<M>(value)
    }

    #[inline]
    pub unsafe fn decode_u32_12<const N: u32, const M: i32>(value: u32) -> FieldStyle {
        FieldStyle::field_style(((value & N) >> M) as i32)
    }
}

impl BitFieldJsonContinuationType {
    #[inline]
    pub unsafe fn encode_json_continuation_type(value: JsonContinuationType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_0
    }
}

impl<const SHIFT: i32> BitField<LanguageMode, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode_language_mode<const N: i32>(value: LanguageMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn update_u32_language_mode<const N: u32, const M: i32>(previous: u32, value: LanguageMode) -> u32 {
        (previous & !N) | Self::encode_language_mode::<M>(value)
    }

    #[inline]
    pub unsafe fn decode_u32_13<const N: u32>(value: u32) -> LanguageMode {
        LanguageMode::language_mode(((value & N) != 0) as u8)
    }
}

impl<const SHIFT: i32> BitField<MaybeAssignedFlag, SHIFT, 1, usize> {
    #[inline]
    pub unsafe fn encode_maybe_assigned_flag<const N: i32>(value: MaybeAssignedFlag) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as usize) << N
    }

    #[inline]
    pub unsafe fn decode_usize_6<const N: usize, const M: i32>(value: usize) -> MaybeAssignedFlag {
        MaybeAssignedFlag::maybe_assigned_flag(((value & N) >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<PropertyAttributes, SHIFT, 3, u32> {
    #[inline]
    pub unsafe fn encode_property_attributes<const N: i32>(value: PropertyAttributes) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        Self::to_value(value) << N
    }

    #[inline]
    pub unsafe fn update_u32_property_attributes<const N: u32, const M: i32>(
        previous: u32,
        value: PropertyAttributes,
    ) -> u32 {
        (previous & !N) | Self::encode_property_attributes::<M>(value)
    }
}

impl BitFieldRepresentationKind {
    #[inline]
    pub unsafe fn encode_representation_kind(value: RepresentationKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_17
    }
}

impl BitFieldSlotType {
    #[inline]
    pub unsafe fn encode_slot_type(value: SlotType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << BIT_FIELD_SHIFT_29
    }

    #[inline]
    pub unsafe fn decode_slot_type(value: u32) -> SlotType {
        SlotType::slot_type(((value & BIT_FIELD_MASK_29) >> BIT_FIELD_SHIFT_29) as u8)
    }
}

impl<const SHIFT: i32> BitField<SpeculationMode, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode_speculation_mode<const N: i32>(value: SpeculationMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_14<const N: u32, const M: i32>(value: u32) -> SpeculationMode {
        SpeculationMode::speculation_mode(((value & N) >> M) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<TokenValue, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode_token_value<const N: i32>(value: TokenValue) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_15<const N: u32, const M: i32>(value: u32) -> TokenValue {
        TokenValue::value(((value & N) >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<VariableAllocationInfo, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode_variable_allocation_info<const N: i32>(value: VariableAllocationInfo) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::to_value(value) as u32) << N
    }

    #[inline]
    pub unsafe fn decode_u32_16<const N: u32, const M: i32>(value: u32) -> VariableAllocationInfo {
        VariableAllocationInfo::variable_allocation_info(((value & N) >> M) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<VariableLocation, SHIFT, SIZE, u16> {
    #[inline]
    pub unsafe fn encode_variable_location<const N: i32>(value: VariableLocation) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << N) as u16
    }

    #[inline]
    pub unsafe fn decode_u16_2<const N: u16, const M: i32>(value: u16) -> VariableLocation {
        VariableLocation::variable_location(((value & N) as i32 >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<VariableMode, SHIFT, 4, u16> {
    #[inline]
    pub unsafe fn encode_variable_mode<const N: i32>(value: VariableMode) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as i32) << N) as u16
    }

    #[inline]
    pub unsafe fn decode_u16_3<const N: u16, const M: i32>(value: u16) -> VariableMode {
        VariableMode::variable_mode(((value & N) as i32 >> M) as u8)
    }
}

impl<const SHIFT: i32> BitField<ExecutionTier, SHIFT, 2, u8> {
    #[inline]
    pub unsafe fn encode_execution_tier<const N: i32>(value: ExecutionTier) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        ((Self::to_value(value) as u8 as i32) << N) as u8
    }

    #[inline]
    pub unsafe fn decode_u8_3<const N: u8, const M: i32>(value: u8) -> ExecutionTier {
        ExecutionTier::execution_tier(((value & N) as i32 >> M) as i8)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn update_usize<const N: usize, const M: usize, const K: i32>(previous: usize, value: T) -> usize
    where
        Self: Encode_2<T, M, K>,
    {
        (previous & !N) | <Self as Encode_2<T, M, K>>::encode(value)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE, u8> {
    #[inline]
    pub unsafe fn update_u8<const N: u8, const M: i32, const K: u8>(previous: u8, value: T) -> u8
    where
        Self: Encode_3<T, M, K>,
    {
        (previous & !N) | <Self as Encode_3<T, M, K>>::encode(value)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn update<const N: u32, const M: i32, const K: u32>(previous: u32, value: T) -> u32
    where
        Self: Encode<T, M, K>,
    {
        (previous & !N) | <Self as Encode<T, M, K>>::encode(value)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE, u16> {
    #[inline]
    pub unsafe fn update_u16<const N: u16, const M: i32>(previous: u16, value: T) -> u16
    where
        Self: Encode_4<T, M>,
    {
        (previous & !N) | <Self as Encode_4<T, M>>::encode(value)
    }
}

impl<const SHIFT: i32> BitField<InstanceType, SHIFT, 12> {
    #[inline]
    pub unsafe fn update_u32_instance_type<const N: u32, const M: i32>(previous: u32, value: InstanceType) -> u32 {
        (previous & !N) | Self::encode_3::<M>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn decode_u32_2<const N: u32, const M: i32>(value: u32) -> u8 { ((value & N) >> M) as u8 }
}

pub trait KSize: Sized {
    unsafe fn value() -> &'static rt::Const<i32>;
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldBool6U32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_BOOL_STATIC }
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldU32_7_16 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_U32_STATIC }
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldInitializationFlag4 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_INITIALIZATION_FLAG_STATIC }
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldIsStaticFlag23 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_IS_STATIC_FLAG_STATIC }
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldMaybeAssignedFlag5 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_MAYBE_ASSIGNED_FLAG_STATIC }
}

#[cfg(feature = "debug_helper")]
impl KSize for BitFieldVariableMode0U32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &SIZE_VARIABLE_MODE_STATIC }
}

pub trait Encode_2<T, const N: usize, const M: i32>: Sized {
    unsafe fn encode(value: T) -> usize;
}

pub trait Encode_3<T, const N: i32, const M: u8>: Sized {
    unsafe fn encode(value: T) -> u8;
}

pub trait Encode<T, const N: i32, const M: u32>: Sized {
    unsafe fn encode(value: T) -> u32;
}

pub trait Encode_4<T, const N: i32>: Sized {
    unsafe fn encode(value: T) -> u16;
}

impl Encode_2<Operation, 0, 0> for BitFieldOperation {
    #[inline(always)]
    unsafe fn encode(value: Operation) -> usize { BitFieldOperation::encode_operation(value) }
}

impl<const SHIFT: i32, const N: i32> Encode_3<bool, N, 0> for BitField<bool, SHIFT, 1, u8> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u8 { BitField::<bool, SHIFT, 1, u8>::encode::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<bool, N, 0> for BitField<bool, SHIFT, 1> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u32 { <BitField<bool, SHIFT, 1>>::encode_bool::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> Encode_2<bool, 0, N> for BitField<bool, SHIFT, 1, usize> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> usize { BitField::<bool, SHIFT, 1, usize>::encode_bool_2::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> Encode_4<bool, N> for BitField<bool, SHIFT, 1, u16> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u16 { BitField::<bool, SHIFT, 1, u16>::encode_bool_3::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> Encode_2<i32, N, M>
    for BitField<i32, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: i32) -> usize { BitField::<i32, SHIFT, SIZE, usize>::encode_i32_2::<N, M>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> Encode_2<u8, N, M>
    for BitField<u8, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: u8) -> usize { BitField::<u8, SHIFT, SIZE, usize>::encode_u8::<N, M>(value) }
}

impl Encode_4<u8, 0> for BitFieldU8_0_8 {
    #[inline(always)]
    unsafe fn encode(value: u8) -> u16 { BitFieldU8_0_8::encode_u8_0(value) }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Encode<u8, M, N> for BitField<u8, SHIFT, 6> {
    #[inline(always)]
    unsafe fn encode(value: u8) -> u32 { <BitField<u8, SHIFT, 6>>::encode_u8_2::<N, M>(value) }
}

impl Encode_3<u8, 0, 0> for BitFieldU8_3 {
    #[inline(always)]
    unsafe fn encode(value: u8) -> u8 { BitFieldU8_3::encode_u8_3(value) }
}

impl<const SIZE: i32, const N: u8> Encode_3<u32, 0, N> for BitField<u32, 0, SIZE, u8> {
    #[inline(always)]
    unsafe fn encode(value: u32) -> u8 { BitField::<u32, 0, SIZE, u8>::encode_u32_2::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> Encode_2<u32, N, M>
    for BitField<u32, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: u32) -> usize { BitField::<u32, SHIFT, SIZE, usize>::encode_u32_3::<N, M>(value) }
}

impl Encode_2<usize, 0, 0> for BitFieldUsize48 {
    #[inline(always)]
    unsafe fn encode(value: usize) -> usize { BitFieldUsize48::encode_usize_0(value) }
}

impl Encode_2<usize, 0, 0> for BitFieldUsize16_16 {
    #[inline(always)]
    unsafe fn encode(value: usize) -> usize { BitFieldUsize16_16::encode_usize_16(value) }
}

impl Encode<ModuleImportPhase, 0, 0> for BitFieldModuleImportPhase {
    #[inline(always)]
    unsafe fn encode(value: ModuleImportPhase) -> u32 { BitFieldModuleImportPhase::encode_module_import_phase(value) }
}

impl Encode<PromiseState, 0, 0> for BitFieldPromiseState {
    #[inline(always)]
    unsafe fn encode(value: PromiseState) -> u32 { BitFieldPromiseState::encode_promise_state(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<SideEffectType, N, 0> for BitField<SideEffectType, SHIFT, 2> {
    #[inline(always)]
    unsafe fn encode(value: SideEffectType) -> u32 {
        <BitField<SideEffectType, SHIFT, 2>>::encode_side_effect_type::<N>(value)
    }
}

impl<T: Copy, const SHIFT: i32, const N: i32> Encode<StrongAlias<T, bool>, N, 0>
    for BitField<StrongAlias<T, bool>, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn encode(value: StrongAlias<T, bool>) -> u32 {
        <BitField<StrongAlias<T, bool>, SHIFT, 1>>::encode_4::<N>(value)
    }
}

impl Encode_2<AllocationType, 0, 0> for BitFieldAllocationType {
    #[inline(always)]
    unsafe fn encode(value: AllocationType) -> usize { BitFieldAllocationType::encode_allocation_type(value) }
}

impl Encode<BailoutReason, 0, 0> for BitFieldBailoutReason {
    #[inline(always)]
    unsafe fn encode(value: BailoutReason) -> u32 { BitFieldBailoutReason::encode_bailout_reason(value) }
}

impl Encode<Builtin, 0, 0> for BitFieldBuiltin {
    #[inline(always)]
    unsafe fn encode(value: Builtin) -> u32 { BitFieldBuiltin::encode_builtin(value) }
}

impl Encode_3<CachedTieringDecision, 0, 0> for BitFieldCachedTieringDecision {
    #[inline(always)]
    unsafe fn encode(value: CachedTieringDecision) -> u8 {
        BitFieldCachedTieringDecision::encode_cached_tiering_decision(value)
    }
}

impl Encode<FastIterableState, 0, 0> for BitFieldFastIterableState {
    #[inline(always)]
    unsafe fn encode(value: FastIterableState) -> u32 { BitFieldFastIterableState::encode_fast_iterable_state(value) }
}

impl Encode_3<ElementsKind, 0, 0> for BitFieldElementsKind2 {
    #[inline(always)]
    unsafe fn encode(value: ElementsKind) -> u8 { BitFieldElementsKind2::encode_elements_kind_2(value) }
}

impl Encode_3<ExtendedMapKind, 0, 0> for BitFieldExtendedMapKind {
    #[inline(always)]
    unsafe fn encode(value: ExtendedMapKind) -> u8 { BitFieldExtendedMapKind::encode_extended_map_kind(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<FunctionKind, N, 0> for BitField<FunctionKind, SHIFT, 5> {
    #[inline(always)]
    unsafe fn encode(value: FunctionKind) -> u32 {
        <BitField<FunctionKind, SHIFT, 5>>::encode_function_kind::<N>(value)
    }
}

impl Encode<FunctionSyntaxKind, 0, 0> for BitFieldFunctionSyntaxKind {
    #[inline(always)]
    unsafe fn encode(value: FunctionSyntaxKind) -> u32 {
        BitFieldFunctionSyntaxKind::encode_function_syntax_kind(value)
    }
}

impl Encode_3<GlobalHandlesNodeState, 0, 0> for BitFieldNodeState {
    #[inline(always)]
    unsafe fn encode(value: GlobalHandlesNodeState) -> u8 { BitFieldNodeState::encode_node_state(value) }
}

impl Encode_4<InitializationFlag, 0> for BitFieldInitializationFlag12 {
    #[inline(always)]
    unsafe fn encode(value: InitializationFlag) -> u16 {
        BitFieldInitializationFlag12::encode_initialization_flag(value)
    }
}

impl Encode_4<IsStaticFlag, 0> for BitFieldIsStaticFlag14 {
    #[inline(always)]
    unsafe fn encode(value: IsStaticFlag) -> u16 { BitFieldIsStaticFlag14::encode_is_static_flag(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<DateTimeStyle, N, 0> for BitField<DateTimeStyle, SHIFT, 3> {
    #[inline(always)]
    unsafe fn encode(value: DateTimeStyle) -> u32 {
        <BitField<DateTimeStyle, SHIFT, 3>>::encode_date_time_style::<N>(value)
    }
}

impl Encode<HourCycle, 0, 0> for BitFieldHourCycle {
    #[inline(always)]
    unsafe fn encode(value: HourCycle) -> u32 { BitFieldHourCycle::encode_hour_cycle(value) }
}

impl Encode<JSDisplayNamesStyle, 0, 0> for BitFieldJSDisplayNamesStyle {
    #[inline(always)]
    unsafe fn encode(value: JSDisplayNamesStyle) -> u32 {
        BitFieldJSDisplayNamesStyle::encode_js_display_names_style(value)
    }
}

impl Encode<JSDurationFormatSeparator, 0, 0> for BitFieldJSDurationFormatSeparator {
    #[inline(always)]
    unsafe fn encode(value: JSDurationFormatSeparator) -> u32 {
        BitFieldJSDurationFormatSeparator::encode_js_duration_format_separator(value)
    }
}

impl Encode<JSDurationFormatStyle, 0, 0> for BitFieldJSDurationFormatStyle {
    #[inline(always)]
    unsafe fn encode(value: JSDurationFormatStyle) -> u32 {
        BitFieldJSDurationFormatStyle::encode_js_duration_format_style(value)
    }
}

impl Encode<JSListFormatStyle, 0, 0> for BitFieldJSListFormatStyle {
    #[inline(always)]
    unsafe fn encode(value: JSListFormatStyle) -> u32 { BitFieldJSListFormatStyle::encode_js_list_format_style(value) }
}

impl Encode<JSListFormatType, 0, 0> for BitFieldJSListFormatType {
    #[inline(always)]
    unsafe fn encode(value: JSListFormatType) -> u32 { BitFieldJSListFormatType::encode_js_list_format_type(value) }
}

impl Encode<JSSegmenterGranularity, 0, 0> for BitFieldJSSegmenterGranularity {
    #[inline(always)]
    unsafe fn encode(value: JSSegmenterGranularity) -> u32 {
        BitFieldJSSegmenterGranularity::encode_js_segmenter_granularity(value)
    }
}

impl Encode<JsonContinuationType, 0, 0> for BitFieldJsonContinuationType {
    #[inline(always)]
    unsafe fn encode(value: JsonContinuationType) -> u32 {
        BitFieldJsonContinuationType::encode_json_continuation_type(value)
    }
}

impl Encode<LiteralType, 0, 0> for BitFieldLiteralType {
    #[inline(always)]
    unsafe fn encode(value: LiteralType) -> u32 { BitFieldLiteralType::encode_literal_type(value) }
}

impl Encode<DepthKind, 0, 0> for BitFieldDepthKind {
    #[inline(always)]
    unsafe fn encode(value: DepthKind) -> u32 { BitFieldDepthKind::encode_depth_kind(value) }
}

impl Encode<CodeTag, 0, 0> for BitFieldCodeTag {
    #[inline(always)]
    unsafe fn encode(value: CodeTag) -> u32 { BitFieldCodeTag::encode_code_tag(value) }
}

impl Encode_2<MachineRepresentation, 0, 0> for BitFieldMachineRepresentation4 {
    #[inline(always)]
    unsafe fn encode(value: MachineRepresentation) -> usize {
        BitFieldMachineRepresentation4::encode_machine_representation(value)
    }
}

impl Encode_4<MaybeAssignedFlag, 0> for BitFieldMaybeAssignedFlag13 {
    #[inline(always)]
    unsafe fn encode(value: MaybeAssignedFlag) -> u16 {
        BitFieldMaybeAssignedFlag13::encode_maybe_assigned_flag_13(value)
    }
}

impl Encode<PrivateSymbolKind, 0, 0> for BitFieldPrivateSymbolKind {
    #[inline(always)]
    unsafe fn encode(value: PrivateSymbolKind) -> u32 { BitFieldPrivateSymbolKind::encode_private_symbol_kind(value) }
}

impl Encode<PropertyCellType, 0, 0> for BitFieldPropertyCellType {
    #[inline(always)]
    unsafe fn encode(value: PropertyCellType) -> u32 { BitFieldPropertyCellType::encode_property_cell_type(value) }
}

impl Encode<ScopeType, 0, 0> for BitFieldScopeType {
    #[inline(always)]
    unsafe fn encode(value: ScopeType) -> u32 { BitFieldScopeType::encode_scope_type(value) }
}

impl Encode<CompilationKind, 0, 0> for BitFieldCompilationKind {
    #[inline(always)]
    unsafe fn encode(value: CompilationKind) -> u32 { BitFieldCompilationKind::encode_compilation_kind(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<SpeculationMode, N, 0> for BitField<SpeculationMode, SHIFT, 2> {
    #[inline(always)]
    unsafe fn encode(value: SpeculationMode) -> u32 {
        <BitField<SpeculationMode, SHIFT, 2>>::encode_speculation_mode::<N>(value)
    }
}

impl Encode_4<HoleCheckState, 0> for BitFieldHoleCheckState {
    #[inline(always)]
    unsafe fn encode(value: HoleCheckState) -> u16 { BitFieldHoleCheckState::encode_hole_check_state(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<VariableAllocationInfo, N, 0>
    for BitField<VariableAllocationInfo, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn encode(value: VariableAllocationInfo) -> u32 {
        <BitField<VariableAllocationInfo, SHIFT, 2>>::encode_variable_allocation_info::<N>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32, const N: i32> Encode_4<VariableLocation, N>
    for BitField<VariableLocation, SHIFT, SIZE, u16>
{
    #[inline(always)]
    unsafe fn encode(value: VariableLocation) -> u16 {
        BitField::<VariableLocation, SHIFT, SIZE, u16>::encode_variable_location::<N>(value)
    }
}

impl<const SHIFT: i32, const N: i32> Encode_4<VariableMode, N> for BitField<VariableMode, SHIFT, 4, u16> {
    #[inline(always)]
    unsafe fn encode(value: VariableMode) -> u16 {
        BitField::<VariableMode, SHIFT, 4, u16>::encode_variable_mode::<N>(value)
    }
}

impl Encode_3<WeaknessType, 0, 0> for BitFieldWeaknessType {
    #[inline(always)]
    unsafe fn encode(value: WeaknessType) -> u8 { BitFieldWeaknessType::encode_weakness_type(value) }
}

impl Encode_2<InstructionOperandKind, 0, 0> for BitFieldInstructionOperandKind {
    #[inline(always)]
    unsafe fn encode(value: InstructionOperandKind) -> usize {
        BitFieldInstructionOperandKind::encode_instruction_operand_kind(value)
    }
}

impl Encode<SlotUseKind, 0, 0> for BitFieldSlotUseKind {
    #[inline(always)]
    unsafe fn encode(value: SlotUseKind) -> u32 { BitFieldSlotUseKind::encode_slot_use_kind(value) }
}

impl Encode<SpillType, 0, 0> for BitFieldSpillType {
    #[inline(always)]
    unsafe fn encode(value: SpillType) -> u32 { BitFieldSpillType::encode_spill_type(value) }
}

impl Encode<UsePositionHintType, 0, 0> for BitFieldUsePositionHintType {
    #[inline(always)]
    unsafe fn encode(value: UsePositionHintType) -> u32 {
        BitFieldUsePositionHintType::encode_use_position_hint_type(value)
    }
}

impl Encode<UsePositionType, 0, 0> for BitFieldUsePositionType {
    #[inline(always)]
    unsafe fn encode(value: UsePositionType) -> u32 { BitFieldUsePositionType::encode_use_position_type(value) }
}

impl Encode_2<CheckType, 0, 0> for BitFieldCheckType {
    #[inline(always)]
    unsafe fn encode(value: CheckType) -> usize { BitFieldCheckType::encode_check_type(value) }
}

impl Encode<BasicBlockType, 0, 0> for BitFieldBasicBlockType {
    #[inline(always)]
    unsafe fn encode(value: BasicBlockType) -> u32 { BitFieldBasicBlockType::encode_basic_block_type(value) }
}

impl Encode_2<NumberConversionMode, 0, 0> for BitFieldNumberConversionMode {
    #[inline(always)]
    unsafe fn encode(value: NumberConversionMode) -> usize {
        BitFieldNumberConversionMode::encode_number_conversion_mode(value)
    }
}

impl Encode_2<OpProperties, 0, 0> for BitFieldOpProperties {
    #[inline(always)]
    unsafe fn encode(value: OpProperties) -> usize { BitFieldOpProperties::encode_op_properties(value) }
}

impl Encode_2<Opcode, 0, 0> for BitFieldOpcode {
    #[inline(always)]
    unsafe fn encode(value: Opcode) -> usize { BitFieldOpcode::encode_opcode(value) }
}

impl Encode_2<ThrowFunction, 0, 0> for BitFieldThrowFunction {
    #[inline(always)]
    unsafe fn encode(value: ThrowFunction) -> usize { BitFieldThrowFunction::encode_throw_function(value) }
}

impl Encode_2<ConversionMode, 0, 0> for BitFieldConversionMode {
    #[inline(always)]
    unsafe fn encode(value: ConversionMode) -> usize { BitFieldConversionMode::encode_conversion_mode(value) }
}

impl Encode<ValueRepresentation, 0, 0> for BitFieldValueRepresentation {
    #[inline(always)]
    unsafe fn encode(value: ValueRepresentation) -> u32 {
        BitFieldValueRepresentation::encode_value_representation(value)
    }
}

impl Encode<ParkedGrant, 0, 0> for BitFieldParkedGrant {
    #[inline(always)]
    unsafe fn encode(value: ParkedGrant) -> u32 { BitFieldParkedGrant::encode_parked_grant(value) }
}

impl Encode<TriBool, 0, 0> for BitFieldTriBool {
    #[inline(always)]
    unsafe fn encode(value: TriBool) -> u32 { BitFieldTriBool::encode_tri_bool(value) }
}

impl<const SHIFT: i32, const N: i32> Encode_3<ExecutionTier, N, 0> for BitField<ExecutionTier, SHIFT, 2, u8> {
    #[inline(always)]
    unsafe fn encode(value: ExecutionTier) -> u8 {
        BitField::<ExecutionTier, SHIFT, 2, u8>::encode_execution_tier::<N>(value)
    }
}

impl Encode<RefTypeKind, 0, 0> for BitFieldRefTypeKind {
    #[inline(always)]
    unsafe fn encode(value: RefTypeKind) -> u32 { BitFieldRefTypeKind::encode_ref_type_kind(value) }
}

pub trait Update<U, T, const N: u32, const M: i32, const K: u32, const L: u8, const N2: u8, const N2_2: u16>:
    Sized
{
    unsafe fn update(previous: U, value: T) -> U;
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32, const N: u8, const M: i32, const K: u8> Update<u8, T, 0, M, 0, N, K, 0>
    for BitField<T, SHIFT, SIZE, u8>
where
    Self: Encode_3<T, M, K>,
{
    #[inline(always)]
    unsafe fn update(previous: u8, value: T) -> u8 {
        BitField::<T, SHIFT, SIZE, u8>::update_u8::<N, M, K>(previous, value)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32, const K: u32>
    Update<u32, T, N, M, K, 0, 0, 0> for BitField<T, SHIFT, SIZE>
where
    Self: Encode<T, M, K>,
{
    #[inline(always)]
    unsafe fn update(previous: u32, value: T) -> u32 { <BitField<T, SHIFT, SIZE>>::update::<N, M, K>(previous, value) }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32, const N: u16, const M: i32> Update<u16, T, 0, M, 0, 0, 0, N>
    for BitField<T, SHIFT, SIZE, u16>
where
    Self: Encode_4<T, M>,
{
    #[inline(always)]
    unsafe fn update(previous: u16, value: T) -> u16 {
        BitField::<T, SHIFT, SIZE, u16>::update_u16::<N, M>(previous, value)
    }
}

pub trait Decode<U, T, const N: u32, const M: i32, const K: u8, const L: u16>: Sized {
    unsafe fn decode(value: U) -> T;
}

impl<const SHIFT: i32, const N: u8> Decode<u8, bool, 0, 0, N, 0> for BitField<bool, SHIFT, 1, u8> {
    #[inline(always)]
    unsafe fn decode(value: u8) -> bool { BitField::<bool, SHIFT, 1, u8>::decode_u8::<N>(value) }
}

impl<const SHIFT: i32, const N: u32> Decode<u32, bool, N, 0, 0, 0> for BitField<bool, SHIFT, 1> {
    #[inline(always)]
    unsafe fn decode(value: u32) -> bool { <BitField<bool, SHIFT, 1>>::decode::<N>(value) }
}

impl<const SHIFT: i32, const N: u16> Decode<u16, bool, 0, 0, 0, N> for BitField<bool, SHIFT, 1, u16> {
    #[inline(always)]
    unsafe fn decode(value: u16) -> bool { BitField::<bool, SHIFT, 1, u16>::decode_u16::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, i32, N, M, 0, 0>
    for BitField<i32, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> i32 { <BitField<i32, SHIFT, SIZE>>::decode_u32::<N, M>(value) }
}

impl Decode<u8, u8, 0, 0, 0, 0> for BitFieldU8_3 {
    #[inline(always)]
    unsafe fn decode(value: u8) -> u8 { BitFieldU8_3::decode_u8_3_2(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, u32, N, M, 0, 0>
    for BitField<u32, SHIFT, SIZE, u32>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> u32 { BitField::<u32, SHIFT, SIZE, u32>::decode_u32_3::<N, M>(value) }
}

impl<const SIZE: i32, const N: u8> Decode<u8, u32, 0, 0, N, 0> for BitField<u32, 0, SIZE, u8> {
    #[inline(always)]
    unsafe fn decode(value: u8) -> u32 { BitField::<u32, 0, SIZE, u8>::decode_u8_2::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, u16, N, M, 0, 0>
    for BitField<u16, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> u16 { <BitField<u16, SHIFT, SIZE>>::decode_u32_5::<N, M>(value) }
}

impl Decode<u32, ModuleImportPhase, 0, 0, 0, 0> for BitFieldModuleImportPhase {
    #[inline(always)]
    unsafe fn decode(value: u32) -> ModuleImportPhase { BitFieldModuleImportPhase::decode_module_import_phase(value) }
}

impl Decode<u32, PromiseState, 0, 0, 0, 0> for BitFieldPromiseState {
    #[inline(always)]
    unsafe fn decode(value: u32) -> PromiseState { BitFieldPromiseState::decode_promise_state(value) }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, SideEffectType, N, M, 0, 0>
    for BitField<SideEffectType, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> SideEffectType { <BitField<SideEffectType, SHIFT, 2>>::decode_u32_6::<N, M>(value) }
}

impl<T: Copy, const SHIFT: i32, const N: u32> Decode<u32, StrongAlias<T, bool>, N, 0, 0, 0>
    for BitField<StrongAlias<T, bool>, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> StrongAlias<T, bool> {
        <BitField<StrongAlias<T, bool>, SHIFT, 1>>::decode_u32_7::<N>(value)
    }
}

impl Decode<u32, BailoutReason, 0, 0, 0, 0> for BitFieldBailoutReason {
    #[inline(always)]
    unsafe fn decode(value: u32) -> BailoutReason { BitFieldBailoutReason::decode_bailout_reason(value) }
}

impl Decode<u8, CachedTieringDecision, 0, 0, 0, 0> for BitFieldCachedTieringDecision {
    #[inline(always)]
    unsafe fn decode(value: u8) -> CachedTieringDecision {
        BitFieldCachedTieringDecision::decode_cached_tiering_decision(value)
    }
}

impl Decode<u32, FastIterableState, 0, 0, 0, 0> for BitFieldFastIterableState {
    #[inline(always)]
    unsafe fn decode(value: u32) -> FastIterableState { BitFieldFastIterableState::decode_fast_iterable_state(value) }
}

impl Decode<u32, DisposableStackState, 0, 0, 0, 0> for BitFieldDisposableStackState {
    #[inline(always)]
    unsafe fn decode(value: u32) -> DisposableStackState {
        BitFieldDisposableStackState::decode_disposable_stack_state(value)
    }
}

impl Decode<u8, ElementsKind, 0, 0, 0, 0> for BitFieldElementsKind2 {
    #[inline(always)]
    unsafe fn decode(value: u8) -> ElementsKind { BitFieldElementsKind2::decode_elements_kind(value) }
}

impl Decode<u8, ExtendedMapKind, 0, 0, 0, 0> for BitFieldExtendedMapKind {
    #[inline(always)]
    unsafe fn decode(value: u8) -> ExtendedMapKind { BitFieldExtendedMapKind::decode_extended_map_kind(value) }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, FunctionKind, N, M, 0, 0>
    for BitField<FunctionKind, SHIFT, 5>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> FunctionKind { <BitField<FunctionKind, SHIFT, 5>>::decode_u32_9::<N, M>(value) }
}

impl Decode<u32, FunctionSyntaxKind, 0, 0, 0, 0> for BitFieldFunctionSyntaxKind {
    #[inline(always)]
    unsafe fn decode(value: u32) -> FunctionSyntaxKind {
        BitFieldFunctionSyntaxKind::decode_function_syntax_kind(value)
    }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, DateTimeStyle, N, M, 0, 0>
    for BitField<DateTimeStyle, SHIFT, 3>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> DateTimeStyle { <BitField<DateTimeStyle, SHIFT, 3>>::decode_u32_10::<N, M>(value) }
}

impl Decode<u32, HourCycle, 0, 0, 0, 0> for BitFieldHourCycle {
    #[inline(always)]
    unsafe fn decode(value: u32) -> HourCycle { BitFieldHourCycle::decode_hour_cycle(value) }
}

impl Decode<u32, JSDisplayNamesFallback, 0, 0, 0, 0> for BitFieldJSDisplayNamesFallback {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDisplayNamesFallback {
        BitFieldJSDisplayNamesFallback::decode_js_display_names_fallback(value)
    }
}

impl Decode<u32, LanguageDisplay, 0, 0, 0, 0> for BitFieldLanguageDisplay {
    #[inline(always)]
    unsafe fn decode(value: u32) -> LanguageDisplay { BitFieldLanguageDisplay::decode_language_display(value) }
}

impl Decode<u32, JSDisplayNamesStyle, 0, 0, 0, 0> for BitFieldJSDisplayNamesStyle {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDisplayNamesStyle {
        BitFieldJSDisplayNamesStyle::decode_js_display_names_style(value)
    }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, JSDurationFormatDisplay, N, M, 0, 0>
    for BitField<JSDurationFormatDisplay, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDurationFormatDisplay {
        <BitField<JSDurationFormatDisplay, SHIFT, 1>>::decode_u32_11::<N, M>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, FieldStyle, N, M, 0, 0>
    for BitField<FieldStyle, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> FieldStyle { <BitField<FieldStyle, SHIFT, SIZE>>::decode_u32_12::<N, M>(value) }
}

impl Decode<u32, JSDurationFormatSeparator, 0, 0, 0, 0> for BitFieldJSDurationFormatSeparator {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDurationFormatSeparator {
        BitFieldJSDurationFormatSeparator::decode_js_duration_format_separator(value)
    }
}

impl Decode<u32, JSDurationFormatStyle, 0, 0, 0, 0> for BitFieldJSDurationFormatStyle {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDurationFormatStyle {
        BitFieldJSDurationFormatStyle::decode_js_duration_format_style(value)
    }
}

impl Decode<u32, JSListFormatStyle, 0, 0, 0, 0> for BitFieldJSListFormatStyle {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSListFormatStyle { BitFieldJSListFormatStyle::decode_js_list_format_style(value) }
}

impl Decode<u32, JSListFormatType, 0, 0, 0, 0> for BitFieldJSListFormatType {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSListFormatType { BitFieldJSListFormatType::decode_js_list_format_type(value) }
}

impl Decode<u32, JSPluralRulesType, 0, 0, 0, 0> for BitFieldJSPluralRulesType {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSPluralRulesType { BitFieldJSPluralRulesType::decode_js_plural_rules_type(value) }
}

impl Decode<u32, JSRelativeTimeFormatNumeric, 0, 0, 0, 0> for BitFieldJSRelativeTimeFormatNumeric {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSRelativeTimeFormatNumeric {
        BitFieldJSRelativeTimeFormatNumeric::decode_js_relative_time_format_numeric(value)
    }
}

impl Decode<u32, JSSegmenterGranularity, 0, 0, 0, 0> for BitFieldJSSegmenterGranularity {
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSSegmenterGranularity {
        BitFieldJSSegmenterGranularity::decode_js_segmenter_granularity(value)
    }
}

impl<const SHIFT: i32, const N: u32> Decode<u32, LanguageMode, N, 0, 0, 0> for BitField<LanguageMode, SHIFT, 1> {
    #[inline(always)]
    unsafe fn decode(value: u32) -> LanguageMode { <BitField<LanguageMode, SHIFT, 1>>::decode_u32_13::<N>(value) }
}

impl Decode<u32, PrivateSymbolKind, 0, 0, 0, 0> for BitFieldPrivateSymbolKind {
    #[inline(always)]
    unsafe fn decode(value: u32) -> PrivateSymbolKind { BitFieldPrivateSymbolKind::decode_private_symbol_kind(value) }
}

impl Decode<u32, ScopeType, 0, 0, 0, 0> for BitFieldScopeType {
    #[inline(always)]
    unsafe fn decode(value: u32) -> ScopeType { BitFieldScopeType::decode_scope_type(value) }
}

impl Decode<u32, CompilationKind, 0, 0, 0, 0> for BitFieldCompilationKind {
    #[inline(always)]
    unsafe fn decode(value: u32) -> CompilationKind { BitFieldCompilationKind::decode_compilation_kind(value) }
}

impl Decode<u32, ScriptCompilationState, 0, 0, 0, 0> for BitFieldCompilationState {
    #[inline(always)]
    unsafe fn decode(value: u32) -> ScriptCompilationState { BitFieldCompilationState::decode_compilation_state(value) }
}

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, VariableAllocationInfo, N, M, 0, 0>
    for BitField<VariableAllocationInfo, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> VariableAllocationInfo {
        <BitField<VariableAllocationInfo, SHIFT, 2>>::decode_u32_16::<N, M>(value)
    }
}

// ----------------------------------------------------------------------------
// BitFieldUnion can be used to combine two linear BitFields.
// So far only the static mask is computed. Encoding and decoding tbd.
// Can be used for example as a quick combined check:
//   `if (BitFieldUnion<BFA, BFB>::kMask & bitfield) ...`

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldUnion {
    pub _empty: u8,
}

impl BitFieldUnion {
    pub const SHIFT: i32 = 0;

    pub const MASK: i32 = BitFieldU32_0_3::MASK_U32 as i32 | BitFieldBool3U8::MASK_BOOL as i32;
}

/// ----------------------------------------------------------------------------
/// BitSetComputer is a help template for encoding and decoding information for
/// a variable number of items in an array.
///
/// To encode boolean data in a smi array you would use:
///  using BoolComputer = BitSetComputer<bool, 1, SMI_VALUE_SIZE, uint32_t>;
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer<T, const BITS_PER_ITEM: i32, const BITS_PER_WORD: i32, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type BitSetComputerBool = BitSetComputer<bool, 1, 31, u32>;

pub type BitSetComputerU8 = BitSetComputer<u8, 2, 8, u8>;

pub type BitSetComputerFeedbackSlotKind = BitSetComputer<FeedbackSlotKind, 5, 32, u32>;

impl<T: Copy, const BITS_PER_ITEM: i32, const BITS_PER_WORD: i32, U: Copy>
    BitSetComputer<T, BITS_PER_ITEM, BITS_PER_WORD, U>
{
    #[inline]
    pub unsafe fn to_value(value: T) -> T { to_value::<T>(value) }

    /// The number of array elements required to embed T information for each item.
    #[inline]
    pub unsafe fn word_count<const N: i32>(items: i32) -> i32 {
        if items == 0 {
            return 0;
        }
        items.wrapping_sub(1) / N + 1
    }

    /// The array index to look at for item.
    #[inline]
    pub unsafe fn index<const N: i32>(base_index: i32, item: i32) -> i32 { base_index.wrapping_add(item / N) }

    #[inline]
    pub unsafe fn shift<const N: i32>(item: i32) -> i32 { item % N * BITS_PER_ITEM }
}

impl BitSetComputerFeedbackSlotKind {
    pub const ITEMS_PER_WORD: i32 = 32 / 5;

    pub const MASK: i32 = (1 << 5) - 1;

    /// Extract T data for a given item from data.
    #[inline]
    pub unsafe fn decode(data: u32, item: i32) -> FeedbackSlotKind {
        FeedbackSlotKind::feedback_slot_kind(
            (data.wrapping_shr(Self::shift::<{ Self::ITEMS_PER_WORD }>(item) as u32) & Self::MASK as u32) as u8,
        )
    }

    /// Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode(previous: u32, item: i32, value: FeedbackSlotKind) -> u32 {
        let shift_value = Self::shift::<{ Self::ITEMS_PER_WORD }>(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::MASK.wrapping_shl(shift_value as u32)) | set_bits) as u32
    }
}
