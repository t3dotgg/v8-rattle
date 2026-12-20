// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use crate::opaque::{ImmutableFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::ast::ast::{CallBase_SpreadPosition, HoleCheckMode, Literal_Type, ReturnStatement_Type};
use crate::src::ast::variables::{Variable_ForceHoleInitializationFlag, Variable_HoleCheckState};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::{
    CachedTieringDecision, ExternalArrayType, InitializationFlag, IsStaticFlag, KeyedAccessStoreMode, LanguageMode,
    MaybeAssignedFlag, ParseRestriction, VariableAllocationInfo, VariableKind, VariableLocation, VariableMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::{
    ImmediateOperand_ImmediateType, LocationOperand_LocationKind, UnallocatedOperand_BasicPolicy,
    UnallocatedOperand_ExtendedPolicy, UnallocatedOperand_Lifetime,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, FlagsMode, MemoryAccessMode, RecordWriteMode, VectorLength,
};
use crate::src::compiler::backend::register_allocator::{
    TopLevelLiveRange_SlotUseKind, TopLevelLiveRange_SpillType, UsePositionHintType,
};
use crate::src::compiler::globals::CallFeedbackRelation;
use crate::src::handles::global_handles::{GlobalHandles_Node_State, WeaknessType};
use crate::src::heap::slot_set::SlotType;
use crate::src::maglev::maglev_ir::{AssertCondition, CallKnownApiFunction_Mode, OpProperties, Opcode, ValueRepresentation};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::field_index::FieldIndex_Encoding;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_date_time_format::JSDateTimeFormat_DateTimeStyle;
use crate::src::objects::js_duration_format::{JSDurationFormat_Display, JSDurationFormat_FieldStyle};
use crate::src::objects::property_details::{PropertyAttributes, PropertyCellType, Representation_Kind};
use crate::src::parsing::preparser::{PreParserExpression_ExpressionType, PreParserIdentifier_Type};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::profile_generator::CodeEntry_CodeType;
use crate::src::regexp::regexp_ast::Lookaround_Type;
use crate::src::regexp::regexp_nodes::ParkedGrant;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::constant_expression::ConstantExpression_Kind;
use crate::src::wasm::value_type::{Exactness, Nullability, RefTypeKind};
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};

#[inline]
pub unsafe fn bitfield_detail_to_value_T_21_c601f<T: Copy>(value: T) -> T { value }

#[inline]
pub unsafe fn bitfield_detail_to_value_T_21_b27c1<T: Copy>(mut value: StrongAlias<T, bool>) -> bool {
    *StrongAlias::<T, bool>::base_value_bcff7(&raw mut value)
}

// ----------------------------------------------------------------------------
// BitField is a help template for encoding and decode bitfield with
// unsigned content.
// Instantiate them via 'using', which is cheaper than deriving a new class:
// using MyBitField = base::BitField<MyEnum, 4, 2>;
// The BitField class is final to enforce this style over derivation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField<T, const SHIFT: i32, const SIZE: i32, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type BitField_Operation_53_5_usize = BitField<Operation, 53, 5, usize>;

pub type BitField_bool_0_1_u8 = BitField<bool, 0, 1, u8>;

pub type BitField_bool_0_1 = BitField<bool, 0, 1, u32>;

pub type BitField_bool_0_1_usize = BitField<bool, 0, 1, usize>;

pub type BitField_bool_0_1_u16 = BitField<bool, 0, 1, u16>;

pub type BitField_bool_1_1_u8 = BitField<bool, 1, 1, u8>;

pub type BitField_bool_1_1 = BitField<bool, 1, 1, u32>;

pub type BitField_bool_1_1_usize = BitField<bool, 1, 1, usize>;

pub type BitField_bool_1_1_u16 = BitField<bool, 1, 1, u16>;

pub type BitField_bool_10_1 = BitField<bool, 10, 1, u32>;

pub type BitField_bool_10_1_u16 = BitField<bool, 10, 1, u16>;

pub type BitField_bool_11_1 = BitField<bool, 11, 1, u32>;

pub type BitField_bool_11_1_u16 = BitField<bool, 11, 1, u16>;

pub type BitField_bool_12_1 = BitField<bool, 12, 1, u32>;

pub type BitField_bool_13_1 = BitField<bool, 13, 1, u32>;

pub type BitField_bool_13_1_usize = BitField<bool, 13, 1, usize>;

pub type BitField_bool_14_1 = BitField<bool, 14, 1, u32>;

pub type BitField_bool_15_1 = BitField<bool, 15, 1, u32>;

pub type BitField_bool_15_1_u16 = BitField<bool, 15, 1, u16>;

pub type BitField_bool_16_1 = BitField<bool, 16, 1, u32>;

pub type BitField_bool_17_1 = BitField<bool, 17, 1, u32>;

pub type BitField_bool_18_1 = BitField<bool, 18, 1, u32>;

pub type BitField_bool_19_1 = BitField<bool, 19, 1, u32>;

pub type BitField_bool_2_1_u8 = BitField<bool, 2, 1, u8>;

pub type BitField_bool_2_1 = BitField<bool, 2, 1, u32>;

pub type BitField_bool_2_1_u16 = BitField<bool, 2, 1, u16>;

pub type BitField_bool_20_1 = BitField<bool, 20, 1, u32>;

pub type BitField_bool_21_1 = BitField<bool, 21, 1, u32>;

pub type BitField_bool_22_1 = BitField<bool, 22, 1, u32>;

pub type BitField_bool_23_1 = BitField<bool, 23, 1, u32>;

pub type BitField_bool_24_1 = BitField<bool, 24, 1, u32>;

pub type BitField_bool_25_1 = BitField<bool, 25, 1, u32>;

pub type BitField_bool_26_1 = BitField<bool, 26, 1, u32>;

pub type BitField_bool_27_1 = BitField<bool, 27, 1, u32>;

pub type BitField_bool_28_1 = BitField<bool, 28, 1, u32>;

pub type BitField_bool_29_1 = BitField<bool, 29, 1, u32>;

pub type BitField_bool_3_1_u8 = BitField<bool, 3, 1, u8>;

pub type BitField_bool_3_1 = BitField<bool, 3, 1, u32>;

pub type BitField_bool_30_1 = BitField<bool, 30, 1, u32>;

pub type BitField_bool_31_1 = BitField<bool, 31, 1, u32>;

pub type BitField_bool_4_1_u8 = BitField<bool, 4, 1, u8>;

pub type BitField_bool_4_1 = BitField<bool, 4, 1, u32>;

pub type BitField_bool_40_1_usize = BitField<bool, 40, 1, usize>;

pub type BitField_bool_5_1_u8 = BitField<bool, 5, 1, u8>;

pub type BitField_bool_5_1 = BitField<bool, 5, 1, u32>;

pub type BitField_bool_51_1_usize = BitField<bool, 51, 1, usize>;

pub type BitField_bool_52_1_usize = BitField<bool, 52, 1, usize>;

pub type BitField_bool_53_1_usize = BitField<bool, 53, 1, usize>;

pub type BitField_bool_54_1_usize = BitField<bool, 54, 1, usize>;

pub type BitField_bool_56_1_usize = BitField<bool, 56, 1, usize>;

pub type BitField_bool_57_1_usize = BitField<bool, 57, 1, usize>;

pub type BitField_bool_6_1_u8 = BitField<bool, 6, 1, u8>;

pub type BitField_bool_6_1 = BitField<bool, 6, 1, u32>;

pub type BitField_bool_7_1_u8 = BitField<bool, 7, 1, u8>;

pub type BitField_bool_7_1 = BitField<bool, 7, 1, u32>;

pub type BitField_bool_8_1 = BitField<bool, 8, 1, u32>;

pub type BitField_bool_8_1_u16 = BitField<bool, 8, 1, u16>;

pub type BitField_bool_9_1 = BitField<bool, 9, 1, u32>;

pub type BitField_bool_9_1_u16 = BitField<bool, 9, 1, u16>;

pub type BitField_i32_0_10 = BitField<i32, 0, 10, u32>;

pub type BitField_i32_0_11 = BitField<i32, 0, 11, u32>;

pub type BitField_i32_0_13_usize = BitField<i32, 0, 13, usize>;

pub type BitField_i32_0_2 = BitField<i32, 0, 2, u32>;

pub type BitField_i32_0_29 = BitField<i32, 0, 29, u32>;

pub type BitField_i32_0_5_u8 = BitField<i32, 0, 5, u8>;

pub type BitField_i32_0_5 = BitField<i32, 0, 5, u32>;

pub type BitField_i32_1_20_usize = BitField<i32, 1, 20, usize>;

pub type BitField_i32_1_3 = BitField<i32, 1, 3, u32>;

pub type BitField_i32_1_30_usize = BitField<i32, 1, 30, usize>;

pub type BitField_i32_1_31 = BitField<i32, 1, 31, u32>;

pub type BitField_i32_10_10 = BitField<i32, 10, 10, u32>;

pub type BitField_i32_10_11 = BitField<i32, 10, 11, u32>;

pub type BitField_i32_10_20 = BitField<i32, 10, 20, u32>;

pub type BitField_i32_10_4 = BitField<i32, 10, 4, u32>;

pub type BitField_i32_11_19 = BitField<i32, 11, 19, u32>;

pub type BitField_i32_16_10_usize = BitField<i32, 16, 10, usize>;

pub type BitField_i32_2_28 = BitField<i32, 2, 28, u32>;

pub type BitField_i32_21_10_usize = BitField<i32, 21, 10, usize>;

pub type BitField_i32_23_2 = BitField<i32, 23, 2, u32>;

pub type BitField_i32_23_9 = BitField<i32, 23, 9, u32>;

pub type BitField_i32_25_7 = BitField<i32, 25, 7, u32>;

pub type BitField_i32_26_8_usize = BitField<i32, 26, 8, usize>;

pub type BitField_i32_29_3 = BitField<i32, 29, 3, u32>;

pub type BitField_i32_3_23 = BitField<i32, 3, 23, u32>;

pub type BitField_i32_3_29 = BitField<i32, 3, 29, u32>;

pub type BitField_i32_31_16_usize = BitField<i32, 31, 16, usize>;

pub type BitField_i32_31_2_usize = BitField<i32, 31, 2, usize>;

pub type BitField_i32_32_32_usize = BitField<i32, 32, 32, usize>;

pub type BitField_i32_36_28_usize = BitField<i32, 36, 28, usize>;

pub type BitField_i32_4_20 = BitField<i32, 4, 20, u32>;

pub type BitField_i32_4_27 = BitField<i32, 4, 27, u32>;

pub type BitField_i32_4_28 = BitField<i32, 4, 28, u32>;

pub type BitField_i32_4_3 = BitField<i32, 4, 3, u32>;

pub type BitField_i32_41_6_usize = BitField<i32, 41, 6, usize>;

pub type BitField_i32_47_3_usize = BitField<i32, 47, 3, usize>;

pub type BitField_i32_5_4 = BitField<i32, 5, 4, u32>;

pub type BitField_i32_5_5 = BitField<i32, 5, 5, u32>;

pub type BitField_i32_50_3_usize = BitField<i32, 50, 3, usize>;

pub type BitField_i32_6_6 = BitField<i32, 6, 6, u32>;

pub type BitField_i32_61_3_usize = BitField<i32, 61, 3, usize>;

pub type BitField_i32_7_3 = BitField<i32, 7, 3, u32>;

pub type BitField_i32_8_6 = BitField<i32, 8, 6, u32>;

pub type BitField_Utf8Variant_0_3 = BitField<Utf8Variant, 0, 3, u32>;

pub type BitField_u8_0_1_usize = BitField<u8, 0, 1, usize>;

pub type BitField_u8_0_8_u16 = BitField<u8, 0, 8, u16>;

pub type BitField_u8_14_6 = BitField<u8, 14, 6, u32>;

pub type BitField_u8_26_6 = BitField<u8, 26, 6, u32>;

pub type BitField_u8_3_5_u8 = BitField<u8, 3, 5, u8>;

pub type BitField_u8_48_2_usize = BitField<u8, 48, 2, usize>;

pub type BitField_u8_48_8_usize = BitField<u8, 48, 8, usize>;

pub type BitField_u8_50_1_usize = BitField<u8, 50, 1, usize>;

pub type BitField_u32_0_1 = BitField<u32, 0, 1, u32>;

pub type BitField_u32_0_12 = BitField<u32, 0, 12, u32>;

pub type BitField_u32_0_24 = BitField<u32, 0, 24, u32>;

pub type BitField_u32_0_29 = BitField<u32, 0, 29, u32>;

pub type BitField_u32_0_3_u8 = BitField<u32, 0, 3, u8>;

pub type BitField_u32_0_3_usize = BitField<u32, 0, 3, usize>;

pub type BitField_u32_0_30 = BitField<u32, 0, 30, u32>;

pub type BitField_u32_0_30_usize = BitField<u32, 0, 30, usize>;

pub type BitField_u32_0_31 = BitField<u32, 0, 31, u32>;

pub type BitField_u32_0_32_usize = BitField<u32, 0, 32, usize>;

pub type BitField_u32_0_4 = BitField<u32, 0, 4, u32>;

pub type BitField_u32_0_7_u8 = BitField<u32, 0, 7, u8>;

pub type BitField_u32_0_8 = BitField<u32, 0, 8, u32>;

pub type BitField_u32_1_30 = BitField<u32, 1, 30, u32>;

pub type BitField_u32_1_31 = BitField<u32, 1, 31, u32>;

pub type BitField_u32_11_20 = BitField<u32, 11, 20, u32>;

pub type BitField_u32_12_18 = BitField<u32, 12, 18, u32>;

pub type BitField_u32_13_5 = BitField<u32, 13, 5, u32>;

pub type BitField_u32_13_8 = BitField<u32, 13, 8, u32>;

pub type BitField_u32_15_15 = BitField<u32, 15, 15, u32>;

pub type BitField_u32_16_16 = BitField<u32, 16, 16, u32>;

pub type BitField_u32_17_10_usize = BitField<u32, 17, 10, usize>;

pub type BitField_u32_19_11 = BitField<u32, 19, 11, u32>;

pub type BitField_u32_2_24 = BitField<u32, 2, 24, u32>;

pub type BitField_u32_2_29 = BitField<u32, 2, 29, u32>;

pub type BitField_u32_2_30 = BitField<u32, 2, 30, u32>;

pub type BitField_u32_20_11 = BitField<u32, 20, 11, u32>;

pub type BitField_u32_24_4 = BitField<u32, 24, 4, u32>;

pub type BitField_u32_26_6 = BitField<u32, 26, 6, u32>;

pub type BitField_u32_28_4 = BitField<u32, 28, 4, u32>;

pub type BitField_u32_3_29 = BitField<u32, 3, 29, u32>;

pub type BitField_u32_3_3 = BitField<u32, 3, 3, u32>;

pub type BitField_u32_3_3_usize = BitField<u32, 3, 3, usize>;

pub type BitField_u32_3_32_usize = BitField<u32, 3, 32, usize>;

pub type BitField_u32_30_2 = BitField<u32, 30, 2, u32>;

pub type BitField_u32_30_30_usize = BitField<u32, 30, 30, usize>;

pub type BitField_u32_32_20_usize = BitField<u32, 32, 20, usize>;

pub type BitField_u32_4_28 = BitField<u32, 4, 28, u32>;

pub type BitField_u32_5_26 = BitField<u32, 5, 26, u32>;

pub type BitField_u32_52_11_usize = BitField<u32, 52, 11, usize>;

pub type BitField_u32_53_8_usize = BitField<u32, 53, 8, usize>;

pub type BitField_u32_6_10 = BitField<u32, 6, 10, u32>;

pub type BitField_u32_6_11 = BitField<u32, 6, 11, u32>;

pub type BitField_u32_6_11_usize = BitField<u32, 6, 11, usize>;

pub type BitField_u32_6_25 = BitField<u32, 6, 25, u32>;

pub type BitField_u32_6_3 = BitField<u32, 6, 3, u32>;

pub type BitField_u32_7_1 = BitField<u32, 7, 1, u32>;

pub type BitField_u32_7_16 = BitField<u32, 7, 16, u32>;

pub type BitField_u32_7_23 = BitField<u32, 7, 23, u32>;

pub type BitField_u32_8_23 = BitField<u32, 8, 23, u32>;

pub type BitField_u32_8_24 = BitField<u32, 8, 24, u32>;

pub type BitField_u32_9_10 = BitField<u32, 9, 10, u32>;

pub type BitField_u32_9_21 = BitField<u32, 9, 21, u32>;

pub type BitField_usize_0_15 = BitField<usize, 0, 15, u32>;

pub type BitField_usize_0_16 = BitField<usize, 0, 16, u32>;

pub type BitField_usize_0_26 = BitField<usize, 0, 26, u32>;

pub type BitField_usize_0_48_usize = BitField<usize, 0, 48, usize>;

pub type BitField_usize_0_8 = BitField<usize, 0, 8, u32>;

pub type BitField_usize_1_15_u16 = BitField<usize, 1, 15, u16>;

pub type BitField_usize_16_16_usize = BitField<usize, 16, 16, usize>;

pub type BitField_usize_2_30 = BitField<usize, 2, 30, u32>;

pub type BitField_usize_2_62_usize = BitField<usize, 2, 62, usize>;

pub type BitField_usize_24_6 = BitField<usize, 24, 6, u32>;

pub type BitField_usize_3_61_usize = BitField<usize, 3, 61, usize>;

pub type BitField_usize_8_16 = BitField<usize, 8, 16, u32>;

pub type BitField_usize_8_24 = BitField<usize, 8, 24, u32>;

pub type BitField_u16_0_14_u16 = BitField<u16, 0, 14, u16>;

pub type BitField_u16_19_11 = BitField<u16, 19, 11, u32>;

pub type BitField_u16_2_16 = BitField<u16, 2, 16, u32>;

pub type BitField_PromiseState_0_2 = BitField<u32, 0, 2, u32>;

pub type BitField_SideEffectType_2_2 = BitField<i32, 2, 2, u32>;

pub type BitField_SideEffectType_4_2 = BitField<i32, 4, 2, u32>;

pub type BitField_ImmutableFlag_5_1 = BitField<StrongAlias<ImmutableFlagTag, bool>, 5, 1, u32>;

pub type BitField_ResizableFlag_4_1 = BitField<StrongAlias<ResizableFlagTag, bool>, 4, 1, u32>;

pub type BitField_SharedFlag_29_1 = BitField<StrongAlias<SharedFlagTag, bool>, 29, 1, u32>;

pub type BitField_SharedFlag_3_1 = BitField<StrongAlias<SharedFlagTag, bool>, 3, 1, u32>;

pub type BitField_SharedFlag_5_1 = BitField<StrongAlias<SharedFlagTag, bool>, 5, 1, u32>;

pub type EscapeKindField = BitField<u8, 0, 3, u8>;

pub type BitField_AbortReason_53_7_usize = BitField<u8, 53, 7, usize>;

pub type BitField_AllocationType_53_4_usize = BitField<u8, 53, 4, usize>;

pub type BitField_NodeType_0_6 = BitField<u8, 0, 6, u32>;

pub type BitField_AtomicMemoryOrder_27_1 = BitField<AtomicMemoryOrder, 27, 1, u32>;

pub type BitField_BailoutReason_18_4 = BitField<BailoutReason, 18, 4, u32>;

pub type BitField_Builtin_8_20 = BitField<Builtin, 8, 20, u32>;

pub type BitField_CachedTieringDecision_4_3_u8 = BitField<CachedTieringDecision, 4, 3, u8>;

pub type BitField_SpreadPosition_7_2 = BitField<CallBase_SpreadPosition, 7, 2, u32>;

pub type BitField_CallFeedbackContent_2_1 = BitField<i32, 2, 1, u32>;

pub type BitField_CodeType_29_2 = BitField<CodeEntry_CodeType, 29, 2, u32>;

pub type BitField_CodeKind_0_4 = BitField<u8, 0, 4, u32>;

pub type BitField_FastIterableState_0_2 = BitField<u8, 0, 2, u32>;

pub type BitField_DisposableStackState_0_1 = BitField<i32, 0, 1, u32>;

pub type DisposeHintBit = BitField<i32, 1, 1, u32>;

pub type BitField_ElementsKind_2_6_u8 = BitField<ElementsKind, 2, 6, u8>;

pub type BitField_ElementsKind_4_3 = BitField<ElementsKind, 4, 3, u32>;

pub type BitField_ElementsKind_9_8 = BitField<ElementsKind, 9, 8, u32>;

pub type BitField_ExternalArrayType_53_4_usize = BitField<ExternalArrayType, 53, 4, usize>;

pub type BitField_Encoding_14_2_usize = BitField<FieldIndex_Encoding, 14, 2, usize>;

pub type BitField_FunctionKind_0_5 = BitField<u8, 0, 5, u32>;

pub type BitField_FunctionKind_16_5 = BitField<FunctionKind, 16, 5, u32>;

pub type BitField_FunctionSyntaxKind_7_3 = BitField<FunctionSyntaxKind, 7, 3, u32>;

pub type BitField_State_0_2_u8 = BitField<GlobalHandles_Node_State, 0, 2, u8>;

pub type BitField_CatchPrediction_0_3 = BitField<u32, 0, 3, u32>;

pub type BitField_HoleCheckMode_12_1 = BitField<HoleCheckMode, 12, 1, u32>;

pub type BitField_InitializationFlag_12_1_u16 = BitField<InitializationFlag, 12, 1, u16>;

pub type BitField_InitializationFlag_4_1 = BitField<InitializationFlag, 4, 1, u32>;

pub type BitField_InstanceType_20_12 = BitField<InstanceType, 20, 12, u32>;

pub type BitField_InstanceType_8_12 = BitField<InstanceType, 8, 12, u32>;

pub type BitField_IsStaticFlag_14_1_u16 = BitField<IsStaticFlag, 14, 1, u16>;

pub type BitField_IsStaticFlag_23_1 = BitField<IsStaticFlag, 23, 1, u32>;

pub type BitField_DateTimeStyle_3_3 = BitField<JSDateTimeFormat_DateTimeStyle, 3, 3, u32>;

pub type BitField_DateTimeStyle_6_3 = BitField<JSDateTimeFormat_DateTimeStyle, 6, 3, u32>;

pub type BitField_HourCycle_0_3 = BitField<i32, 0, 3, u32>;

pub type BitField_LanguageDisplay_3_1 = BitField<i32, 3, 1, u32>;

pub type BitField_Display_4_1 = BitField<JSDurationFormat_Display, 4, 1, u32>;

pub type BitField_Display_5_1 = BitField<i32, 5, 1, u32>;

pub type BitField_Display_6_1 = BitField<JSDurationFormat_Display, 6, 1, u32>;

pub type BitField_Display_7_1 = BitField<JSDurationFormat_Display, 7, 1, u32>;

pub type BitField_Display_8_1 = BitField<JSDurationFormat_Display, 8, 1, u32>;

pub type BitField_Display_9_1 = BitField<JSDurationFormat_Display, 9, 1, u32>;

pub type BitField_FieldStyle_10_3 = BitField<JSDurationFormat_FieldStyle, 10, 3, u32>;

pub type BitField_FieldStyle_13_3 = BitField<JSDurationFormat_FieldStyle, 13, 3, u32>;

pub type BitField_FieldStyle_16_3 = BitField<JSDurationFormat_FieldStyle, 16, 3, u32>;

pub type BitField_FieldStyle_19_3 = BitField<JSDurationFormat_FieldStyle, 19, 3, u32>;

pub type BitField_FieldStyle_22_3 = BitField<JSDurationFormat_FieldStyle, 22, 3, u32>;

pub type BitField_FieldStyle_25_3 = BitField<JSDurationFormat_FieldStyle, 25, 3, u32>;

pub type BitField_FieldStyle_6_2 = BitField<JSDurationFormat_FieldStyle, 6, 2, u32>;

pub type BitField_FieldStyle_8_2 = BitField<JSDurationFormat_FieldStyle, 8, 2, u32>;

pub type BitField_Separator_28_2 = BitField<i32, 28, 2, u32>;

pub type BitField_KeyedAccessStoreMode_6_2 = BitField<KeyedAccessStoreMode, 6, 2, u32>;

pub type BitField_Type_7_4 = BitField<Literal_Type, 7, 4, u32>;

pub type BitField_Kind_0_4 = BitField<i32, 0, 4, u32>;

pub type BitField_MachineRepresentation_4_8_usize = BitField<MachineRepresentation, 4, 8, usize>;

pub type BitField_MaybeAssignedFlag_13_1_u16 = BitField<MaybeAssignedFlag, 13, 1, u16>;

pub type BitField_MaybeAssignedFlag_5_1 = BitField<MaybeAssignedFlag, 5, 1, u32>;

pub type BitField_MaybeAssignedFlag_53_1_usize = BitField<MaybeAssignedFlag, 53, 1, usize>;

pub type BitField_MaybeAssignedFlag_55_1_usize = BitField<MaybeAssignedFlag, 55, 1, usize>;

pub type BitField_ExpressionType_4_4 = BitField<PreParserExpression_ExpressionType, 4, 4, u32>;

pub type BitField_Type_4_8 = BitField<PreParserIdentifier_Type, 4, 8, u32>;

pub type BitField_PropertyAttributes_2_3 = BitField<PropertyAttributes, 2, 3, u32>;

pub type BitField_PropertyCellType_5_3 = BitField<PropertyCellType, 5, 3, u32>;

pub type BitField_PropertyConstness_53_1_usize = BitField<i32, 53, 1, usize>;

pub type BitField_Kind_17_3 = BitField<Representation_Kind, 17, 3, u32>;

pub type BitField_Type_6_2 = BitField<ReturnStatement_Type, 6, 2, u32>;

pub type BitField_SlotType_29_3 = BitField<SlotType, 29, 3, u32>;

pub type BitField_Value_6_8 = BitField<Token_Value, 6, 8, u32>;

pub type BitField_Value_7_7 = BitField<Token_Value, 7, 7, u32>;

pub type BitField_Value_8_7 = BitField<Token_Value, 8, 7, u32>;

pub type BitField_dd00 = BitField<Variable_ForceHoleInitializationFlag, 8, 2, u16>;

pub type BitField_HoleCheckState_10_2_u16 = BitField<Variable_HoleCheckState, 10, 2, u16>;

pub type BitField_VariableAllocationInfo_12_2 = BitField<VariableAllocationInfo, 12, 2, u32>;

pub type BitField_VariableAllocationInfo_7_2 = BitField<VariableAllocationInfo, 7, 2, u32>;

pub type BitField_VariableKind_4_3_u16 = BitField<VariableKind, 4, 3, u16>;

pub type BitField_VariableLocation_0_4_u16 = BitField<u8, 0, 4, u16>;

pub type BitField_VariableLocation_7_3_u16 = BitField<VariableLocation, 7, 3, u16>;

pub type BitField_VariableMode_4_4_u16 = BitField<VariableMode, 4, 4, u16>;

pub type BitField_WeaknessType_3_2_u8 = BitField<WeaknessType, 3, 2, u8>;

pub type AddressingModeField = BitField<AddressingMode, 10, 5, u32>;

pub type ArchOpcodeField = BitField<ArchOpcode, 0, 10, u32>;

pub type AtomicWidthField = BitField<AtomicWidth, 26, 1, u32>;

pub type BitField_CallFeedbackRelation_26_2 = BitField<CallFeedbackRelation, 26, 2, u32>;

pub type FlagsConditionField = BitField<FlagsCondition, 18, 5, u32>;

pub type FlagsModeField = BitField<FlagsMode, 15, 3, u32>;

pub type BitField_ImmediateType_3_2_usize = BitField<ImmediateOperand_ImmediateType, 3, 2, usize>;

pub type LaneSizeField = BitField<u8, 23, 2, u32>;

pub type BitField_LocationKind_3_1_usize = BitField<LocationOperand_LocationKind, 3, 1, usize>;

pub type AccessModeField = BitField<MemoryAccessMode, 28, 1, u32>;

pub type RecordWriteModeField = BitField<RecordWriteMode, 23, 3, u32>;

pub type BitField_SlotUseKind_20_2 = BitField<TopLevelLiveRange_SlotUseKind, 20, 2, u32>;

pub type BitField_SpillType_24_2 = BitField<TopLevelLiveRange_SpillType, 24, 2, u32>;

pub type BitField_BasicPolicy_35_1_usize = BitField<UnallocatedOperand_BasicPolicy, 35, 1, usize>;

pub type BitField_ExtendedPolicy_36_3_usize = BitField<UnallocatedOperand_ExtendedPolicy, 36, 3, usize>;

pub type BitField_Lifetime_39_1_usize = BitField<UnallocatedOperand_Lifetime, 39, 1, usize>;

pub type BitField_UsePositionHintType_2_3 = BitField<UsePositionHintType, 2, 3, u32>;

pub type VectorLengthField = BitField<VectorLength, 25, 2, u32>;

pub type BitField_AssertCondition_60_4_usize = BitField<AssertCondition, 60, 4, usize>;

pub type BitField_Mode_53_1_usize = BitField<u32, 53, 1, usize>;

pub type BitField_Mode_53_2_usize = BitField<CallKnownApiFunction_Mode, 53, 2, usize>;

pub type BitField_LoadType_53_3_usize = BitField<i32, 53, 3, usize>;

pub type BitField_OpProperties_32_16_usize = BitField<OpProperties, 32, 16, usize>;

pub type BitField_Opcode_0_16_usize = BitField<Opcode, 0, 16, usize>;

pub type BitField_ValueRepresentation_9_4 = BitField<ValueRepresentation, 9, 4, u32>;

pub type BitField_Type_1_1 = BitField<Lookaround_Type, 1, 1, u32>;

pub type BitField_ParkedGrant_3_2 = BitField<ParkedGrant, 3, 2, u32>;

pub type BitField_Kind_60_3_usize = BitField<ConstantExpression_Kind, 60, 3, usize>;

pub type BitField_ExecutionTier_0_2_u8 = BitField<ExecutionTier, 0, 2, u8>;

pub type BitField_ExecutionTier_2_2_u8 = BitField<ExecutionTier, 2, 2, u8>;

pub type BitField_ExecutionTier_3_2_u8 = BitField<ExecutionTier, 3, 2, u8>;

pub type BitField_ExecutionTier_4_2_u8 = BitField<ExecutionTier, 4, 2, u8>;

pub type BitField_ForDebugging_5_2_u8 = BitField<ForDebugging, 5, 2, u8>;

pub type RefTypeKindField = BitField<RefTypeKind, 6, 3, u32>;

impl<T: Copy, const SHIFT: i32, const SIZE: i32, U: Copy> BitField<T, SHIFT, SIZE, U> {
    #[inline]
    pub unsafe fn base_to_value_T_14a03(value: T) -> T { bitfield_detail_to_value_T_21_c601f::<T>(value) }
}

impl<T: Copy, const SHIFT: i32> BitField<StrongAlias<T, bool>, SHIFT, 1, u32> {
    #[inline]
    pub unsafe fn base_to_value_T_02937(value: StrongAlias<T, bool>) -> bool {
        bitfield_detail_to_value_T_21_b27c1::<T>(value)
    }

    /// Returns a type U with the bit field value encoded.
    #[inline]
    pub unsafe fn base_encode_T_c450b<const N: i32>(value: StrongAlias<T, bool>) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_02937(value) as u32).wrapping_shl(N as u32)
    }

    /// Returns a type U with the bit field value updated.
    #[inline]
    pub unsafe fn base_update_u32_T_21f09<const N: u32, const M: i32>(
        previous: u32,
        value: StrongAlias<T, bool>,
    ) -> u32 {
        (previous & !N) | Self::base_encode_T_c450b::<M>(value)
    }

    /// Extracts the bit field from the value.
    #[inline]
    pub unsafe fn base_decode_u32_e93b5<const N: u32>(value: u32) -> StrongAlias<T, bool> {
        StrongAlias::<T, bool>::base_new_T_68e01((value & N) != 0)
    }
}

/// A type U mask of bit field.  To use all bits of a type U of x bits
/// in a bitfield without compiler warnings we have to compute 2^x
/// without using a shift count of x in the computation.
pub const base_kShift_0cd97: i32 = 53;

pub const base_kShift_185f4: i32 = 0;

pub const base_kShift_41d33: i32 = 1;

pub const base_kShift_f0bc7: i32 = 10;

pub const base_kShift_59609: i32 = 11;

pub const base_kShift_46c08: i32 = 12;

pub const base_kShift_6949d: i32 = 13;

pub const base_kShift_af837: i32 = 14;

pub const base_kShift_c9e3a: i32 = 15;

pub const base_kShift_21828: i32 = 16;

pub const base_kShift_45334: i32 = 17;

pub const base_kShift_28f21: i32 = 18;

pub const base_kShift_55e82: i32 = 19;

pub const base_kShift_e82a8: i32 = 2;

pub const base_kShift_195f7: i32 = 20;

pub const base_kShift_f2d60: i32 = 21;

pub const base_kShift_a1b38: i32 = 22;

pub const base_kShift_ac8b2: i32 = 23;

pub const base_kShift_caed2: i32 = 24;

pub const base_kShift_65137: i32 = 25;

pub const base_kShift_39a91: i32 = 26;

pub const base_kShift_5b854: i32 = 27;

pub const base_kShift_c1c55: i32 = 28;

pub const base_kShift_445f6: i32 = 29;

pub const base_kShift_26d4c: i32 = 3;

pub const base_kShift_ef6c2: i32 = 30;

pub const base_kShift_b0fcb: i32 = 31;

pub const base_kShift_148a0: i32 = 4;

impl BitField_bool_40_1_usize {
    pub const base_kShift_5581c: i32 = 40;

    pub const base_kMask_ee31f: usize =
        (1 << Self::base_kShift_5581c << base_kSize_617bb) - (1 << Self::base_kShift_5581c);
}

pub const base_kShift_aba77: i32 = 5;

impl BitField_bool_51_1_usize {
    pub const base_kShift_7e028: i32 = 51;

    pub const base_kMask_4a233: usize =
        (1 << Self::base_kShift_7e028 << base_kSize_617bb) - (1 << Self::base_kShift_7e028);
}

pub const base_kShift_615b6: i32 = 52;

impl BitField_bool_54_1_usize {
    pub const base_kShift_40119: i32 = 54;

    pub const base_kMask_0e6e8: usize =
        (1 << Self::base_kShift_40119 << base_kSize_617bb) - (1 << Self::base_kShift_40119);
}

impl BitField_bool_56_1_usize {
    pub const base_kShift_43d35: i32 = 56;

    pub const base_kMask_92194: usize =
        (1 << Self::base_kShift_43d35 << base_kSize_617bb) - (1 << Self::base_kShift_43d35);
}

impl BitField_bool_57_1_usize {
    pub const base_kShift_21013: i32 = 57;

    pub const base_kMask_1ab3c: usize =
        (1 << Self::base_kShift_21013 << base_kSize_617bb) - (1 << Self::base_kShift_21013);
}

pub const base_kShift_1b599: i32 = 6;

pub const base_kShift_0b8df: i32 = 7;

pub const base_kShift_20d63: i32 = 8;

pub const base_kShift_2d3a5: i32 = 9;

pub const base_kShift_07636: i32 = 32;

pub const base_kShift_fd766: i32 = 36;

impl BitField_i32_41_6_usize {
    pub const base_kShift_53ad1: i32 = 41;

    pub const base_kMask_8ce36: usize =
        (1 << Self::base_kShift_53ad1 << base_kSize_9730c) - (1 << Self::base_kShift_53ad1);

    pub const base_kNumValues_21ce4: usize = 1 << base_kSize_9730c;

    pub const base_kMax_dcec1: usize = Self::base_kNumValues_21ce4 - 1;
}

impl BitField_i32_47_3_usize {
    pub const base_kShift_6bd2e: i32 = 47;

    pub const base_kMask_e36f6: usize =
        (1 << Self::base_kShift_6bd2e << base_kSize_b896d) - (1 << Self::base_kShift_6bd2e);

    pub const base_kNumValues_cf5db: usize = 1 << base_kSize_b896d;

    pub const base_kMax_55c27: usize = Self::base_kNumValues_cf5db - 1;
}

pub const base_kShift_8e83e: i32 = 50;

pub const base_kShift_490fa: i32 = 48;

impl BitField_MaybeAssignedFlag_55_1_usize {
    pub const base_kShift_32fbb: i32 = 55;

    pub const base_kMask_ecd00: usize =
        (1 << Self::base_kShift_32fbb << base_kSize_617bb) - (1 << Self::base_kShift_32fbb);
}

impl BitField_BasicPolicy_35_1_usize {
    pub const base_kShift_24a84: i32 = 35;

    pub const base_kMask_eac7a: usize =
        (1 << Self::base_kShift_24a84 << base_kSize_617bb) - (1 << Self::base_kShift_24a84);
}

impl BitField_Lifetime_39_1_usize {
    pub const base_kShift_945de: i32 = 39;

    pub const base_kMask_73b99: usize =
        (1 << Self::base_kShift_945de << base_kSize_617bb) - (1 << Self::base_kShift_945de);
}

pub const base_kShift_00691: i32 = 60;

pub const base_kSize_cc242: i32 = 5;

pub const base_kSize_617bb: i32 = 1;

pub const base_kSize_e7461: i32 = 10;

pub const base_kSize_d26d7: i32 = 11;

impl BitField_i32_0_13_usize {
    pub const base_kSize_a6bf4: i32 = 13;

    pub const base_kMask_22bf7: usize = (1 << base_kShift_185f4 << Self::base_kSize_a6bf4) - (1 << base_kShift_185f4);

    pub const base_kNumValues_88c21: usize = 1 << Self::base_kSize_a6bf4;

    pub const base_kMax_a6407: usize = Self::base_kNumValues_88c21 - 1;
}

pub const base_kSize_94ecc: i32 = 2;

pub const base_kSize_b3000: i32 = 29;

pub const base_kSize_5b207: i32 = 20;

pub const base_kSize_b896d: i32 = 3;

pub const base_kSize_e3208: i32 = 30;

pub const base_kSize_f8771: i32 = 4;

impl BitField_i32_11_19 {
    pub const base_kSize_775d2: i32 = 19;

    pub const base_kMask_cd29d: u32 = (1 << base_kShift_59609 << Self::base_kSize_775d2) - (1 << base_kShift_59609);

    pub const base_kNumValues_7736a: u32 = 1 << Self::base_kSize_775d2;

    pub const base_kMax_f5b39: u32 = Self::base_kNumValues_7736a - 1;
}

pub const base_kSize_7bbed: i32 = 28;

impl BitField_i32_23_9 {
    pub const base_kSize_88435: i32 = 9;

    pub const base_kMask_b3035: u32 = 0xff800000;

    pub const base_kNumValues_0b9ef: u32 = 1 << Self::base_kSize_88435;

    pub const base_kMax_140e4: u32 = Self::base_kNumValues_0b9ef - 1;
}

pub const base_kSize_dabd3: i32 = 7;

pub const base_kSize_a890c: i32 = 8;

pub const base_kSize_b545f: i32 = 23;

pub const base_kSize_3f5e2: i32 = 16;

impl BitField_i32_4_27 {
    pub const base_kSize_7bdea: i32 = 27;

    pub const base_kMask_f6d81: u32 = (1 << base_kShift_148a0 << Self::base_kSize_7bdea) - (1 << base_kShift_148a0);

    pub const base_kNumValues_749b5: u32 = 1 << Self::base_kSize_7bdea;

    pub const base_kMax_bb5a9: u32 = Self::base_kNumValues_749b5 - 1;
}

pub const base_kSize_9730c: i32 = 6;

pub const base_kSize_00fa4: i32 = 12;

pub const base_kSize_91ca6: i32 = 24;

pub const base_kSize_79d26: i32 = 31;

pub const base_kSize_f1977: i32 = 32;

impl BitField_u32_12_18 {
    pub const base_kSize_dbae3: i32 = 18;

    pub const base_kMask_70702: u32 = (1 << base_kShift_46c08 << Self::base_kSize_dbae3) - (1 << base_kShift_46c08);

    pub const base_kNumValues_5c94c: u32 = 1 << Self::base_kSize_dbae3;

    pub const base_kMax_d61d0: u32 = Self::base_kNumValues_5c94c - 1;
}

pub const base_kSize_5e869: i32 = 15;

pub const base_kSize_254d1: i32 = 26;

impl BitField_u32_6_25 {
    pub const base_kSize_66040: i32 = 25;

    pub const base_kNumValues_2217f: u32 = 1 << Self::base_kSize_66040;

    pub const base_kMax_37b64: u32 = Self::base_kNumValues_2217f - 1;
}

impl BitField_u32_9_21 {
    pub const base_kSize_0ec52: i32 = 21;

    pub const base_kMask_acbe7: u32 = (1 << base_kShift_2d3a5 << Self::base_kSize_0ec52) - (1 << base_kShift_2d3a5);

    pub const base_kNumValues_4174d: u32 = 1 << Self::base_kSize_0ec52;

    pub const base_kMax_4956e: u32 = Self::base_kNumValues_4174d - 1;
}

impl BitField_usize_0_48_usize {
    pub const base_kSize_9e5f8: i32 = 48;

    pub const base_kMask_d4f8b: usize = (1 << base_kShift_185f4 << Self::base_kSize_9e5f8) - (1 << base_kShift_185f4);

    pub const base_kNumValues_ab94a: usize = 1 << Self::base_kSize_9e5f8;

    pub const base_kMax_fa291: usize = Self::base_kNumValues_ab94a - 1;
}

impl BitField_usize_2_62_usize {
    pub const base_kSize_d8e2f: i32 = 62;

    pub const base_kMask_82c0a: usize = 0xfffffffffffffffc;

    pub const base_kNumValues_7ddbb: usize = 1 << Self::base_kSize_d8e2f;

    pub const base_kMax_528cd: usize = Self::base_kNumValues_7ddbb - 1;
}

impl BitField_u16_0_14_u16 {
    pub const base_kSize_517e1: i32 = 14;

    pub const base_kMask_9f484: u16 =
        ((1i32 << base_kShift_185f4 << Self::base_kSize_517e1) - (1 << base_kShift_185f4)) as u16;

    pub const base_kNumValues_a9e2f: u16 = (1i32 << Self::base_kSize_517e1) as u16;

    pub const base_kMax_e0292: u16 = (Self::base_kNumValues_a9e2f as i32 - 1) as u16;

    /// Tells whether the provided value fits into the bit field.
    #[inline]
    pub unsafe fn base_is_valid_u16_58195(value: u16) -> bool {
        (Self::base_to_value_T_14a03(value) as i32 & !(Self::base_kMax_e0292 as i32)) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u16_0391f(value: u16) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u16_58195(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(base_kShift_185f4 as u32) as u16
    }

    #[inline]
    pub unsafe fn base_decode_u16_4acc4(value: u16) -> u16 {
        ((value & Self::base_kMask_9f484) as i32).wrapping_shr(base_kShift_185f4 as u32) as u16
    }
}

impl BitField_Operation_53_5_usize {
    pub const base_kMask_af39f: usize = (1 << base_kShift_0cd97 << base_kSize_cc242) - (1 << base_kShift_0cd97);
}

impl BitField_bool_0_1_u8 {
    pub const base_kMask_b9260: u8 = ((1i32 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4)) as u8;

    pub const base_kMask_78c06: u8 = ((1i32 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4)) as u8;

    #[inline]
    pub unsafe fn base_encode_LanguageMode_ddffa(value: LanguageMode) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(base_kShift_185f4 as u32) as u8
    }
}

impl BitField_bool_0_1 {
    pub const base_kMask_7f9bd: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_e444d: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);
}

impl BitField_bool_0_1_usize {
    pub const base_kMask_c6ccf: usize = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);
}

impl BitField_bool_0_1_u16 {
    pub const base_kMask_75c89: u16 =
        ((1i32 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4)) as u16;
}

impl BitField_bool_1_1_u8 {
    pub const base_kMask_66d35: u8 = ((1i32 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33)) as u8;
}

impl BitField_bool_1_1 {
    pub const base_kMask_abb4b: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);
}

impl BitField_bool_1_1_usize {
    pub const base_kMask_666ab: usize = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);
}

impl BitField_bool_1_1_u16 {
    pub const base_kMask_41bc2: u16 =
        ((1i32 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33)) as u16;
}

impl BitField_bool_10_1 {
    pub const base_kMask_687a2: u32 = (1 << base_kShift_f0bc7 << base_kSize_617bb) - (1 << base_kShift_f0bc7);
}

impl BitField_bool_10_1_u16 {
    pub const base_kMask_67542: u16 =
        ((1i32 << base_kShift_f0bc7 << base_kSize_617bb) - (1 << base_kShift_f0bc7)) as u16;
}

impl BitField_bool_11_1 {
    pub const base_kMask_6d536: u32 = (1 << base_kShift_59609 << base_kSize_617bb) - (1 << base_kShift_59609);
}

impl BitField_bool_11_1_u16 {
    pub const base_kMask_73817: u16 =
        ((1i32 << base_kShift_59609 << base_kSize_617bb) - (1 << base_kShift_59609)) as u16;
}

impl BitField_bool_12_1 {
    pub const base_kMask_30aef: u32 = (1 << base_kShift_46c08 << base_kSize_617bb) - (1 << base_kShift_46c08);

    pub const base_kMask_57f1c: u32 = (1 << base_kShift_46c08 << base_kSize_617bb) - (1 << base_kShift_46c08);
}

impl BitField_bool_13_1 {
    pub const base_kMask_b12a8: u32 = (1 << base_kShift_6949d << base_kSize_617bb) - (1 << base_kShift_6949d);
}

impl BitField_bool_13_1_usize {
    pub const base_kMask_b7b45: usize = (1 << base_kShift_6949d << base_kSize_617bb) - (1 << base_kShift_6949d);
}

impl BitField_bool_14_1 {
    pub const base_kMask_c30cd: u32 = (1 << base_kShift_af837 << base_kSize_617bb) - (1 << base_kShift_af837);
}

impl BitField_bool_15_1 {
    pub const base_kMask_bceab: u32 = (1 << base_kShift_c9e3a << base_kSize_617bb) - (1 << base_kShift_c9e3a);
}

impl BitField_bool_15_1_u16 {
    pub const base_kMask_783fb: u16 =
        ((1i32 << base_kShift_c9e3a << base_kSize_617bb) - (1 << base_kShift_c9e3a)) as u16;
}

impl BitField_bool_16_1 {
    pub const base_kMask_9e95b: u32 = (1 << base_kShift_21828 << base_kSize_617bb) - (1 << base_kShift_21828);
}

impl BitField_bool_17_1 {
    pub const base_kMask_11d7b: u32 = (1 << base_kShift_45334 << base_kSize_617bb) - (1 << base_kShift_45334);
}

impl BitField_bool_18_1 {
    pub const base_kMask_2aca7: u32 = (1 << base_kShift_28f21 << base_kSize_617bb) - (1 << base_kShift_28f21);
}

impl BitField_bool_19_1 {
    pub const base_kMask_01560: u32 = (1 << base_kShift_55e82 << base_kSize_617bb) - (1 << base_kShift_55e82);
}

impl BitField_bool_2_1_u8 {
    pub const base_kMask_4746c: u8 = ((1i32 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8)) as u8;
}

impl BitField_bool_2_1 {
    pub const base_kMask_79836: u32 = (1 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8);

    pub const base_kMask_16930: u32 = (1 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8);

    #[inline]
    pub unsafe fn encode_Nullability(value: Nullability) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(base_kShift_e82a8 as u32)
    }

    #[inline]
    pub unsafe fn update_u32_Nullability(previous: u32, value: Nullability) -> u32 {
        (previous & !Self::base_kMask_16930) | Self::encode_Nullability(value)
    }
}

impl BitField_bool_2_1_u16 {
    pub const base_kMask_8fbdf: u16 =
        ((1i32 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8)) as u16;
}

impl BitField_bool_20_1 {
    pub const base_kMask_411ae: u32 = (1 << base_kShift_195f7 << base_kSize_617bb) - (1 << base_kShift_195f7);
}

impl BitField_bool_21_1 {
    pub const base_kMask_2f521: u32 = (1 << base_kShift_f2d60 << base_kSize_617bb) - (1 << base_kShift_f2d60);
}

impl BitField_bool_22_1 {
    pub const base_kMask_ff123: u32 = (1 << base_kShift_a1b38 << base_kSize_617bb) - (1 << base_kShift_a1b38);
}

impl BitField_bool_23_1 {
    pub const base_kMask_d28f5: u32 = (1 << base_kShift_ac8b2 << base_kSize_617bb) - (1 << base_kShift_ac8b2);
}

impl BitField_bool_24_1 {
    pub const base_kMask_19afd: u32 = (1 << base_kShift_caed2 << base_kSize_617bb) - (1 << base_kShift_caed2);
}

impl BitField_bool_25_1 {
    pub const base_kMask_c768b: u32 = (1 << base_kShift_65137 << base_kSize_617bb) - (1 << base_kShift_65137);
}

impl BitField_bool_26_1 {
    pub const base_kMask_f0dde: u32 = (1 << base_kShift_39a91 << base_kSize_617bb) - (1 << base_kShift_39a91);
}

impl BitField_bool_27_1 {
    pub const base_kMask_d522e: u32 = (1 << base_kShift_5b854 << base_kSize_617bb) - (1 << base_kShift_5b854);
}

impl BitField_bool_28_1 {
    pub const base_kMask_687a3: u32 = (1 << base_kShift_c1c55 << base_kSize_617bb) - (1 << base_kShift_c1c55);
}

impl BitField_bool_29_1 {
    pub const base_kMask_1d1c1: u32 = (1 << base_kShift_445f6 << base_kSize_617bb) - (1 << base_kShift_445f6);
}

impl BitField_bool_3_1_u8 {
    pub const base_kMask_3f4ff: u8 = ((1i32 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c)) as u8;
}

impl BitField_bool_3_1 {
    pub const base_kMask_5ca20: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);

    pub const base_kMask_d0354: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);

    #[inline]
    pub unsafe fn encode_Exactness(value: Exactness) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(base_kShift_26d4c as u32)
    }

    #[inline]
    pub unsafe fn update_u32_Exactness(previous: u32, value: Exactness) -> u32 {
        (previous & !Self::base_kMask_d0354) | Self::encode_Exactness(value)
    }
}

impl BitField_bool_30_1 {
    pub const base_kMask_4f662: u32 = (1 << base_kShift_ef6c2 << base_kSize_617bb) - (1 << base_kShift_ef6c2);

    pub const base_kNumValues_11af6: u32 = 1 << base_kSize_617bb;

    pub const base_kMax_fa009: u32 = Self::base_kNumValues_11af6 - 1;

    #[inline]
    pub unsafe fn is_valid_bool(value: bool) -> bool {
        (Self::base_to_value_T_14a03(value) as u32 & !Self::base_kMax_fa009) == 0
    }
}

impl BitField_bool_31_1 {
    pub const base_kMask_689f1: u32 = 2147483648;
}

impl BitField_bool_4_1_u8 {
    pub const base_kMask_59d4d: u8 = ((1i32 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0)) as u8;
}

impl BitField_bool_4_1 {
    pub const base_kMask_3af7d: u32 = (1 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0);

    pub const base_kMask_db543: u32 = (1 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0);
}

impl BitField_bool_5_1_u8 {
    pub const base_kMask_a00a7: u8 = ((1i32 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77)) as u8;
}

impl BitField_bool_5_1 {
    pub const base_kMask_1b288: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);

    pub const base_kMask_85302: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);

    pub const base_kMask_4eb8e: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);

    #[inline]
    pub unsafe fn encode_ParseRestriction(value: ParseRestriction) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(base_kShift_aba77 as u32)
    }

    #[inline]
    pub unsafe fn update_u32_ParseRestriction(previous: u32, value: ParseRestriction) -> u32 {
        (previous & !Self::base_kMask_4eb8e) | Self::encode_ParseRestriction(value)
    }
}

impl BitField_bool_52_1_usize {
    pub const base_kMask_56101: usize = (1 << base_kShift_615b6 << base_kSize_617bb) - (1 << base_kShift_615b6);
}

impl BitField_bool_53_1_usize {
    pub const base_kMask_c8c08: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);
}

impl BitField_bool_6_1_u8 {
    pub const base_kMask_a2c89: u8 = ((1i32 << base_kShift_1b599 << base_kSize_617bb) - (1 << base_kShift_1b599)) as u8;
}

impl BitField_bool_6_1 {
    pub const base_kMask_f0941: u32 = (1 << base_kShift_1b599 << base_kSize_617bb) - (1 << base_kShift_1b599);
}

impl BitField_bool_7_1_u8 {
    pub const base_kMask_96ccf: u8 = ((1i32 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df)) as u8;
}

impl BitField_bool_7_1 {
    pub const base_kMask_b92b5: u32 = (1 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df);

    pub const base_kMask_2d0da: u32 = (1 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df);
}

impl BitField_bool_8_1 {
    pub const base_kMask_60a10: u32 = (1 << base_kShift_20d63 << base_kSize_617bb) - (1 << base_kShift_20d63);
}

impl BitField_bool_8_1_u16 {
    pub const base_kMask_00557: u16 =
        ((1i32 << base_kShift_20d63 << base_kSize_617bb) - (1 << base_kShift_20d63)) as u16;
}

impl BitField_bool_9_1 {
    pub const base_kMask_fa0a0: u32 = (1 << base_kShift_2d3a5 << base_kSize_617bb) - (1 << base_kShift_2d3a5);
}

impl BitField_bool_9_1_u16 {
    pub const base_kMask_182d1: u16 =
        ((1i32 << base_kShift_2d3a5 << base_kSize_617bb) - (1 << base_kShift_2d3a5)) as u16;
}

impl BitField_i32_0_10 {
    pub const base_kMask_8d526: u32 = (1 << base_kShift_185f4 << base_kSize_e7461) - (1 << base_kShift_185f4);

    pub const base_kNumValues_a760f: u32 = 1 << base_kSize_e7461;

    pub const base_kMax_acc10: u32 = Self::base_kNumValues_a760f - 1;
}

impl BitField_i32_0_11 {
    pub const base_kMask_3b058: u32 = (1 << base_kShift_185f4 << base_kSize_d26d7) - (1 << base_kShift_185f4);

    pub const base_kNumValues_d5bf2: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_4ef19: u32 = Self::base_kNumValues_d5bf2 - 1;
}

impl BitField_i32_0_2 {
    pub const base_kMask_30f76: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_ecef5: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_14419: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_aa27c: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_d9391: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_1488b: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_0f0ab: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_0a542: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kNumValues_75e27: u32 = 1 << base_kSize_94ecc;

    pub const base_kMax_6f39f: u32 = Self::base_kNumValues_75e27 - 1;
}

impl BitField_i32_0_29 {
    pub const base_kMask_01f78: u32 = (1 << base_kShift_185f4 << base_kSize_b3000) - (1 << base_kShift_185f4);

    pub const base_kNumValues_bc4c2: u32 = 1 << base_kSize_b3000;

    pub const base_kMax_433d7: u32 = Self::base_kNumValues_bc4c2 - 1;
}

impl BitField_i32_0_5_u8 {
    pub const base_kMask_37cc6: u8 = ((1i32 << base_kShift_185f4 << base_kSize_cc242) - (1 << base_kShift_185f4)) as u8;

    pub const base_kNumValues_b6c19: u8 = (1i32 << base_kSize_cc242) as u8;

    pub const base_kMax_0845a: u8 = (Self::base_kNumValues_b6c19 as i32 - 1) as u8;

    #[inline]
    pub unsafe fn base_is_valid_i32_32abd(value: i32) -> bool {
        (Self::base_to_value_T_14a03(value) as u8 as i32 & !(Self::base_kMax_0845a as i32)) == 0
    }

    #[inline]
    pub unsafe fn base_encode_i32_d7a86(value: i32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_i32_32abd(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u8 as i32).wrapping_shl(base_kShift_185f4 as u32) as u8
    }
}

impl BitField_i32_0_5 {
    pub const base_kMask_fc50a: u32 = (1 << base_kShift_185f4 << base_kSize_cc242) - (1 << base_kShift_185f4);

    pub const base_kNumValues_dee11: u32 = 1 << base_kSize_cc242;

    pub const base_kMax_7ab95: u32 = Self::base_kNumValues_dee11 - 1;
}

impl BitField_i32_1_20_usize {
    pub const base_kMask_7aeb5: usize = (1 << base_kShift_41d33 << base_kSize_5b207) - (1 << base_kShift_41d33);

    pub const base_kNumValues_72cf5: usize = 1 << base_kSize_5b207;

    pub const base_kMax_77860: usize = Self::base_kNumValues_72cf5 - 1;
}

impl BitField_i32_1_3 {
    pub const base_kMask_04301: u32 = (1 << base_kShift_41d33 << base_kSize_b896d) - (1 << base_kShift_41d33);

    pub const base_kMask_b10d3: u32 = (1 << base_kShift_41d33 << base_kSize_b896d) - (1 << base_kShift_41d33);

    pub const base_kNumValues_9d07c: u32 = 1 << base_kSize_b896d;

    pub const base_kMax_2fada: u32 = Self::base_kNumValues_9d07c - 1;
}

impl BitField_i32_1_30_usize {
    pub const base_kMask_ec6ce: usize = (1 << base_kShift_41d33 << base_kSize_e3208) - (1 << base_kShift_41d33);

    pub const base_kNumValues_5ee94: usize = 1 << base_kSize_e3208;

    pub const base_kMax_eabe0: usize = Self::base_kNumValues_5ee94 - 1;
}

pub const base_kMask_e2ccc: u32 = 0xfffffffe;

impl BitField_i32_10_10 {
    pub const base_kMask_c0ddb: u32 = (1 << base_kShift_f0bc7 << base_kSize_e7461) - (1 << base_kShift_f0bc7);

    pub const base_kNumValues_b019a: u32 = 1 << base_kSize_e7461;

    pub const base_kMax_e17b1: u32 = Self::base_kNumValues_b019a - 1;
}

impl BitField_i32_10_11 {
    pub const base_kMask_6b0aa: u32 = (1 << base_kShift_f0bc7 << base_kSize_d26d7) - (1 << base_kShift_f0bc7);

    pub const base_kNumValues_5b925: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_35ccf: u32 = Self::base_kNumValues_5b925 - 1;
}

impl BitField_i32_10_20 {
    pub const base_kMask_7f76e: u32 = (1 << base_kShift_f0bc7 << base_kSize_5b207) - (1 << base_kShift_f0bc7);

    pub const base_kNumValues_a4b89: u32 = 1 << base_kSize_5b207;

    pub const base_kMax_ad7df: u32 = Self::base_kNumValues_a4b89 - 1;
}

impl BitField_i32_10_4 {
    pub const base_kMask_c2640: u32 = (1 << base_kShift_f0bc7 << base_kSize_f8771) - (1 << base_kShift_f0bc7);

    pub const base_kNumValues_ce812: u32 = 1 << base_kSize_f8771;

    pub const base_kMax_5f660: u32 = Self::base_kNumValues_ce812 - 1;
}

impl BitField_i32_16_10_usize {
    pub const base_kMask_437e0: usize = (1 << base_kShift_21828 << base_kSize_e7461) - (1 << base_kShift_21828);

    pub const base_kNumValues_de1a6: usize = 1 << base_kSize_e7461;

    pub const base_kMax_6bda3: usize = Self::base_kNumValues_de1a6 - 1;
}

impl BitField_i32_2_28 {
    pub const base_kMask_bce87: u32 = (1 << base_kShift_e82a8 << base_kSize_7bbed) - (1 << base_kShift_e82a8);

    pub const base_kNumValues_f679d: u32 = 1 << base_kSize_7bbed;

    pub const base_kMax_fbd7a: u32 = Self::base_kNumValues_f679d - 1;
}

impl BitField_i32_21_10_usize {
    pub const base_kMask_55b2e: usize = (1 << base_kShift_f2d60 << base_kSize_e7461) - (1 << base_kShift_f2d60);

    pub const base_kNumValues_80d7d: usize = 1 << base_kSize_e7461;

    pub const base_kMax_ed871: usize = Self::base_kNumValues_80d7d - 1;
}

impl BitField_i32_23_2 {
    pub const base_kMask_a34b8: u32 = (1 << base_kShift_ac8b2 << base_kSize_94ecc) - (1 << base_kShift_ac8b2);

    pub const base_kNumValues_94292: u32 = 1 << base_kSize_94ecc;

    pub const base_kMax_31ec6: u32 = Self::base_kNumValues_94292 - 1;
}

impl BitField_i32_25_7 {
    pub const base_kMask_6683e: u32 = 0xfe000000;

    pub const base_kNumValues_192e4: u32 = 1 << base_kSize_dabd3;

    pub const base_kMax_ba96d: u32 = Self::base_kNumValues_192e4 - 1;
}

impl BitField_i32_26_8_usize {
    pub const base_kMask_6dded: usize = (1 << base_kShift_39a91 << base_kSize_a890c) - (1 << base_kShift_39a91);

    pub const base_kNumValues_897ff: usize = 1 << base_kSize_a890c;

    pub const base_kMax_8048b: usize = Self::base_kNumValues_897ff - 1;
}

pub const base_kMask_06b60: u32 = 3758096384;

impl BitField_i32_3_23 {
    pub const base_kMask_c1bf9: u32 = (1 << base_kShift_26d4c << base_kSize_b545f) - (1 << base_kShift_26d4c);

    pub const base_kNumValues_cfc45: u32 = 1 << base_kSize_b545f;

    pub const base_kMax_05726: u32 = Self::base_kNumValues_cfc45 - 1;
}

pub const base_kMask_04581: u32 = 0xfffffff8;

impl BitField_i32_31_16_usize {
    pub const base_kMask_6937b: usize = (1 << base_kShift_b0fcb << base_kSize_3f5e2) - (1 << base_kShift_b0fcb);

    pub const base_kNumValues_9c4ce: usize = 1 << base_kSize_3f5e2;

    pub const base_kMax_5642b: usize = Self::base_kNumValues_9c4ce - 1;
}

impl BitField_i32_4_20 {
    pub const base_kMask_f492f: u32 = (1 << base_kShift_148a0 << base_kSize_5b207) - (1 << base_kShift_148a0);

    pub const base_kNumValues_4f6cf: u32 = 1 << base_kSize_5b207;

    pub const base_kMax_753e4: u32 = Self::base_kNumValues_4f6cf - 1;
}

pub const base_kMask_d2c8d: u32 = 0xfffffff0;

impl BitField_i32_4_3 {
    pub const base_kMask_f0c0c: u32 = (1 << base_kShift_148a0 << base_kSize_b896d) - (1 << base_kShift_148a0);

    pub const base_kNumValues_41092: u32 = 1 << base_kSize_b896d;

    pub const base_kMax_da456: u32 = Self::base_kNumValues_41092 - 1;
}

impl BitField_i32_5_4 {
    pub const base_kMask_276eb: u32 = (1 << base_kShift_aba77 << base_kSize_f8771) - (1 << base_kShift_aba77);

    pub const base_kNumValues_44dd9: u32 = 1 << base_kSize_f8771;

    pub const base_kMax_6fa8b: u32 = Self::base_kNumValues_44dd9 - 1;
}

impl BitField_i32_5_5 {
    pub const base_kMask_b388e: u32 = (1 << base_kShift_aba77 << base_kSize_cc242) - (1 << base_kShift_aba77);

    pub const base_kNumValues_10d1f: u32 = 1 << base_kSize_cc242;

    pub const base_kMax_29f41: u32 = Self::base_kNumValues_10d1f - 1;
}

impl BitField_i32_50_3_usize {
    pub const base_kMask_c183b: usize = (1 << base_kShift_8e83e << base_kSize_b896d) - (1 << base_kShift_8e83e);

    pub const base_kNumValues_4db56: usize = 1 << base_kSize_b896d;

    pub const base_kMax_a03ab: usize = Self::base_kNumValues_4db56 - 1;
}

impl BitField_i32_6_6 {
    pub const base_kMask_78bf0: u32 = (1 << base_kShift_1b599 << base_kSize_9730c) - (1 << base_kShift_1b599);

    pub const base_kNumValues_42b34: u32 = 1 << base_kSize_9730c;

    pub const base_kMax_bf122: u32 = Self::base_kNumValues_42b34 - 1;
}

impl BitField_i32_7_3 {
    pub const base_kMask_b12ae: u32 = (1 << base_kShift_0b8df << base_kSize_b896d) - (1 << base_kShift_0b8df);

    pub const base_kNumValues_0b1fa: u32 = 1 << base_kSize_b896d;

    pub const base_kMax_2ff5a: u32 = Self::base_kNumValues_0b1fa - 1;
}

impl BitField_i32_8_6 {
    pub const base_kMask_95197: u32 = (1 << base_kShift_20d63 << base_kSize_9730c) - (1 << base_kShift_20d63);

    pub const base_kNumValues_872b4: u32 = 1 << base_kSize_9730c;

    pub const base_kMax_3c8bb: u32 = Self::base_kNumValues_872b4 - 1;
}

impl BitField_Utf8Variant_0_3 {
    pub const base_kMask_5d8c1: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);
}

impl BitField_u8_0_1_usize {
    pub const base_kMask_e9e87: usize = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kNumValues_6ac78: usize = 1 << base_kSize_617bb;

    pub const base_kMax_21f90: usize = Self::base_kNumValues_6ac78 - 1;
}

impl BitField_u8_0_8_u16 {
    pub const base_kMask_ca3d4: u16 =
        ((1i32 << base_kShift_185f4 << base_kSize_a890c) - (1 << base_kShift_185f4)) as u16;
}

impl BitField_u8_14_6 {
    pub const base_kMask_3125d: u32 = (1 << base_kShift_af837 << base_kSize_9730c) - (1 << base_kShift_af837);

    pub const base_kNumValues_59dc3: u32 = 1 << base_kSize_9730c;

    pub const base_kMax_a02ea: u32 = Self::base_kNumValues_59dc3 - 1;

    #[inline]
    pub unsafe fn update_u32_u8(previous: u32, value: u8) -> u32 {
        (previous & !Self::base_kMask_3125d)
            | Self::base_encode_u8_0ad4d::<{ Self::base_kMax_a02ea }, { base_kShift_af837 }>(value)
    }
}

impl BitField_u8_26_6 {
    pub const base_kMask_895cb: u32 = 0xfc000000;

    pub const base_kNumValues_2574a: u32 = 1 << base_kSize_9730c;

    pub const base_kMax_6d9b1: u32 = Self::base_kNumValues_2574a - 1;
}

impl BitField_u8_3_5_u8 {
    pub const base_kMask_aaad7: u8 = ((1i32 << base_kShift_26d4c << base_kSize_cc242) - (1 << base_kShift_26d4c)) as u8;

    pub const base_kNumValues_10c00: u8 = (1i32 << base_kSize_cc242) as u8;

    pub const base_kMax_1e9e4: u8 = (Self::base_kNumValues_10c00 as i32 - 1) as u8;

    #[inline]
    pub unsafe fn base_is_valid_u8_35e67(value: u8) -> bool {
        (Self::base_to_value_T_14a03(value) as i32 & !(Self::base_kMax_1e9e4 as i32)) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u8_2e04c(value: u8) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u8_35e67(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(base_kShift_26d4c as u32) as u8
    }

    #[inline]
    pub unsafe fn update_u8(previous: u8, value: u8) -> u8 {
        (previous & !Self::base_kMask_aaad7) | Self::base_encode_u8_2e04c(value)
    }
}

impl BitField_u8_48_2_usize {
    pub const base_kMask_183d9: usize = (1 << base_kShift_490fa << base_kSize_94ecc) - (1 << base_kShift_490fa);

    pub const base_kNumValues_707f8: usize = 1 << base_kSize_94ecc;

    pub const base_kMax_b03df: usize = Self::base_kNumValues_707f8 - 1;
}

impl BitField_u8_48_8_usize {
    pub const base_kMask_e0ece: usize = (1 << base_kShift_490fa << base_kSize_a890c) - (1 << base_kShift_490fa);
}

impl BitField_u8_50_1_usize {
    pub const base_kMask_3e57a: usize = (1 << base_kShift_8e83e << base_kSize_617bb) - (1 << base_kShift_8e83e);

    pub const base_kNumValues_49c20: usize = 1 << base_kSize_617bb;

    pub const base_kMax_db20a: usize = Self::base_kNumValues_49c20 - 1;
}

impl BitField_u32_0_12 {
    pub const base_kMask_4fe2a: u32 = (1 << base_kShift_185f4 << base_kSize_00fa4) - (1 << base_kShift_185f4);

    pub const base_kNumValues_1a359: u32 = 1 << base_kSize_00fa4;

    pub const base_kMax_378a5: u32 = Self::base_kNumValues_1a359 - 1;
}

impl BitField_u32_0_24 {
    pub const base_kMask_5144a: u32 = (1 << base_kShift_185f4 << base_kSize_91ca6) - (1 << base_kShift_185f4);

    pub const base_kNumValues_94b4d: u32 = 1 << base_kSize_91ca6;

    pub const base_kMax_5faab: u32 = Self::base_kNumValues_94b4d - 1;
}

impl BitField_u32_0_29 {
    pub const base_kMask_1006c: u32 = (1 << base_kShift_185f4 << base_kSize_b3000) - (1 << base_kShift_185f4);

    pub const base_kNumValues_3413c: u32 = 1 << base_kSize_b3000;

    pub const base_kMax_14cac: u32 = Self::base_kNumValues_3413c - 1;
}

impl BitField_u32_0_3_u8 {
    pub const base_kMask_94db8: u8 = ((1i32 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4)) as u8;

    pub const base_kMask_b70f5: u8 = ((1i32 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4)) as u8;

    pub const base_kNumValues_efba5: u8 = (1i32 << base_kSize_b896d) as u8;

    pub const base_kMax_ab125: u8 = (Self::base_kNumValues_efba5 as i32 - 1) as u8;

    #[inline]
    pub unsafe fn update_u8_u32(previous: u8, value: u32) -> u8 {
        (previous & !Self::base_kMask_94db8) | Self::base_encode_u32_947c9::<{ Self::base_kMax_ab125 }>(value)
    }
}

impl BitField_u32_0_30 {
    pub const base_kMask_7d606: u32 = (1 << base_kShift_185f4 << base_kSize_e3208) - (1 << base_kShift_185f4);

    pub const base_kNumValues_b499e: u32 = 1 << base_kSize_e3208;

    pub const base_kMax_bec4f: u32 = Self::base_kNumValues_b499e - 1;
}

impl BitField_u32_0_30_usize {
    pub const base_kMask_e630d: usize = (1 << base_kShift_185f4 << base_kSize_e3208) - (1 << base_kShift_185f4);

    pub const base_kNumValues_405ef: usize = 1 << base_kSize_e3208;

    pub const base_kMax_7591b: usize = Self::base_kNumValues_405ef - 1;
}

impl BitField_u32_0_31 {
    pub const base_kMask_845df: u32 = (1 << base_kShift_185f4 << base_kSize_79d26) - (1 << base_kShift_185f4);

    pub const base_kNumValues_feb72: u32 = 1 << base_kSize_79d26;

    pub const base_kMax_03cf6: u32 = Self::base_kNumValues_feb72 - 1;
}

impl BitField_u32_0_32_usize {
    pub const base_kMask_e29d0: usize = (1 << base_kShift_185f4 << base_kSize_f1977) - (1 << base_kShift_185f4);
}

impl BitField_u32_0_4 {
    pub const base_kMask_9da71: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);

    pub const base_kNumValues_20780: u32 = 1 << base_kSize_f8771;

    pub const base_kMax_61576: u32 = Self::base_kNumValues_20780 - 1;
}

impl BitField_u32_0_7_u8 {
    pub const base_kMask_27592: u8 = ((1i32 << base_kShift_185f4 << base_kSize_dabd3) - (1 << base_kShift_185f4)) as u8;

    pub const base_kNumValues_8a765: u8 = (1i32 << base_kSize_dabd3) as u8;

    pub const base_kMax_6715a: u8 = (Self::base_kNumValues_8a765 as i32 - 1) as u8;
}

impl BitField_u32_1_30 {
    pub const base_kMask_b2043: u32 = (1 << base_kShift_41d33 << base_kSize_e3208) - (1 << base_kShift_41d33);

    pub const base_kNumValues_08920: u32 = 1 << base_kSize_e3208;

    pub const base_kMax_04e7e: u32 = Self::base_kNumValues_08920 - 1;
}

impl BitField_u32_11_20 {
    pub const base_kMask_62d40: u32 = (1 << base_kShift_59609 << base_kSize_5b207) - (1 << base_kShift_59609);

    pub const base_kNumValues_3dde6: u32 = 1 << base_kSize_5b207;

    pub const base_kMax_42a39: u32 = Self::base_kNumValues_3dde6 - 1;
}

impl BitField_u32_13_5 {
    pub const base_kMask_c0205: u32 = (1 << base_kShift_6949d << base_kSize_cc242) - (1 << base_kShift_6949d);

    pub const base_kNumValues_e454a: u32 = 1 << base_kSize_cc242;

    pub const base_kMax_a7d6e: u32 = Self::base_kNumValues_e454a - 1;
}

impl BitField_u32_15_15 {
    pub const base_kMask_3dab7: u32 = (1 << base_kShift_c9e3a << base_kSize_5e869) - (1 << base_kShift_c9e3a);

    pub const base_kNumValues_bccac: u32 = 1 << base_kSize_5e869;

    pub const base_kMax_607ab: u32 = Self::base_kNumValues_bccac - 1;
}

impl BitField_u32_16_16 {
    pub const base_kMask_30ead: u32 = 0xffff0000;

    pub const base_kNumValues_349be: u32 = 1 << base_kSize_3f5e2;

    pub const base_kMax_35393: u32 = Self::base_kNumValues_349be - 1;
}

impl BitField_u32_19_11 {
    pub const base_kMask_987e2: u32 = (1 << base_kShift_55e82 << base_kSize_d26d7) - (1 << base_kShift_55e82);

    pub const base_kNumValues_bf5ec: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_65802: u32 = Self::base_kNumValues_bf5ec - 1;
}

impl BitField_u32_2_24 {
    pub const base_kMask_54376: u32 = (1 << base_kShift_e82a8 << base_kSize_91ca6) - (1 << base_kShift_e82a8);
}

impl BitField_u32_2_29 {
    pub const base_kMask_80ef9: u32 = (1 << base_kShift_e82a8 << base_kSize_b3000) - (1 << base_kShift_e82a8);

    pub const base_kNumValues_3546a: u32 = 1 << base_kSize_b3000;

    pub const base_kMax_ff26d: u32 = Self::base_kNumValues_3546a - 1;
}

pub const base_kMask_faa4e: u32 = 0xfffffffc;

impl BitField_u32_24_4 {
    pub const base_kMask_6f0fe: u32 = (1 << base_kShift_caed2 << base_kSize_f8771) - (1 << base_kShift_caed2);

    pub const base_kNumValues_4f0ca: u32 = 1 << base_kSize_f8771;

    pub const base_kMax_68d52: u32 = Self::base_kNumValues_4f0ca - 1;
}

impl BitField_u32_28_4 {
    pub const base_kMask_904db: u32 = 0xf0000000;

    pub const base_kNumValues_561ca: u32 = 1 << base_kSize_f8771;

    pub const base_kMax_1fbde: u32 = Self::base_kNumValues_561ca - 1;
}

impl BitField_u32_3_32_usize {
    pub const base_kMask_703bd: usize = (1 << base_kShift_26d4c << base_kSize_f1977) - (1 << base_kShift_26d4c);
}

pub const base_kMask_9baf1: u32 = 3221225472;

impl BitField_u32_30_30_usize {
    pub const base_kMask_cbcbe: usize = (1 << base_kShift_ef6c2 << base_kSize_e3208) - (1 << base_kShift_ef6c2);

    pub const base_kNumValues_067d9: usize = 1 << base_kSize_e3208;

    pub const base_kMax_9845e: usize = Self::base_kNumValues_067d9 - 1;
}

impl BitField_u32_32_20_usize {
    pub const base_kMask_ff71a: usize = (1 << base_kShift_07636 << base_kSize_5b207) - (1 << base_kShift_07636);
}

impl BitField_u32_5_26 {
    pub const base_kMask_1f547: u32 = (1 << base_kShift_aba77 << base_kSize_254d1) - (1 << base_kShift_aba77);

    pub const base_kNumValues_60c40: u32 = 1 << base_kSize_254d1;

    pub const base_kMax_25d48: u32 = Self::base_kNumValues_60c40 - 1;
}

impl BitField_u32_52_11_usize {
    pub const base_kMask_b2b37: usize = (1 << base_kShift_615b6 << base_kSize_d26d7) - (1 << base_kShift_615b6);
}

impl BitField_u32_53_8_usize {
    pub const base_kMask_27d30: usize = (1 << base_kShift_0cd97 << base_kSize_a890c) - (1 << base_kShift_0cd97);

    pub const base_kNumValues_550c9: usize = 1 << base_kSize_a890c;

    pub const base_kMax_4ac3b: usize = Self::base_kNumValues_550c9 - 1;

    #[inline]
    pub unsafe fn update_usize_u32(previous: usize, value: u32) -> usize {
        (previous & !Self::base_kMask_27d30)
            | Self::base_encode_u32_3f161::<{ Self::base_kMax_4ac3b }, { base_kShift_0cd97 }>(value)
    }
}

impl BitField_u32_6_11 {
    pub const base_kMask_e7015: u32 = (1 << base_kShift_1b599 << base_kSize_d26d7) - (1 << base_kShift_1b599);

    pub const base_kNumValues_1ad77: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_8d940: u32 = Self::base_kNumValues_1ad77 - 1;
}

impl BitField_u32_6_3 {
    pub const base_kMask_9ccf6: u32 = (1 << base_kShift_1b599 << base_kSize_b896d) - (1 << base_kShift_1b599);

    pub const base_kMask_31512: u32 = (1 << base_kShift_1b599 << base_kSize_b896d) - (1 << base_kShift_1b599);

    pub const base_kNumValues_5f4b0: u32 = 1 << base_kSize_b896d;

    pub const base_kMax_af863: u32 = Self::base_kNumValues_5f4b0 - 1;
}

impl BitField_u32_7_16 {
    pub const base_kMask_5201c: u32 = (1 << base_kShift_0b8df << base_kSize_3f5e2) - (1 << base_kShift_0b8df);

    pub const base_kNumValues_74d31: u32 = 1 << base_kSize_3f5e2;

    pub const base_kMax_21e9e: u32 = Self::base_kNumValues_74d31 - 1;
}

impl BitField_u32_7_23 {
    pub const base_kMask_b6bd9: u32 = (1 << base_kShift_0b8df << base_kSize_b545f) - (1 << base_kShift_0b8df);

    pub const base_kNumValues_d2d71: u32 = 1 << base_kSize_b545f;

    pub const base_kMax_377b5: u32 = Self::base_kNumValues_d2d71 - 1;
}

impl BitField_u32_8_23 {
    pub const base_kMask_250bf: u32 = (1 << base_kShift_20d63 << base_kSize_b545f) - (1 << base_kShift_20d63);

    pub const base_kNumValues_33510: u32 = 1 << base_kSize_b545f;

    pub const base_kMax_feedb: u32 = Self::base_kNumValues_33510 - 1;
}

pub const base_kMask_65ab0: u32 = 0xffffff00;

impl BitField_u32_9_10 {
    pub const base_kMask_a5a8c: u32 = (1 << base_kShift_2d3a5 << base_kSize_e7461) - (1 << base_kShift_2d3a5);

    pub const base_kNumValues_47caa: u32 = 1 << base_kSize_e7461;

    pub const base_kMax_b1160: u32 = Self::base_kNumValues_47caa - 1;
}

impl BitField_usize_0_15 {
    pub const base_kMask_986d6: u32 = (1 << base_kShift_185f4 << base_kSize_5e869) - (1 << base_kShift_185f4);

    pub const base_kNumValues_3dc62: u32 = 1 << base_kSize_5e869;

    pub const base_kMax_8a54f: u32 = Self::base_kNumValues_3dc62 - 1;
}

impl BitField_usize_0_16 {
    pub const base_kMask_a8e3d: u32 = (1 << base_kShift_185f4 << base_kSize_3f5e2) - (1 << base_kShift_185f4);

    pub const base_kNumValues_d70ea: u32 = 1 << base_kSize_3f5e2;

    pub const base_kMax_c8311: u32 = Self::base_kNumValues_d70ea - 1;
}

impl BitField_usize_0_26 {
    pub const base_kMask_09d24: u32 = (1 << base_kShift_185f4 << base_kSize_254d1) - (1 << base_kShift_185f4);

    pub const base_kNumValues_d9736: u32 = 1 << base_kSize_254d1;

    pub const base_kMax_cd687: u32 = Self::base_kNumValues_d9736 - 1;
}

impl BitField_usize_0_8 {
    pub const base_kMask_3819d: u32 = (1 << base_kShift_185f4 << base_kSize_a890c) - (1 << base_kShift_185f4);

    pub const base_kNumValues_998fe: u32 = 1 << base_kSize_a890c;

    pub const base_kMax_446dd: u32 = Self::base_kNumValues_998fe - 1;
}

impl BitField_usize_1_15_u16 {
    pub const base_kMask_365cc: u16 =
        ((1i32 << base_kShift_41d33 << base_kSize_5e869) - (1 << base_kShift_41d33)) as u16;

    pub const base_kNumValues_03477: u16 = (1i32 << base_kSize_5e869) as u16;

    pub const base_kMax_3ca1b: u16 = (Self::base_kNumValues_03477 as i32 - 1) as u16;

    #[inline]
    pub unsafe fn base_is_valid_usize_29af9(value: usize) -> bool {
        (Self::base_to_value_T_14a03(value) as u16 as i32 & !(Self::base_kMax_3ca1b as i32)) == 0
    }

    #[inline]
    pub unsafe fn base_encode_usize_114db(value: usize) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_usize_29af9(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u16 as i32).wrapping_shl(base_kShift_41d33 as u32) as u16
    }

    #[inline]
    pub unsafe fn base_decode_u16_ccdd1(value: u16) -> usize {
        ((value & Self::base_kMask_365cc) as i32).wrapping_shr(base_kShift_41d33 as u32) as usize
    }
}

impl BitField_usize_16_16_usize {
    pub const base_kMask_992f2: usize = (1 << base_kShift_21828 << base_kSize_3f5e2) - (1 << base_kShift_21828);

    pub const base_kNumValues_753ee: usize = 1 << base_kSize_3f5e2;

    pub const base_kMax_c2d23: usize = Self::base_kNumValues_753ee - 1;
}

impl BitField_usize_24_6 {
    pub const base_kMask_380fc: u32 = (1 << base_kShift_caed2 << base_kSize_9730c) - (1 << base_kShift_caed2);

    pub const base_kNumValues_0c4a1: u32 = 1 << base_kSize_9730c;

    pub const base_kMax_b4041: u32 = Self::base_kNumValues_0c4a1 - 1;
}

impl BitField_usize_3_61_usize {
    pub const base_kMask_8cb5c: usize = 0xfffffffffffffff8;
}

impl BitField_usize_8_16 {
    pub const base_kMask_5d018: u32 = (1 << base_kShift_20d63 << base_kSize_3f5e2) - (1 << base_kShift_20d63);

    pub const base_kNumValues_adc5f: u32 = 1 << base_kSize_3f5e2;

    pub const base_kMax_ea57f: u32 = Self::base_kNumValues_adc5f - 1;
}

impl BitField_u16_19_11 {
    pub const base_kMask_0e0d5: u32 = (1 << base_kShift_55e82 << base_kSize_d26d7) - (1 << base_kShift_55e82);

    pub const base_kNumValues_e0a60: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_81dd5: u32 = Self::base_kNumValues_e0a60 - 1;

    #[inline]
    pub unsafe fn base_is_valid_u16_88f71(value: u16) -> bool {
        (Self::base_to_value_T_14a03(value) as u32 & !Self::base_kMax_81dd5) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u16_e51be(value: u16) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u16_88f71(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(base_kShift_55e82 as u32)
    }
}

impl BitField_u16_2_16 {
    pub const base_kMask_38e72: u32 = (1 << base_kShift_e82a8 << base_kSize_3f5e2) - (1 << base_kShift_e82a8);
}

impl BitField_PromiseState_0_2 {
    pub const base_kMask_0f890: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_a891e: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_fa8de: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_83093: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_addfc: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_697ef: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);
}

impl BitField_SideEffectType_2_2 {
    pub const base_kMask_e64d5: u32 = (1 << base_kShift_e82a8 << base_kSize_94ecc) - (1 << base_kShift_e82a8);

    pub const base_kMask_255a7: u32 = (1 << base_kShift_e82a8 << base_kSize_94ecc) - (1 << base_kShift_e82a8);

    pub const base_kMask_15a0f: u32 = (1 << base_kShift_e82a8 << base_kSize_94ecc) - (1 << base_kShift_e82a8);
}

impl BitField_SideEffectType_4_2 {
    pub const base_kMask_7d49d: u32 = (1 << base_kShift_148a0 << base_kSize_94ecc) - (1 << base_kShift_148a0);

    pub const base_kMask_a5591: u32 = (1 << base_kShift_148a0 << base_kSize_94ecc) - (1 << base_kShift_148a0);
}

impl BitField_ImmutableFlag_5_1 {
    pub const base_kMask_c90ef: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);
}

impl BitField_ResizableFlag_4_1 {
    pub const base_kMask_717f3: u32 = (1 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0);
}

impl BitField_SharedFlag_29_1 {
    pub const base_kMask_315b9: u32 = (1 << base_kShift_445f6 << base_kSize_617bb) - (1 << base_kShift_445f6);
}

impl BitField_SharedFlag_3_1 {
    pub const base_kMask_64b85: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);
}

impl BitField_SharedFlag_5_1 {
    pub const base_kMask_2d702: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);
}

impl EscapeKindField {
    pub const base_kMask_e6e2d: u8 = ((1i32 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4)) as u8;

    pub const base_kMask_38102: u8 = ((1i32 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4)) as u8;
}

impl BitField_AbortReason_53_7_usize {
    pub const base_kMask_75e14: usize = (1 << base_kShift_0cd97 << base_kSize_dabd3) - (1 << base_kShift_0cd97);

    pub const base_kMask_4b0e3: usize = (1 << base_kShift_0cd97 << base_kSize_dabd3) - (1 << base_kShift_0cd97);
}

impl BitField_AllocationType_53_4_usize {
    pub const base_kMask_11c32: usize = (1 << base_kShift_0cd97 << base_kSize_f8771) - (1 << base_kShift_0cd97);

    pub const base_kMask_22fc2: usize = (1 << base_kShift_0cd97 << base_kSize_f8771) - (1 << base_kShift_0cd97);
}

impl BitField_NodeType_0_6 {
    pub const base_kMask_2c06c: u32 = (1 << base_kShift_185f4 << base_kSize_9730c) - (1 << base_kShift_185f4);

    pub const base_kMask_11a0e: u32 = (1 << base_kShift_185f4 << base_kSize_9730c) - (1 << base_kShift_185f4);
}

impl BitField_AtomicMemoryOrder_27_1 {
    pub const base_kMask_d5a15: u32 = (1 << base_kShift_5b854 << base_kSize_617bb) - (1 << base_kShift_5b854);
}

impl BitField_BailoutReason_18_4 {
    pub const base_kMask_41869: u32 = (1 << base_kShift_28f21 << base_kSize_f8771) - (1 << base_kShift_28f21);
}

impl BitField_Builtin_8_20 {
    pub const base_kMask_b185a: u32 = (1 << base_kShift_20d63 << base_kSize_5b207) - (1 << base_kShift_20d63);
}

impl BitField_CachedTieringDecision_4_3_u8 {
    pub const base_kMask_8c05f: u8 = ((1i32 << base_kShift_148a0 << base_kSize_b896d) - (1 << base_kShift_148a0)) as u8;
}

impl BitField_SpreadPosition_7_2 {
    pub const base_kMask_4a048: u32 = (1 << base_kShift_0b8df << base_kSize_94ecc) - (1 << base_kShift_0b8df);
}

impl BitField_CallFeedbackContent_2_1 {
    pub const base_kMask_1da1c: u32 = (1 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8);

    pub const base_kMask_74831: u32 = (1 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8);

    pub const base_kMask_24c14: u32 = (1 << base_kShift_e82a8 << base_kSize_617bb) - (1 << base_kShift_e82a8);
}

impl BitField_CodeType_29_2 {
    pub const base_kMask_24b26: u32 = (1 << base_kShift_445f6 << base_kSize_94ecc) - (1 << base_kShift_445f6);
}

impl BitField_CodeKind_0_4 {
    pub const base_kMask_1c511: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);

    pub const base_kMask_a36e6: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);

    pub const base_kMask_d6734: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);

    pub const base_kMask_b5ef6: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);
}

impl BitField_FastIterableState_0_2 {
    pub const base_kMask_1152d: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_14d5b: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_33bde: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_c29f6: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_714e9: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);

    pub const base_kMask_17548: u32 = (1 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4);
}

impl BitField_DisposableStackState_0_1 {
    pub const base_kMask_4a742: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_a3ce0: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_d3c2c: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_e6112: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_f47a7: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_b80cf: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);

    pub const base_kMask_87d7a: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);
}

impl DisposeHintBit {
    pub const base_kMask_2b825: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);

    pub const base_kMask_04b09: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);

    pub const base_kMask_dbedb: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);

    pub const base_kMask_92288: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);
}

impl BitField_ElementsKind_2_6_u8 {
    pub const base_kMask_02778: u8 = ((1i32 << base_kShift_e82a8 << base_kSize_9730c) - (1 << base_kShift_e82a8)) as u8;
}

impl BitField_ElementsKind_4_3 {
    pub const base_kMask_0e066: u32 = (1 << base_kShift_148a0 << base_kSize_b896d) - (1 << base_kShift_148a0);
}

impl BitField_ExternalArrayType_53_4_usize {
    pub const base_kMask_a207e: usize = (1 << base_kShift_0cd97 << base_kSize_f8771) - (1 << base_kShift_0cd97);
}

impl BitField_Encoding_14_2_usize {
    pub const base_kMask_fcdac: usize = (1 << base_kShift_af837 << base_kSize_94ecc) - (1 << base_kShift_af837);
}

impl BitField_FunctionKind_0_5 {
    pub const base_kMask_ab845: u32 = (1 << base_kShift_185f4 << base_kSize_cc242) - (1 << base_kShift_185f4);

    pub const base_kMask_eb331: u32 = (1 << base_kShift_185f4 << base_kSize_cc242) - (1 << base_kShift_185f4);
}

impl BitField_FunctionKind_16_5 {
    pub const base_kMask_033e6: u32 = (1 << base_kShift_21828 << base_kSize_cc242) - (1 << base_kShift_21828);
}

impl BitField_FunctionSyntaxKind_7_3 {
    pub const base_kMask_c13f7: u32 = (1 << base_kShift_0b8df << base_kSize_b896d) - (1 << base_kShift_0b8df);
}

impl BitField_State_0_2_u8 {
    pub const base_kMask_45a45: u8 = ((1i32 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4)) as u8;

    #[inline]
    pub unsafe fn update_State(previous: u8, value: GlobalHandles_Node_State) -> u8 {
        (previous & !Self::base_kMask_45a45) | Self::base_encode_T_c45f1(value)
    }
}

impl BitField_CatchPrediction_0_3 {
    pub const base_kMask_4bd1d: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);

    pub const base_kMask_c3347: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);

    pub const base_kMask_38f3c: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);
}

impl BitField_HoleCheckMode_12_1 {
    pub const base_kMask_02750: u32 = (1 << base_kShift_46c08 << base_kSize_617bb) - (1 << base_kShift_46c08);
}

impl BitField_InitializationFlag_12_1_u16 {
    pub const base_kMask_35833: u16 =
        ((1i32 << base_kShift_46c08 << base_kSize_617bb) - (1 << base_kShift_46c08)) as u16;
}

impl BitField_InitializationFlag_4_1 {
    pub const base_kMask_73e1a: u32 = (1 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0);
}

impl BitField_InstanceType_20_12 {
    pub const base_kMask_6099e: u32 = 0xfff00000;
}

impl BitField_InstanceType_8_12 {
    pub const base_kMask_3874c: u32 = (1 << base_kShift_20d63 << base_kSize_00fa4) - (1 << base_kShift_20d63);
}

impl BitField_IsStaticFlag_14_1_u16 {
    pub const base_kMask_1bbd5: u16 =
        ((1i32 << base_kShift_af837 << base_kSize_617bb) - (1 << base_kShift_af837)) as u16;
}

impl BitField_IsStaticFlag_23_1 {
    pub const base_kMask_9ad22: u32 = (1 << base_kShift_ac8b2 << base_kSize_617bb) - (1 << base_kShift_ac8b2);
}

impl BitField_DateTimeStyle_3_3 {
    pub const base_kMask_f2c9f: u32 = (1 << base_kShift_26d4c << base_kSize_b896d) - (1 << base_kShift_26d4c);
}

impl BitField_DateTimeStyle_6_3 {
    pub const base_kMask_c1608: u32 = (1 << base_kShift_1b599 << base_kSize_b896d) - (1 << base_kShift_1b599);
}

impl BitField_HourCycle_0_3 {
    pub const base_kMask_8aceb: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);

    pub const base_kMask_5d0cf: u32 = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);
}

impl BitField_LanguageDisplay_3_1 {
    pub const base_kMask_42872: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);

    pub const base_kMask_0d978: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);

    pub const base_kMask_bf821: u32 = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);
}

impl BitField_Display_4_1 {
    pub const base_kMask_8d966: u32 = (1 << base_kShift_148a0 << base_kSize_617bb) - (1 << base_kShift_148a0);
}

impl BitField_Display_5_1 {
    pub const base_kMask_ad896: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);

    pub const base_kMask_75b76: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);
}

impl BitField_Display_6_1 {
    pub const base_kMask_6cff7: u32 = (1 << base_kShift_1b599 << base_kSize_617bb) - (1 << base_kShift_1b599);
}

impl BitField_Display_7_1 {
    pub const base_kMask_20240: u32 = (1 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df);
}

impl BitField_Display_8_1 {
    pub const base_kMask_1ab67: u32 = (1 << base_kShift_20d63 << base_kSize_617bb) - (1 << base_kShift_20d63);
}

impl BitField_Display_9_1 {
    pub const base_kMask_f2897: u32 = (1 << base_kShift_2d3a5 << base_kSize_617bb) - (1 << base_kShift_2d3a5);
}

impl BitField_FieldStyle_10_3 {
    pub const base_kMask_77397: u32 = (1 << base_kShift_f0bc7 << base_kSize_b896d) - (1 << base_kShift_f0bc7);
}

impl BitField_FieldStyle_13_3 {
    pub const base_kMask_a873a: u32 = (1 << base_kShift_6949d << base_kSize_b896d) - (1 << base_kShift_6949d);
}

impl BitField_FieldStyle_16_3 {
    pub const base_kMask_c7e73: u32 = (1 << base_kShift_21828 << base_kSize_b896d) - (1 << base_kShift_21828);
}

impl BitField_FieldStyle_19_3 {
    pub const base_kMask_db517: u32 = (1 << base_kShift_55e82 << base_kSize_b896d) - (1 << base_kShift_55e82);
}

impl BitField_FieldStyle_22_3 {
    pub const base_kMask_a246c: u32 = (1 << base_kShift_a1b38 << base_kSize_b896d) - (1 << base_kShift_a1b38);
}

impl BitField_FieldStyle_25_3 {
    pub const base_kMask_60531: u32 = (1 << base_kShift_65137 << base_kSize_b896d) - (1 << base_kShift_65137);
}

impl BitField_FieldStyle_6_2 {
    pub const base_kMask_5359d: u32 = (1 << base_kShift_1b599 << base_kSize_94ecc) - (1 << base_kShift_1b599);
}

impl BitField_FieldStyle_8_2 {
    pub const base_kMask_e860b: u32 = (1 << base_kShift_20d63 << base_kSize_94ecc) - (1 << base_kShift_20d63);
}

impl BitField_Separator_28_2 {
    pub const base_kMask_94f8e: u32 = (1 << base_kShift_c1c55 << base_kSize_94ecc) - (1 << base_kShift_c1c55);

    pub const base_kMask_42fff: u32 = (1 << base_kShift_c1c55 << base_kSize_94ecc) - (1 << base_kShift_c1c55);
}

impl BitField_KeyedAccessStoreMode_6_2 {
    pub const base_kMask_dc619: u32 = (1 << base_kShift_1b599 << base_kSize_94ecc) - (1 << base_kShift_1b599);
}

impl BitField_u32_0_1 {
    pub const base_kMask_82a6b: u32 = (1 << base_kShift_185f4 << base_kSize_617bb) - (1 << base_kShift_185f4);
}

impl BitField_Type_7_4 {
    pub const base_kMask_c15e1: u32 = (1 << base_kShift_0b8df << base_kSize_f8771) - (1 << base_kShift_0b8df);
}

impl BitField_Kind_0_4 {
    pub const base_kMask_cbb72: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);

    pub const base_kMask_4043b: u32 = (1 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4);
}

impl BitField_MachineRepresentation_4_8_usize {
    pub const base_kMask_1651f: usize = (1 << base_kShift_148a0 << base_kSize_a890c) - (1 << base_kShift_148a0);
}

impl BitField_MaybeAssignedFlag_13_1_u16 {
    pub const base_kMask_89f9a: u16 =
        ((1i32 << base_kShift_6949d << base_kSize_617bb) - (1 << base_kShift_6949d)) as u16;
}

impl BitField_MaybeAssignedFlag_5_1 {
    pub const base_kMask_b09c5: u32 = (1 << base_kShift_aba77 << base_kSize_617bb) - (1 << base_kShift_aba77);
}

impl BitField_MaybeAssignedFlag_53_1_usize {
    pub const base_kMask_b627e: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);
}

impl BitField_ExpressionType_4_4 {
    pub const base_kMask_a75c7: u32 = (1 << base_kShift_148a0 << base_kSize_f8771) - (1 << base_kShift_148a0);
}

impl BitField_Type_4_8 {
    pub const base_kMask_86353: u32 = (1 << base_kShift_148a0 << base_kSize_a890c) - (1 << base_kShift_148a0);
}

impl BitField_PropertyAttributes_2_3 {
    pub const base_kMask_b9724: u32 = (1 << base_kShift_e82a8 << base_kSize_b896d) - (1 << base_kShift_e82a8);
}

impl BitField_PropertyCellType_5_3 {
    pub const base_kMask_e4e00: u32 = (1 << base_kShift_aba77 << base_kSize_b896d) - (1 << base_kShift_aba77);
}

impl BitField_PropertyConstness_53_1_usize {
    pub const base_kMask_3eddd: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);

    pub const base_kMask_8b4e4: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);

    pub const base_kMask_d2461: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);

    pub const base_kMask_52b08: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);
}

impl BitField_Type_6_2 {
    pub const base_kMask_95150: u32 = (1 << base_kShift_1b599 << base_kSize_94ecc) - (1 << base_kShift_1b599);
}

impl BitField_u32_7_1 {
    pub const base_kMask_e086b: u32 = (1 << base_kShift_0b8df << base_kSize_617bb) - (1 << base_kShift_0b8df);
}

impl BitField_Value_6_8 {
    pub const base_kMask_3f992: u32 = (1 << base_kShift_1b599 << base_kSize_a890c) - (1 << base_kShift_1b599);
}

impl BitField_Value_7_7 {
    pub const base_kMask_22e90: u32 = (1 << base_kShift_0b8df << base_kSize_dabd3) - (1 << base_kShift_0b8df);
}

impl BitField_Value_8_7 {
    pub const base_kMask_5c9d1: u32 = (1 << base_kShift_20d63 << base_kSize_dabd3) - (1 << base_kShift_20d63);
}

impl BitField_dd00 {
    pub const base_kMask_1e919: u16 =
        ((1i32 << base_kShift_20d63 << base_kSize_94ecc) - (1 << base_kShift_20d63)) as u16;

    #[inline]
    pub unsafe fn encode_ForceHoleInitializationFlag(value: Variable_ForceHoleInitializationFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u16 as i32).wrapping_shl(base_kShift_20d63 as u32) as u16
    }

    #[inline]
    pub unsafe fn base_decode_u16_46ec1(value: u16) -> Variable_ForceHoleInitializationFlag {
        ((value & Self::base_kMask_1e919) as i32).wrapping_shr(base_kShift_20d63 as u32)
            as Variable_ForceHoleInitializationFlag
    }
}

impl BitField_HoleCheckState_10_2_u16 {
    pub const base_kMask_95c2a: u16 =
        ((1i32 << base_kShift_f0bc7 << base_kSize_94ecc) - (1 << base_kShift_f0bc7)) as u16;
}

impl BitField_VariableAllocationInfo_12_2 {
    pub const base_kMask_bf8b0: u32 = (1 << base_kShift_46c08 << base_kSize_94ecc) - (1 << base_kShift_46c08);
}

impl BitField_VariableAllocationInfo_7_2 {
    pub const base_kMask_f527a: u32 = (1 << base_kShift_0b8df << base_kSize_94ecc) - (1 << base_kShift_0b8df);
}

impl BitField_VariableKind_4_3_u16 {
    pub const base_kMask_111ad: u16 =
        ((1i32 << base_kShift_148a0 << base_kSize_b896d) - (1 << base_kShift_148a0)) as u16;
}

impl BitField_VariableLocation_0_4_u16 {
    pub const base_kMask_5ba4d: u16 =
        ((1i32 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4)) as u16;

    pub const base_kMask_8f066: u16 =
        ((1i32 << base_kShift_185f4 << base_kSize_f8771) - (1 << base_kShift_185f4)) as u16;
}

impl BitField_VariableLocation_7_3_u16 {
    pub const base_kMask_abdd2: u16 =
        ((1i32 << base_kShift_0b8df << base_kSize_b896d) - (1 << base_kShift_0b8df)) as u16;
}

impl BitField_VariableMode_4_4_u16 {
    pub const base_kMask_7e72e: u16 =
        ((1i32 << base_kShift_148a0 << base_kSize_f8771) - (1 << base_kShift_148a0)) as u16;
}

impl BitField_WeaknessType_3_2_u8 {
    pub const base_kMask_8f495: u8 = ((1i32 << base_kShift_26d4c << base_kSize_94ecc) - (1 << base_kShift_26d4c)) as u8;
}

impl AddressingModeField {
    pub const base_kMask_b8a30: u32 = (1 << base_kShift_f0bc7 << base_kSize_cc242) - (1 << base_kShift_f0bc7);
}

impl ArchOpcodeField {
    pub const base_kMask_abd1f: u32 = (1 << base_kShift_185f4 << base_kSize_e7461) - (1 << base_kShift_185f4);
}

impl AtomicWidthField {
    pub const base_kMask_04813: u32 = (1 << base_kShift_39a91 << base_kSize_617bb) - (1 << base_kShift_39a91);
}

impl BitField_CallFeedbackRelation_26_2 {
    pub const base_kMask_00e11: u32 = (1 << base_kShift_39a91 << base_kSize_94ecc) - (1 << base_kShift_39a91);
}

impl FlagsConditionField {
    pub const base_kMask_365af: u32 = (1 << base_kShift_28f21 << base_kSize_cc242) - (1 << base_kShift_28f21);
}

impl FlagsModeField {
    pub const base_kMask_4535f: u32 = (1 << base_kShift_c9e3a << base_kSize_b896d) - (1 << base_kShift_c9e3a);
}

impl BitField_ImmediateType_3_2_usize {
    pub const base_kMask_cd0d1: usize = (1 << base_kShift_26d4c << base_kSize_94ecc) - (1 << base_kShift_26d4c);
}

impl BitField_u32_0_3_usize {
    pub const base_kMask_6fa5f: usize = (1 << base_kShift_185f4 << base_kSize_b896d) - (1 << base_kShift_185f4);

    pub const base_kNumValues_6749e: usize = 1 << base_kSize_b896d;

    pub const base_kMax_1ba10: usize = Self::base_kNumValues_6749e - 1;
}

impl LaneSizeField {
    pub const base_kMask_103e5: u32 = (1 << base_kShift_ac8b2 << base_kSize_94ecc) - (1 << base_kShift_ac8b2);

    pub const base_kMask_efc94: u32 = (1 << base_kShift_ac8b2 << base_kSize_94ecc) - (1 << base_kShift_ac8b2);
}

impl BitField_LocationKind_3_1_usize {
    pub const base_kMask_80045: usize = (1 << base_kShift_26d4c << base_kSize_617bb) - (1 << base_kShift_26d4c);
}

impl AccessModeField {
    pub const base_kMask_78aeb: u32 = (1 << base_kShift_c1c55 << base_kSize_617bb) - (1 << base_kShift_c1c55);
}

impl RecordWriteModeField {
    pub const base_kMask_413c4: u32 = (1 << base_kShift_ac8b2 << base_kSize_b896d) - (1 << base_kShift_ac8b2);
}

impl BitField_SlotUseKind_20_2 {
    pub const base_kMask_1f244: u32 = (1 << base_kShift_195f7 << base_kSize_94ecc) - (1 << base_kShift_195f7);
}

impl BitField_SpillType_24_2 {
    pub const base_kMask_94ab8: u32 = (1 << base_kShift_caed2 << base_kSize_94ecc) - (1 << base_kShift_caed2);
}

impl BitField_ExtendedPolicy_36_3_usize {
    pub const base_kMask_53cd9: usize = (1 << base_kShift_fd766 << base_kSize_b896d) - (1 << base_kShift_fd766);
}

impl BitField_UsePositionHintType_2_3 {
    pub const base_kMask_4ee9c: u32 = (1 << base_kShift_e82a8 << base_kSize_b896d) - (1 << base_kShift_e82a8);
}

impl VectorLengthField {
    pub const base_kMask_e9a1e: u32 = (1 << base_kShift_65137 << base_kSize_94ecc) - (1 << base_kShift_65137);
}

impl BitField_AssertCondition_60_4_usize {
    pub const base_kMask_5a677: usize = 0xf000000000000000;
}

impl BitField_Mode_53_1_usize {
    pub const base_kMask_93afa: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);

    pub const base_kMask_fd1e5: usize = (1 << base_kShift_0cd97 << base_kSize_617bb) - (1 << base_kShift_0cd97);
}

impl BitField_Mode_53_2_usize {
    pub const base_kMask_88b6f: usize = (1 << base_kShift_0cd97 << base_kSize_94ecc) - (1 << base_kShift_0cd97);
}

impl BitField_LoadType_53_3_usize {
    pub const base_kMask_10a22: usize = (1 << base_kShift_0cd97 << base_kSize_b896d) - (1 << base_kShift_0cd97);

    pub const base_kMask_da2ed: usize = (1 << base_kShift_0cd97 << base_kSize_b896d) - (1 << base_kShift_0cd97);
}

impl BitField_OpProperties_32_16_usize {
    pub const base_kMask_e1c11: usize = (1 << base_kShift_07636 << base_kSize_3f5e2) - (1 << base_kShift_07636);

    #[inline]
    pub unsafe fn encode_OpProperties(value: OpProperties) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value).to_u32() as usize).wrapping_shl(base_kShift_07636 as u32)
    }

    #[inline]
    pub unsafe fn update_usize_OpProperties(previous: usize, value: OpProperties) -> usize {
        (previous & !Self::base_kMask_e1c11) | Self::encode_OpProperties(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_8e977(value: usize) -> OpProperties {
        OpProperties::new((value & Self::base_kMask_e1c11).wrapping_shr(base_kShift_07636 as u32) as u32)
    }
}

impl BitField_Opcode_0_16_usize {
    pub const base_kMask_b790e: usize = (1 << base_kShift_185f4 << base_kSize_3f5e2) - (1 << base_kShift_185f4);

    #[inline]
    pub unsafe fn encode_Opcode(value: Opcode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(base_kShift_185f4 as u32)
    }

    #[inline]
    pub unsafe fn update_usize_Opcode(previous: usize, value: Opcode) -> usize {
        (previous & !Self::base_kMask_b790e) | Self::encode_Opcode(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_4dcaa(value: usize) -> Opcode {
        (value & Self::base_kMask_b790e).wrapping_shr(base_kShift_185f4 as u32) as Opcode
    }
}

impl BitField_ValueRepresentation_9_4 {
    pub const base_kMask_c8de2: u32 = (1 << base_kShift_2d3a5 << base_kSize_f8771) - (1 << base_kShift_2d3a5);
}

impl BitField_Type_1_1 {
    pub const base_kMask_c8a5a: u32 = (1 << base_kShift_41d33 << base_kSize_617bb) - (1 << base_kShift_41d33);
}

impl BitField_ParkedGrant_3_2 {
    pub const base_kMask_0a5a7: u32 = (1 << base_kShift_26d4c << base_kSize_94ecc) - (1 << base_kShift_26d4c);
}

impl BitField_Kind_60_3_usize {
    pub const base_kMask_0915b: usize = (1 << base_kShift_00691 << base_kSize_b896d) - (1 << base_kShift_00691);
}

impl BitField_ExecutionTier_0_2_u8 {
    pub const base_kMask_eb7a0: u8 = ((1i32 << base_kShift_185f4 << base_kSize_94ecc) - (1 << base_kShift_185f4)) as u8;
}

impl BitField_ExecutionTier_2_2_u8 {
    pub const base_kMask_775b0: u8 = ((1i32 << base_kShift_e82a8 << base_kSize_94ecc) - (1 << base_kShift_e82a8)) as u8;
}

impl BitField_ExecutionTier_3_2_u8 {
    pub const base_kMask_18895: u8 = ((1i32 << base_kShift_26d4c << base_kSize_94ecc) - (1 << base_kShift_26d4c)) as u8;
}

impl BitField_ExecutionTier_4_2_u8 {
    pub const base_kMask_b131c: u8 = ((1i32 << base_kShift_148a0 << base_kSize_94ecc) - (1 << base_kShift_148a0)) as u8;
}

impl BitField_ForDebugging_5_2_u8 {
    pub const base_kMask_c8daf: u8 = ((1i32 << base_kShift_aba77 << base_kSize_94ecc) - (1 << base_kShift_aba77)) as u8;
}

impl RefTypeKindField {
    pub const base_kMask_91f4e: u32 = (1 << base_kShift_1b599 << base_kSize_b896d) - (1 << base_kShift_1b599);
}

impl BitField_u32_17_10_usize {
    pub const kLastUsedBit: i32 = base_kShift_45334 + base_kSize_e7461 - 1;

    pub const base_kNumValues_45698: usize = 1 << base_kSize_e7461;

    pub const base_kMax_5e528: usize = Self::base_kNumValues_45698 - 1;
}

impl BitField_i32_29_3 {
    pub const base_kNumValues_05d4b: u32 = 1 << base_kSize_b896d;

    pub const base_kMax_8de4b: u32 = Self::base_kNumValues_05d4b - 1;
}

impl BitField_i32_3_29 {
    pub const base_kNumValues_2d6a2: u32 = 1 << base_kSize_b3000;

    pub const base_kMax_88de3: u32 = Self::base_kNumValues_2d6a2 - 1;
}

impl BitField_i32_4_28 {
    pub const base_kNumValues_eae13: u32 = 1 << base_kSize_7bbed;

    pub const base_kMax_48336: u32 = Self::base_kNumValues_eae13 - 1;
}

impl BitField_u32_0_8 {
    pub const base_kNumValues_ba360: u32 = 1 << base_kSize_a890c;

    pub const base_kMax_27315: u32 = Self::base_kNumValues_ba360 - 1;
}

impl BitField_u32_1_31 {
    pub const base_kNumValues_a5973: u32 = 1 << base_kSize_79d26;

    pub const base_kMax_e798b: u32 = Self::base_kNumValues_a5973 - 1;
}

impl BitField_u32_2_30 {
    pub const base_kNumValues_7933d: u32 = 1 << base_kSize_e3208;

    pub const base_kMax_dfe65: u32 = Self::base_kNumValues_7933d - 1;
}

impl BitField_u32_20_11 {
    pub const base_kNumValues_69b00: u32 = 1 << base_kSize_d26d7;

    pub const base_kMax_694ef: u32 = Self::base_kNumValues_69b00 - 1;
}

impl BitField_u32_3_3_usize {
    pub const base_kNumValues_4c86d: usize = 1 << base_kSize_b896d;

    pub const base_kMax_b3d1b: usize = Self::base_kNumValues_4c86d - 1;
}

impl BitField_u32_30_2 {
    pub const base_kNumValues_9a637: u32 = 1 << base_kSize_94ecc;

    pub const base_kMax_253fe: u32 = Self::base_kNumValues_9a637 - 1;
}

impl BitField_u32_4_28 {
    pub const base_kNumValues_f81d8: u32 = 1 << base_kSize_7bbed;

    pub const base_kMax_6151a: u32 = Self::base_kNumValues_f81d8 - 1;
}

impl BitField_u32_6_10 {
    pub const base_kNumValues_d38ba: u32 = 1 << base_kSize_e7461;

    pub const base_kMax_c6104: u32 = Self::base_kNumValues_d38ba - 1;
}

impl BitField_u32_6_11_usize {
    pub const base_kNumValues_600de: usize = 1 << base_kSize_d26d7;

    pub const base_kMax_b9dea: usize = Self::base_kNumValues_600de - 1;
}

impl BitField_u32_8_24 {
    pub const base_kNumValues_4cad5: u32 = 1 << base_kSize_91ca6;

    pub const base_kMax_8e25a: u32 = Self::base_kNumValues_4cad5 - 1;
}

impl BitField_usize_2_30 {
    pub const base_kNumValues_8b1bf: u32 = 1 << base_kSize_e3208;

    pub const base_kMax_6fb3f: u32 = Self::base_kNumValues_8b1bf - 1;
}

impl BitField_usize_8_24 {
    pub const base_kNumValues_9bfc0: u32 = 1 << base_kSize_91ca6;

    pub const base_kMax_a7ad1: u32 = Self::base_kNumValues_9bfc0 - 1;
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn base_is_valid_i32_66427<const N: u32>(value: i32) -> bool {
        (Self::base_to_value_T_14a03(value) as u32 & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_i32_4bdc3<const N: u32, const M: i32>(value: i32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_i32_66427::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_encode_T_645d9<const N: i32>(value: i32) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_u32_i32<const N: u32, const M: u32, const K: i32>(previous: u32, value: i32) -> u32 {
        (previous & !N) | Self::base_encode_i32_4bdc3::<M, K>(value)
    }

    #[inline]
    pub unsafe fn base_update_u32_T_5b0e5<const N: u32, const M: i32>(previous: u32, value: i32) -> u32 {
        (previous & !N) | Self::base_encode_T_645d9::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u32_94e85<const N: u32, const M: i32>(value: u32) -> i32 {
        (value & N).wrapping_shr(M as u32) as i32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn base_is_valid_i32_54ee9<const N: usize>(value: i32) -> bool {
        (Self::base_to_value_T_14a03(value) as usize & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_i32_439fb<const N: usize, const M: i32>(value: i32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_i32_54ee9::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_encode_T_a9d53<const N: i32>(value: i32) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_usize_i32<const N: usize, const M: usize, const K: i32>(previous: usize, value: i32) -> usize {
        (previous & !N) | Self::base_encode_i32_439fb::<M, K>(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_0498b<const N: usize, const M: i32>(value: usize) -> i32 {
        (value & N).wrapping_shr(M as u32) as i32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn base_is_valid_u8_22e81<const N: usize>(value: u8) -> bool {
        (Self::base_to_value_T_14a03(value) as usize & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_T_5e73d<const N: i32>(value: u8) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn base_encode_u8_12c89<const N: usize, const M: i32>(value: u8) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u8_22e81::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_update_usize_T_baa15<const N: usize, const M: i32>(previous: usize, value: u8) -> usize {
        (previous & !N) | Self::base_encode_T_5e73d::<M>(value)
    }

    #[inline]
    pub unsafe fn update_usize_u8<const N: usize, const M: usize, const K: i32>(previous: usize, value: u8) -> usize {
        (previous & !N) | Self::base_encode_u8_12c89::<M, K>(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_b90a7<const N: usize, const M: i32>(value: usize) -> u8 {
        (value & N).wrapping_shr(M as u32) as u8
    }
}

impl<const SHIFT: i32> BitField<u8, SHIFT, 6, u32> {
    #[inline]
    pub unsafe fn base_is_valid_u8_69f0b<const N: u32>(value: u8) -> bool {
        (Self::base_to_value_T_14a03(value) as u32 & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u8_0ad4d<const N: u32, const M: i32>(value: u8) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u8_69f0b::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(M as u32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn base_is_valid_u32_68029<const N: u32>(value: u32) -> bool {
        (Self::base_to_value_T_14a03(value) & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u32_83011<const N: u32, const M: i32>(value: u32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u32_68029::<N>(value), V8_Fatal, c"is_valid(value)");
        Self::base_to_value_T_14a03(value).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_encode_T_ab1f7<const N: i32>(value: u32) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        Self::base_to_value_T_14a03(value).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_u32_u32<const N: u32, const M: u32, const K: i32>(previous: u32, value: u32) -> u32 {
        (previous & !N) | Self::base_encode_u32_83011::<M, K>(value)
    }

    #[inline]
    pub unsafe fn base_update_u32_T_9f03b<const N: u32, const M: i32>(previous: u32, value: u32) -> u32 {
        (previous & !N) | Self::base_encode_T_ab1f7::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u32_f0a0f<const N: u32, const M: i32>(value: u32) -> u32 {
        (value & N).wrapping_shr(M as u32)
    }
}

impl<const SIZE: i32> BitField<u32, 0, SIZE, u8> {
    #[inline]
    pub unsafe fn base_is_valid_u32_96931<const N: u8>(value: u32) -> bool {
        (Self::base_to_value_T_14a03(value) as u8 as i32 & !(N as i32)) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u32_947c9<const N: u8>(value: u32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u32_96931::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u8 as i32).wrapping_shl(base_kShift_185f4 as u32) as u8
    }

    #[inline]
    pub unsafe fn base_encode_T_c45f1(value: u32) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u8 as i32).wrapping_shl(base_kShift_185f4 as u32) as u8
    }

    #[inline]
    pub unsafe fn base_decode_u8_ce2d7<const N: u8>(value: u8) -> u32 {
        ((value & N) as i32).wrapping_shr(base_kShift_185f4 as u32) as u32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn base_is_valid_u32_e5103<const N: usize>(value: u32) -> bool {
        (Self::base_to_value_T_14a03(value) as usize & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_u32_3f161<const N: usize, const M: i32>(value: u32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_u32_e5103::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_encode_T_98db5<const N: i32>(value: u32) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn base_update_usize_T_b269b<const N: usize, const M: i32>(previous: usize, value: u32) -> usize {
        (previous & !N) | Self::base_encode_T_98db5::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_aee8f<const N: usize, const M: i32>(value: usize) -> u32 {
        (value & N).wrapping_shr(M as u32) as u32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn base_is_valid_usize_6a083<const N: u32>(value: usize) -> bool {
        (Self::base_to_value_T_14a03(value) as u32 & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_usize_c0885<const N: u32, const M: i32>(value: usize) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_usize_6a083::<N>(value), V8_Fatal, c"is_valid(value)");
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn base_decode_u32_04ef3<const N: u32, const M: i32>(value: u32) -> usize {
        (value & N).wrapping_shr(M as u32) as usize
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn base_is_valid_usize_0847f<const N: usize>(value: usize) -> bool {
        (Self::base_to_value_T_14a03(value) & !N) == 0
    }

    #[inline]
    pub unsafe fn base_encode_usize_51b63<const N: usize, const M: i32>(value: usize) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        rt::check!(Self::base_is_valid_usize_0847f::<N>(value), V8_Fatal, c"is_valid(value)");
        Self::base_to_value_T_14a03(value).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn update_usize_usize<const N: usize, const M: usize, const K: i32>(
        previous: usize,
        value: usize,
    ) -> usize {
        (previous & !N) | Self::base_encode_usize_51b63::<M, K>(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_f7343<const N: usize, const M: i32>(value: usize) -> usize {
        (value & N).wrapping_shr(M as u32)
    }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u8> {
    #[inline]
    pub unsafe fn base_encode_bool_14005<const N: i32>(value: bool) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn update_bool<const N: u8, const M: i32>(previous: u8, value: bool) -> u8 {
        (previous & !N) | Self::base_encode_bool_14005::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u8_9a98b<const N: u8>(value: u8) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u32> {
    #[inline]
    pub unsafe fn base_encode_bool_2f93b<const N: i32>(value: bool) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_u32_bool<const N: u32, const M: i32>(previous: u32, value: bool) -> u32 {
        (previous & !N) | Self::base_encode_bool_2f93b::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u32_37bc9<const N: u32>(value: u32) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, usize> {
    #[inline]
    pub unsafe fn base_encode_bool_5b717<const N: i32>(value: bool) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_usize_bool<const N: usize, const M: i32>(previous: usize, value: bool) -> usize {
        (previous & !N) | Self::base_encode_bool_5b717::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_usize_b947b<const N: usize>(value: usize) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u16> {
    #[inline]
    pub unsafe fn base_encode_bool_8529b<const N: i32>(value: bool) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(N as u32) as u16
    }

    #[inline]
    pub unsafe fn update_u16_bool<const N: u16, const M: i32>(previous: u16, value: bool) -> u16 {
        (previous & !N) | Self::base_encode_bool_8529b::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u16_f6653<const N: u16>(value: u16) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn base_encode_T_32665<const N: i32>(value: u8) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn base_update_u32_T_a3d73<const N: u32, const M: i32>(previous: u32, value: u8) -> u32 {
        (previous & !N) | Self::base_encode_T_32665::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u32_b9b77<const N: u32, const M: i32>(value: u32) -> u8 {
        (value & N).wrapping_shr(M as u32) as u8
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, u16> {
    #[inline]
    pub unsafe fn base_encode_T_c4259<const N: i32>(value: u8) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(N as u32) as u16
    }

    #[inline]
    pub unsafe fn update_u16_T<const N: u16, const M: i32>(previous: u16, value: u8) -> u16 {
        (previous & !N) | Self::base_encode_T_c4259::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u16_6fadb<const N: u16, const M: i32>(value: u16) -> u8 {
        ((value & N) as i32).wrapping_shr(M as u32) as u8
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u16, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn base_encode_T_e2733<const N: i32>(value: u16) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn base_decode_u32_0ffa9<const N: u32, const M: i32>(value: u32) -> u16 {
        (value & N).wrapping_shr(M as u32) as u16
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE, u8> {
    #[inline]
    pub unsafe fn base_encode_T_ddd3d<const N: i32>(value: i32) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u8 as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn base_update_u8_T_053c3<const N: u8, const M: i32>(previous: u8, value: i32) -> u8 {
        (previous & !N) | Self::base_encode_T_ddd3d::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u8_e2b2f<const N: u8, const M: i32>(value: u8) -> i32 {
        ((value & N) as i32).wrapping_shr(M as u32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, u8> {
    #[inline]
    pub unsafe fn base_encode_T_9566b<const N: i32>(value: u8) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn base_update_u8_T_a5e53<const N: u8, const M: i32>(previous: u8, value: u8) -> u8 {
        (previous & !N) | Self::base_encode_T_9566b::<M>(value)
    }

    #[inline]
    pub unsafe fn base_decode_u8_b04bb<const N: u8, const M: i32>(value: u8) -> u8 {
        ((value & N) as i32).wrapping_shr(M as u32) as u8
    }
}

impl<const SHIFT: i32> BitField<LanguageMode, SHIFT, 1, u32> {
    #[inline]
    pub unsafe fn base_encode_LanguageMode_dc14f<const N: i32>(value: LanguageMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_u32_LanguageMode<const N: u32, const M: i32>(previous: u32, value: LanguageMode) -> u32 {
        (previous & !N) | Self::base_encode_LanguageMode_dc14f::<M>(value)
    }
}

impl<const SHIFT: i32> BitField<i8, SHIFT, 2, u8> {
    #[inline]
    pub unsafe fn base_encode_T_7926f<const N: i32>(value: i8) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        (Self::base_to_value_T_14a03(value) as u8 as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn base_decode_u8_f8263<const N: u8, const M: i32>(value: u8) -> i8 {
        ((value & N) as i32).wrapping_shr(M as u32) as i8
    }
}

impl<const SHIFT: i32> BitField<InstanceType, SHIFT, 12, u32> {
    #[inline]
    pub unsafe fn update_u32_InstanceType<const N: u32, const M: i32>(previous: u32, value: InstanceType) -> u32 {
        (previous & !N) | Self::base_encode_T_e2733::<M>(value)
    }
}

impl BitField_PropertyConstness_53_1_usize {
    #[inline]
    pub unsafe fn base_update_usize_T_d717f<const N: usize>(previous: usize, value: i32) -> usize {
        (previous & !N) | Self::base_encode_T_a9d53::<{ base_kShift_0cd97 }>(value)
    }
}

impl<const SHIFT: i32> BitField<ExecutionTier, SHIFT, 2, u8> {
    #[inline]
    pub unsafe fn update_ExecutionTier<const N: u8, const M: i32>(previous: u8, value: ExecutionTier) -> u8 {
        (previous & !N) | Self::base_encode_T_7926f::<M>(value)
    }
}

// ----------------------------------------------------------------------------
// BitFieldUnion can be used to combine two linear BitFields.
// So far only the static mask is computed. Encoding and decoding tbd.
// Can be used for example as a quick combined check:
//   `if (BitFieldUnion<BFA, BFB>::kMask & bitfield) ...`

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldUnion_9d51 {
    pub _empty: u8,
}

impl BitFieldUnion_9d51 {
    pub const kShift: i32 = 0;

    pub const kMask: i32 = BitField_u32_0_3_u8::base_kMask_94db8 as i32 | BitField_bool_3_1_u8::base_kMask_3f4ff as i32;
}

/// ----------------------------------------------------------------------------
/// BitSetComputer is a help template for encoding and decoding information for
/// a variable number of items in an array.
///
/// To encode boolean data in a smi array you would use:
///  using BoolComputer = BitSetComputer<bool, 1, kSmiValueSize, uint32_t>;
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer<T, const kBitsPerItem: i32, const kBitsPerWord: i32, U> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type BitSetComputer_bool_1_31_u32 = BitSetComputer<bool, 1, 31, u32>;

pub type BitSetComputer_u8_2_8_u8 = BitSetComputer<u8, 2, 8, u8>;

pub type BitSetComputer_FeedbackSlotKind_5_32_u32 = BitSetComputer<FeedbackSlotKind, 5, 32, u32>;

impl<T: Copy, const kBitsPerItem: i32, const kBitsPerWord: i32, U: Copy>
    BitSetComputer<T, kBitsPerItem, kBitsPerWord, U>
{
    #[inline]
    pub unsafe fn to_value(value: T) -> T { bitfield_detail_to_value_T_21_c601f::<T>(value) }

    /// The number of array elements required to embed T information for each item.
    #[inline]
    pub unsafe fn word_count<const N: i32>(items: i32) -> i32 {
        if items == 0 {
            return 0;
        }
        (items.wrapping_sub(1) / N).wrapping_add(1)
    }

    /// The array index to look at for item.
    #[inline]
    pub unsafe fn index<const N: i32>(base_index: i32, item: i32) -> i32 { base_index.wrapping_add(item / N) }
}

impl BitSetComputer_FeedbackSlotKind_5_32_u32 {
    pub const base_kItemsPerWord_8f119: i32 = 32 / 5;

    pub const base_kMask_bf225: i32 = (1 << 5) - 1;

    /// Extract T data for a given item from data.
    #[inline]
    pub unsafe fn base_decode_u32_i32_d51dd(data: u32, item: i32) -> FeedbackSlotKind {
        (data.wrapping_shr(Self::base_shift_i32_13325::<{ Self::base_kItemsPerWord_8f119 }>(item) as u32)
            & Self::base_kMask_bf225 as u32) as FeedbackSlotKind
    }

    /// Return the encoding for a store of value for item in previous.
    #[inline]
    pub unsafe fn encode_u32_i32_FeedbackSlotKind(previous: u32, item: i32, value: FeedbackSlotKind) -> u32 {
        let shift_value = Self::base_shift_i32_13325::<{ Self::base_kItemsPerWord_8f119 }>(item);
        let value_val = Self::to_value(value);
        let set_bits = (value_val as i32).wrapping_shl(shift_value as u32);
        ((previous as i32 & !Self::base_kMask_bf225.wrapping_shl(shift_value as u32)) | set_bits) as u32
    }
}

impl<const kBitsPerItem: i32, const kBitsPerWord: i32, U: Copy> BitSetComputer<u8, kBitsPerItem, kBitsPerWord, U> {
    #[inline]
    pub unsafe fn base_shift_i32_13325<const N: i32>(item: i32) -> i32 { (item % N).wrapping_mul(kBitsPerItem) }
}
