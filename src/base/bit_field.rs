// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

use std::marker::PhantomData;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::PromiseState;
use crate::src::ast::ast::{
    AstNodeNodeType, DepthKind, HoleCheckMode, LiteralType, OnAbruptResume, ReturnStatementType, SpreadPosition,
};
use crate::src::ast::variables::{ForceHoleInitializationFlag, HoleCheckState};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::{ImmutableFlag, ResizableFlag, SharedFlag, StrongAlias};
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
use crate::src::objects::bit_field_group::{Decode, Update};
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
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::Size;

#[inline]
pub unsafe fn to_value<T: Copy>(value: T) -> T { value }

#[inline]
pub unsafe fn to_strong_alias<T: Copy>(mut value: StrongAlias<T, bool>) -> bool {
    *StrongAlias::value_mut(&raw mut value)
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
    pub _of: PhantomData<(T, U)>,
}

pub type EscapeKindField = BitField<EscapeKind, 0, 3, u8>;

pub type DisposeCallTypeBit = BitField<DisposeMethodCallType, 0, 1>;

pub type DisposeHintBit = BitField<DisposeMethodHint, 1, 1>;

pub type AddressingModeField = BitField<AddressingMode, 10, 5>;

pub type ArchOpcodeField = BitField<ArchOpcode, 0, 10>;

pub type AtomicWidthField = BitField<AtomicWidth, 26, 1>;

pub type FlagsConditionField = BitField<FlagsCondition, 18, 5>;

pub type FlagsModeField = BitField<FlagsMode, 15, 3>;

pub type LaneSizeField = BitField<LaneSize, 23, 2>;

pub type AccessModeField = BitField<MemoryAccessMode, 28, 1>;

pub type RecordWriteModeField = BitField<RecordWriteMode, 23, 3>;

pub type VectorLengthField = BitField<VectorLength, 25, 2>;

pub type IsExactField = BitField<Exactness, 3, 1>;

pub type IsNullableField = BitField<Nullability, 2, 1>;

pub type RefTypeKindField = BitField<RefTypeKind, 6, 3>;

pub type TypeKindField = BitField<TypeKind, 0, 2>;

impl<T: Copy, const SHIFT: i32, const SIZE: i32, U: Copy> BitField<T, SHIFT, SIZE, U> {
    #[inline]
    pub unsafe fn to_value(value: T) -> T { to_value(value) }
}

impl<T: Copy, const SHIFT: i32> BitField<StrongAlias<T, bool>, SHIFT, 1> {
    #[inline]
    pub unsafe fn to_value_2(value: StrongAlias<T, bool>) -> bool { to_strong_alias(value) }

    /// Returns a type U with the bit field value encoded.
    #[inline]
    pub unsafe fn encode<const N: i32>(value: StrongAlias<T, bool>) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value_2(value) as u32).wrapping_shl(N as u32)
    }

    /// Extracts the bit field from the value.
    #[inline]
    pub unsafe fn decode<const N: u32>(value: u32) -> StrongAlias<T, bool> { StrongAlias::new((value & N) != 0) }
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

impl BitField<bool, 40, 1, usize> {
    pub const SHIFT: i32 = 40;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_5: i32 = 5;

impl BitField<bool, 51, 1, usize> {
    pub const SHIFT: i32 = 51;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_52: i32 = 52;

impl BitField<bool, 54, 1, usize> {
    pub const SHIFT: i32 = 54;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitField<bool, 56, 1, usize> {
    pub const SHIFT: i32 = 56;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitField<bool, 57, 1, usize> {
    pub const SHIFT: i32 = 57;

    pub const MASK_BOOL: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

pub const BIT_FIELD_SHIFT_6: i32 = 6;

pub const BIT_FIELD_SHIFT_7: i32 = 7;

pub const BIT_FIELD_SHIFT_8: i32 = 8;

pub const BIT_FIELD_SHIFT_9: i32 = 9;

pub const BIT_FIELD_SHIFT_32: i32 = 32;

pub const BIT_FIELD_SHIFT_36: i32 = 36;

impl BitField<i32, 41, 6, usize> {
    pub const SHIFT: i32 = 41;

    pub const MASK_I32: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_6) - (1 << Self::SHIFT);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 47, 3, usize> {
    pub const SHIFT: i32 = 47;

    pub const MASK_I32: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_3) - (1 << Self::SHIFT);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SHIFT_50: i32 = 50;

pub const BIT_FIELD_SHIFT_48: i32 = 48;

impl BitField<MaybeAssignedFlag, 55, 1, usize> {
    pub const SHIFT: i32 = 55;

    pub const MASK_MAYBE_ASSIGNED_FLAG: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);
}

impl BitField<BasicPolicy, 35, 1, usize> {
    pub const SHIFT: i32 = 35;

    pub const MASK_BASIC_POLICY: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);

    #[inline]
    pub unsafe fn encode(value: BasicPolicy) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(Self::SHIFT as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> BasicPolicy {
        BasicPolicy::from_raw((value & Self::MASK_BASIC_POLICY).wrapping_shr(Self::SHIFT as u32) as u32)
    }
}

impl BitField<UnallocatedOperandLifetime, 39, 1, usize> {
    pub const SHIFT: i32 = 39;

    pub const MASK_UNALLOCATED_OPERAND_LIFETIME: usize = (1 << Self::SHIFT << BIT_FIELD_SIZE_1) - (1 << Self::SHIFT);

    #[inline]
    pub unsafe fn encode(value: UnallocatedOperandLifetime) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(Self::SHIFT as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> UnallocatedOperandLifetime {
        UnallocatedOperandLifetime::from_raw(
            (value & Self::MASK_UNALLOCATED_OPERAND_LIFETIME).wrapping_shr(Self::SHIFT as u32) as u32,
        )
    }
}

pub const BIT_FIELD_SHIFT_60: i32 = 60;

pub const BIT_FIELD_SIZE_5: i32 = 5;

pub const BIT_FIELD_SIZE_1: i32 = 1;

pub const BIT_FIELD_SIZE_10: i32 = 10;

pub const BIT_FIELD_SIZE_11: i32 = 11;

impl BitField<i32, 0, 13, usize> {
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

impl BitField<i32, 11, 19> {
    pub const SIZE: i32 = 19;

    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_11 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_11);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_28: i32 = 28;

impl BitField<i32, 23, 9> {
    pub const SIZE: i32 = 9;

    pub const MASK_I32: u32 = 0xff800000;

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_7: i32 = 7;

pub const BIT_FIELD_SIZE_8: i32 = 8;

pub const BIT_FIELD_SIZE_23: i32 = 23;

pub const BIT_FIELD_SIZE_16: i32 = 16;

impl BitField<i32, 4, 27> {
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

impl BitField<u32, 12, 18, u32> {
    pub const SIZE: i32 = 18;

    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_12 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_12);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_SIZE_15: i32 = 15;

pub const BIT_FIELD_SIZE_26: i32 = 26;

impl BitField<u32, 6, 25, u32> {
    pub const SIZE: i32 = 25;

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 9, 21, u32> {
    pub const SIZE: i32 = 21;

    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_9 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_9);

    pub const NUM_VALUES: u32 = 1 << Self::SIZE;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 0, 48, usize> {
    pub const SIZE: i32 = 48;

    pub const MASK_USIZE: usize = (1 << BIT_FIELD_SHIFT_0 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << Self::SIZE;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<usize, 2, 62, usize> {
    pub const SIZE: i32 = 62;

    pub const MASK_USIZE: usize = 0xfffffffffffffffc;

    pub const NUM_VALUES: usize = 1 << Self::SIZE;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u16, 0, 14, u16> {
    pub const SIZE: i32 = 14;

    pub const MASK_U16: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << Self::SIZE) - (1 << BIT_FIELD_SHIFT_0)) as u16;

    pub const NUM_VALUES: u16 = (1i32 << Self::SIZE) as u16;

    pub const MAX: u16 = Self::NUM_VALUES - 1;

    /// Tells whether the provided value fits into the bit field.
    #[inline]
    pub unsafe fn is_valid(value: u16) -> bool { (Self::to_value(value) as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode(value: u16) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid(value), c"is_valid(value)");
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> u16 {
        ((value & Self::MASK_U16) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u16
    }
}

impl BitField<Operation, 53, 5, usize> {
    pub const MASK_OPERATION: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: Operation) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> Operation {
        Operation::from_raw((value & Self::MASK_OPERATION).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u8)
    }
}

impl BitField<bool, 0, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u8;
}

impl BitField<bool, 0, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<bool, 0, 1, usize> {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<bool, 0, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitField<bool, 1, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1)) as u8;
}

impl BitField<bool, 1, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitField<bool, 1, 1, usize> {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitField<bool, 1, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1)) as u16;
}

impl BitField<bool, 10, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_10);
}

impl BitField<bool, 10, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_10)) as u16;
}

impl BitField<bool, 11, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_11);
}

impl BitField<bool, 11, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_11)) as u16;
}

impl BitField<bool, 12, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitField<bool, 13, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitField<bool, 13, 1, usize> {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitField<bool, 14, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_14);
}

impl BitField<bool, 15, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_15);
}

impl BitField<bool, 15, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_15)) as u16;
}

impl BitField<bool, 16, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitField<bool, 17, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_17 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_17);
}

impl BitField<bool, 18, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_18);
}

impl BitField<bool, 19, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_19);
}

impl BitField<bool, 2, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2)) as u8;
}

impl BitField<bool, 2, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<bool, 2, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2)) as u16;
}

impl BitField<bool, 20, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_20);
}

impl BitField<bool, 21, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_21 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_21);
}

impl BitField<bool, 22, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_22 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_22);
}

impl BitField<bool, 23, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_23);
}

impl BitField<bool, 24, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_24);
}

impl BitField<bool, 25, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_25);
}

impl BitField<bool, 26, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_26);
}

impl BitField<bool, 27, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_27 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_27);
}

impl BitField<bool, 28, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_28);
}

impl BitField<bool, 29, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_29);
}

impl BitField<bool, 3, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3)) as u8;
}

impl BitField<bool, 3, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitField<bool, 30, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_30 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_30);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: u32 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid(value: bool) -> bool { (Self::to_value(value) as u32 & !Self::MAX) == 0 }
}

impl BitField<bool, 31, 1> {
    pub const MASK_BOOL: u32 = 2147483648;
}

impl BitField<bool, 4, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4)) as u8;
}

impl BitField<bool, 4, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<bool, 5, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5)) as u8;
}

impl BitField<bool, 5, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitField<bool, 52, 1, usize> {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_52 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_52);
}

impl BitField<bool, 53, 1, usize> {
    pub const MASK_BOOL: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitField<bool, 6, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6)) as u8;
}

impl BitField<bool, 6, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<bool, 7, 1, u8> {
    pub const MASK_BOOL: u8 = ((1i32 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7)) as u8;
}

impl BitField<bool, 7, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitField<bool, 8, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitField<bool, 8, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8)) as u16;
}

impl BitField<bool, 9, 1> {
    pub const MASK_BOOL: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitField<bool, 9, 1, u16> {
    pub const MASK_BOOL: u16 = ((1i32 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9)) as u16;
}

impl BitField<i32, 0, 10> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 0, 11> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 0, 2> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 0, 29> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 0, 5, u8> {
    pub const MASK_I32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_5) as u8;

    pub const MAX: u8 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid(value: i32) -> bool { (Self::to_value(value) as u8 as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode(value: i32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid(value), c"is_valid(value)");
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> i32 { ((value & Self::MASK_I32) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) }
}

impl BitField<i32, 0, 5> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 1, 20, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 1, 3> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 1, 30, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_1: u32 = 0xfffffffe;

impl BitField<i32, 10, 10> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 10, 11> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 10, 20> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 10, 4> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_10);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 16, 10, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_16);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 2, 28> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_28) - (1 << BIT_FIELD_SHIFT_2);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 21, 10, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_21 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_21);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 23, 2> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 25, 7> {
    pub const MASK_I32: u32 = 0xfe000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_7;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 26, 8, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_26);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_29: u32 = 3758096384;

impl BitField<i32, 3, 23> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_3);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_3: u32 = 0xfffffff8;

impl BitField<i32, 31, 16, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_31 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_31);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 4, 20> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_4);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_4: u32 = 0xfffffff0;

impl BitField<i32, 4, 3> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 5, 4> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 5, 5> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 50, 3, usize> {
    pub const MASK_I32: usize = (1 << BIT_FIELD_SHIFT_50 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_50);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 6, 6> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 7, 3> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 8, 6> {
    pub const MASK_I32: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<Utf8Variant, 0, 3> {
    pub const MASK_UTF8_VARIANT: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: Utf8Variant) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> Utf8Variant {
        Utf8Variant::from_raw((value & Self::MASK_UTF8_VARIANT).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<u8, 0, 1, usize> {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u8, 0, 8, u16> {
    pub const MASK_U8: u16 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0)) as u16;

    #[inline]
    pub unsafe fn encode(value: u8) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> u8 {
        ((value & Self::MASK_U8) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8
    }
}

impl BitField<u8, 14, 6> {
    pub const MASK_U8: u32 = (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_14);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u8, 26, 6> {
    pub const MASK_U8: u32 = 0xfc000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u8, 3, 5, u8> {
    pub const MASK_U8: u8 = ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_3)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_5) as u8;

    pub const MAX: u8 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid(value: u8) -> bool { (Self::to_value(value) as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode(value: u8) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid(value), c"is_valid(value)");
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> u8 {
        ((value & Self::MASK_U8) as i32).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as u8
    }
}

impl BitField<u8, 48, 2, usize> {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_48 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_48);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u8, 48, 8, usize> {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_48 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_48);

    #[inline]
    pub unsafe fn encode_u8(value: u8) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_48 as u32)
    }

    /// Returns a type U with the bit field value updated.
    #[inline]
    pub unsafe fn update_48(previous: usize, value: u8) -> usize {
        (previous & !Self::MASK_U8) | Self::encode_u8(value)
    }
}

impl BitField<u8, 50, 1, usize> {
    pub const MASK_U8: usize = (1 << BIT_FIELD_SHIFT_50 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_50);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_1;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 12, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_12) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_12;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 24, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_24) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 29, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 3, u8> {
    pub const MASK_U32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_3) as u8;

    pub const MAX: u8 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 30, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 30, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 31, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_31) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_31;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 32, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_32) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<u32, 0, 4, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 7, u8> {
    pub const MASK_U32: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    pub const NUM_VALUES: u8 = (1i32 << BIT_FIELD_SIZE_7) as u8;

    pub const MAX: u8 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 1, 30, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_1);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 11, 20, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_11 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_11);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_20;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 13, 5, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_13);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_5;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 15, 15, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_15);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_15;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 16, 16, u32> {
    pub const MASK_U32: u32 = 0xffff0000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 19, 11, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_19);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 2, 24, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_24) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<u32, 2, 29, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_29) - (1 << BIT_FIELD_SHIFT_2);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_2: u32 = 0xfffffffc;

impl BitField<u32, 24, 4, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_24);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 28, 4, u32> {
    pub const MASK_U32: u32 = 0xf0000000;

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_4;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 3, 32, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_32) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn update_3(previous: usize, value: u32) -> usize {
        (previous & !Self::MASK_U32) | Self::encode::<{ BIT_FIELD_SHIFT_3 }>(value)
    }
}

pub const BIT_FIELD_MASK_30: u32 = 3221225472;

impl BitField<u32, 30, 30, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_30 << BIT_FIELD_SIZE_30) - (1 << BIT_FIELD_SHIFT_30);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 32, 20, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_32 << BIT_FIELD_SIZE_20) - (1 << BIT_FIELD_SHIFT_32);
}

impl BitField<u32, 5, 26, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_26) - (1 << BIT_FIELD_SHIFT_5);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_26;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 52, 11, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_52 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_52);
}

impl BitField<u32, 53, 8, usize> {
    pub const MASK_U32: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_53);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 6, 11, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 6, 3, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    pub const MASK_PROPERTY_ATTRIBUTES: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 7, 16, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 7, 23, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_7);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 8, 23, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_23) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_23;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

pub const BIT_FIELD_MASK_8: u32 = 0xffffff00;

impl BitField<u32, 9, 10, u32> {
    pub const MASK_U32: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_9);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 0, 15> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_15;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 0, 16> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 0, 26> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_26) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_26;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 0, 8> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_0);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 1, 15, u16> {
    pub const MASK_USIZE: u16 = ((1i32 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_15) - (1 << BIT_FIELD_SHIFT_1)) as u16;

    pub const NUM_VALUES: u16 = (1i32 << BIT_FIELD_SIZE_15) as u16;

    pub const MAX: u16 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid(value: usize) -> bool { (Self::to_value(value) as u16 as i32 & !(Self::MAX as i32)) == 0 }

    #[inline]
    pub unsafe fn encode(value: usize) -> u16 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid(value), c"is_valid(value)");
        (Self::to_value(value) as u16 as i32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> usize {
        ((value & Self::MASK_USIZE) as i32).wrapping_shr(BIT_FIELD_SHIFT_1 as u32) as usize
    }
}

impl BitField<usize, 16, 16, usize> {
    pub const MASK_USIZE: usize = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_16);

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<usize, 24, 6> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_24);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_6;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 3, 61, usize> {
    pub const MASK_USIZE: usize = 0xfffffffffffffff8;
}

impl BitField<usize, 8, 16> {
    pub const MASK_USIZE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_8);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_16;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u16, 19, 11> {
    pub const MASK_U16: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_11) - (1 << BIT_FIELD_SHIFT_19);

    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;

    #[inline]
    pub unsafe fn is_valid(value: u16) -> bool { (Self::to_value(value) as u32 & !Self::MAX) == 0 }

    #[inline]
    pub unsafe fn encode_u16(value: u16) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid(value), c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_19 as u32)
    }
}

impl BitField<u16, 2, 16> {
    pub const MASK_U16: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<ModuleImportPhase, 0, 2> {
    pub const MASK_MODULE_IMPORT_PHASE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: ModuleImportPhase) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ModuleImportPhase {
        ModuleImportPhase::from_raw(
            (value & Self::MASK_MODULE_IMPORT_PHASE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32
        )
    }
}

impl BitField<PromiseState, 0, 2> {
    pub const MASK_PROMISE_STATE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: PromiseState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PromiseState {
        PromiseState::from_raw((value & Self::MASK_PROMISE_STATE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<SideEffectType, 2, 2> {
    pub const MASK_SIDE_EFFECT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<SideEffectType, 4, 2> {
    pub const MASK_SIDE_EFFECT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<ImmutableFlag, 5, 1> {
    pub const MASK_IMMUTABLE_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitField<ResizableFlag, 4, 1> {
    pub const MASK_RESIZABLE_FLAG: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<SharedFlag, 29, 1> {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_29);
}

impl BitField<SharedFlag, 3, 1> {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitField<SharedFlag, 5, 1> {
    pub const MASK_SHARED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl EscapeKindField {
    pub const MASK_ESCAPE_KIND: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn decode(value: u8) -> EscapeKind {
        EscapeKind::from_raw(((value & Self::MASK_ESCAPE_KIND) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<AbortReason, 53, 7, usize> {
    pub const MASK_ABORT_REASON: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: AbortReason) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> AbortReason {
        AbortReason::from_raw((value & Self::MASK_ABORT_REASON).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u8)
    }
}

impl BitField<AllocationType, 53, 4, usize> {
    pub const MASK_ALLOCATION_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: AllocationType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> AllocationType {
        AllocationType::from_raw((value & Self::MASK_ALLOCATION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u8)
    }
}

impl BitField<AstNodeNodeType, 0, 6> {
    pub const MASK_NODE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: AstNodeNodeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> AstNodeNodeType {
        AstNodeNodeType::from_raw((value & Self::MASK_NODE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<AtomicMemoryOrder, 27, 1> {
    pub const MASK_ATOMIC_MEMORY_ORDER: u32 = (1 << BIT_FIELD_SHIFT_27 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_27);

    #[inline]
    pub unsafe fn encode(value: AtomicMemoryOrder) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_27 as u32)
    }
}

impl BitField<BailoutReason, 18, 4> {
    pub const MASK_BAILOUT_REASON: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_18);

    #[inline]
    pub unsafe fn encode(value: BailoutReason) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_18 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> BailoutReason {
        BailoutReason::from_raw((value & Self::MASK_BAILOUT_REASON).wrapping_shr(BIT_FIELD_SHIFT_18 as u32) as u8)
    }
}

impl BitField<Builtin, 8, 20> {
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
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_8 as u32)
    }
}

impl BitField<CachedTieringDecision, 4, 3, u8> {
    pub const MASK_CACHED_TIERING_DECISION: u8 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4)) as u8;

    #[inline]
    pub unsafe fn encode(value: CachedTieringDecision) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> CachedTieringDecision {
        CachedTieringDecision::from_raw(
            ((value & Self::MASK_CACHED_TIERING_DECISION) as i32).wrapping_shr(BIT_FIELD_SHIFT_4 as u32),
        )
    }
}

impl BitField<SpreadPosition, 7, 2> {
    pub const MASK_SPREAD_POSITION: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode(value: SpreadPosition) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_7 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> SpreadPosition {
        SpreadPosition::from_raw((value & Self::MASK_SPREAD_POSITION).wrapping_shr(BIT_FIELD_SHIFT_7 as u32))
    }
}

impl BitField<CallFeedbackContent, 2, 1> {
    pub const MASK_CALL_FEEDBACK_CONTENT: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn decode(value: u32) -> CallFeedbackContent {
        CallFeedbackContent::from_raw(
            (value & Self::MASK_CALL_FEEDBACK_CONTENT).wrapping_shr(BIT_FIELD_SHIFT_2 as u32) as i32
        )
    }
}

impl BitField<ClassBoilerplateValueKind, 0, 2> {
    pub const MASK_VALUE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: ClassBoilerplateValueKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ClassBoilerplateValueKind {
        ClassBoilerplateValueKind::from_raw((value & Self::MASK_VALUE_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<CodeEntryCodeType, 29, 2> {
    pub const MASK_CODE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_29 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_29);

    #[inline]
    pub unsafe fn encode(value: CodeEntryCodeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_29 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CodeEntryCodeType {
        CodeEntryCodeType::from_raw((value & Self::MASK_CODE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_29 as u32) as i32)
    }
}

impl BitField<CodeKind, 0, 4> {
    pub const MASK_CODE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: CodeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CodeKind {
        CodeKind::from_raw((value & Self::MASK_CODE_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<DeoptimizeReason, 53, 7, usize> {
    pub const MASK_DEOPTIMIZE_REASON: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: DeoptimizeReason) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> DeoptimizeReason {
        DeoptimizeReason::from_raw((value & Self::MASK_DEOPTIMIZE_REASON).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u8)
    }
}

impl BitField<FastIterableState, 0, 2> {
    pub const MASK_FAST_ITERABLE_STATE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: FastIterableState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> FastIterableState {
        FastIterableState::from_raw(
            (value & Self::MASK_FAST_ITERABLE_STATE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8
        )
    }
}

impl BitField<DisposableStackState, 0, 1> {
    pub const MASK_DISPOSABLE_STACK_STATE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: DisposableStackState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn update_0(previous: u32, value: DisposableStackState) -> u32 {
        (previous & !Self::MASK_DISPOSABLE_STACK_STATE) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> DisposableStackState {
        DisposableStackState::from_raw(
            (value & Self::MASK_DISPOSABLE_STACK_STATE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl DisposeCallTypeBit {
    pub const MASK_DISPOSE_METHOD_CALL_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: DisposeMethodCallType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> DisposeMethodCallType {
        DisposeMethodCallType::from_raw(
            (value & Self::MASK_DISPOSE_METHOD_CALL_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl DisposeHintBit {
    pub const MASK_DISPOSE_METHOD_HINT: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode(value: DisposeMethodHint) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> DisposeMethodHint {
        DisposeMethodHint::from_raw(
            (value & Self::MASK_DISPOSE_METHOD_HINT).wrapping_shr(BIT_FIELD_SHIFT_1 as u32) as i32
        )
    }
}

impl BitField<ElementsKind, 0, 6> {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<ElementsKind, 2, 6, u8> {
    pub const MASK_ELEMENTS_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_6) - (1 << BIT_FIELD_SHIFT_2)) as u8;

    #[inline]
    pub unsafe fn encode(value: ElementsKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_2 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> ElementsKind {
        ElementsKind::from_raw(((value & Self::MASK_ELEMENTS_KIND) as i32).wrapping_shr(BIT_FIELD_SHIFT_2 as u32) as u8)
    }
}

impl BitField<ElementsKind, 4, 3> {
    pub const MASK_ELEMENTS_KIND: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<ExtendedMapKind, 0, 3, u8> {
    pub const MASK_EXTENDED_MAP_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode(value: ExtendedMapKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> ExtendedMapKind {
        ExtendedMapKind::from_raw(
            ((value & Self::MASK_EXTENDED_MAP_KIND) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8,
        )
    }
}

impl BitField<ExternalArrayType, 53, 4, usize> {
    pub const MASK_EXTERNAL_ARRAY_TYPE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitField<FieldIndexEncoding, 14, 2, usize> {
    pub const MASK_FIELD_INDEX_ENCODING: usize =
        (1 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_14);

    #[inline]
    pub unsafe fn encode(value: FieldIndexEncoding) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_14 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> FieldIndexEncoding {
        FieldIndexEncoding::from_raw(
            (value & Self::MASK_FIELD_INDEX_ENCODING).wrapping_shr(BIT_FIELD_SHIFT_14 as u32) as u32
        )
    }
}

impl BitField<FunctionKind, 0, 5> {
    pub const MASK_FUNCTION_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<FunctionKind, 16, 5> {
    pub const MASK_FUNCTION_KIND: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitField<FunctionSyntaxKind, 7, 3> {
    pub const MASK_FUNCTION_SYNTAX_KIND: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode(value: FunctionSyntaxKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_7 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> FunctionSyntaxKind {
        FunctionSyntaxKind::from_raw(
            (value & Self::MASK_FUNCTION_SYNTAX_KIND).wrapping_shr(BIT_FIELD_SHIFT_7 as u32) as u8
        )
    }
}

impl BitField<GlobalHandlesNodeState, 0, 2, u8> {
    pub const MASK_NODE_STATE: u8 = ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode(value: GlobalHandlesNodeState) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> GlobalHandlesNodeState {
        GlobalHandlesNodeState::from_raw(
            ((value & Self::MASK_NODE_STATE) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u32,
        )
    }
}

impl BitField<CatchPrediction, 0, 3> {
    pub const MASK_CATCH_PREDICTION: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: CatchPrediction) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CatchPrediction {
        CatchPrediction::from_raw((value & Self::MASK_CATCH_PREDICTION).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<HeapGraphEdgeType, 0, 3> {
    pub const MASK_HEAP_GRAPH_EDGE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: HeapGraphEdgeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> HeapGraphEdgeType {
        HeapGraphEdgeType::from_raw((value & Self::MASK_HEAP_GRAPH_EDGE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<HoleCheckMode, 12, 1> {
    pub const MASK_HOLE_CHECK_MODE: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);

    #[inline]
    pub unsafe fn encode(value: HoleCheckMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_12 as u32)
    }

    #[inline]
    pub unsafe fn update_12(previous: u32, value: HoleCheckMode) -> u32 {
        (previous & !Self::MASK_HOLE_CHECK_MODE) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> HoleCheckMode {
        HoleCheckMode::from_raw((value & Self::MASK_HOLE_CHECK_MODE).wrapping_shr(BIT_FIELD_SHIFT_12 as u32) as i32)
    }
}

impl BitField<InitializationFlag, 12, 1, u16> {
    pub const MASK_INITIALIZATION_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12)) as u16;

    #[inline]
    pub unsafe fn encode(value: InitializationFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_12 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> InitializationFlag {
        InitializationFlag::from_raw(
            ((value & Self::MASK_INITIALIZATION_FLAG) as i32).wrapping_shr(BIT_FIELD_SHIFT_12 as u32) as u8,
        )
    }
}

impl BitField<InitializationFlag, 4, 1> {
    pub const MASK_INITIALIZATION_FLAG: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode(value: InitializationFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> InitializationFlag {
        InitializationFlag::from_raw(
            (value & Self::MASK_INITIALIZATION_FLAG).wrapping_shr(BIT_FIELD_SHIFT_4 as u32) as u8
        )
    }
}

impl BitField<InstanceType, 20, 12> {
    pub const MASK_INSTANCE_TYPE: u32 = 0xfff00000;
}

impl BitField<InstanceType, 8, 12> {
    pub const MASK_INSTANCE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_12) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitField<IsStaticFlag, 14, 1, u16> {
    pub const MASK_IS_STATIC_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_14 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_14)) as u16;

    #[inline]
    pub unsafe fn encode(value: IsStaticFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_14 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> IsStaticFlag {
        IsStaticFlag::from_raw(
            ((value & Self::MASK_IS_STATIC_FLAG) as i32).wrapping_shr(BIT_FIELD_SHIFT_14 as u32) as u8
        )
    }
}

impl BitField<IsStaticFlag, 23, 1> {
    pub const MASK_IS_STATIC_FLAG: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode(value: IsStaticFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_23 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> IsStaticFlag {
        IsStaticFlag::from_raw((value & Self::MASK_IS_STATIC_FLAG).wrapping_shr(BIT_FIELD_SHIFT_23 as u32) as u8)
    }
}

impl BitField<DateTimeStyle, 3, 3> {
    pub const MASK_DATE_TIME_STYLE: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitField<DateTimeStyle, 6, 3> {
    pub const MASK_DATE_TIME_STYLE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<HourCycle, 0, 3> {
    pub const MASK_HOUR_CYCLE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: HourCycle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> HourCycle {
        HourCycle::from_raw((value & Self::MASK_HOUR_CYCLE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<JSDisplayNamesFallback, 2, 1> {
    pub const MASK_JS_DISPLAY_NAMES_FALLBACK: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode(value: JSDisplayNamesFallback) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_2 as u32)
    }

    #[inline]
    pub unsafe fn update_2(previous: u32, value: JSDisplayNamesFallback) -> u32 {
        (previous & !Self::MASK_JS_DISPLAY_NAMES_FALLBACK) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSDisplayNamesFallback {
        JSDisplayNamesFallback::from_raw(
            (value & Self::MASK_JS_DISPLAY_NAMES_FALLBACK).wrapping_shr(BIT_FIELD_SHIFT_2 as u32) as i32,
        )
    }
}

impl BitField<LanguageDisplay, 3, 1> {
    pub const MASK_LANGUAGE_DISPLAY: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: LanguageDisplay) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn update_3(previous: u32, value: LanguageDisplay) -> u32 {
        (previous & !Self::MASK_LANGUAGE_DISPLAY) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LanguageDisplay {
        LanguageDisplay::from_raw((value & Self::MASK_LANGUAGE_DISPLAY).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as i32)
    }
}

impl BitField<JSDisplayNamesStyle, 0, 2> {
    pub const MASK_JS_DISPLAY_NAMES_STYLE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSDisplayNamesStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSDisplayNamesStyle {
        JSDisplayNamesStyle::from_raw(
            (value & Self::MASK_JS_DISPLAY_NAMES_STYLE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl BitField<JSDurationFormatDisplay, 0, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<JSDurationFormatDisplay, 1, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);
}

impl BitField<JSDurationFormatDisplay, 2, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<JSDurationFormatDisplay, 3, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);
}

impl BitField<JSDurationFormatDisplay, 4, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<JSDurationFormatDisplay, 5, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitField<JSDurationFormatDisplay, 6, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<JSDurationFormatDisplay, 7, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitField<JSDurationFormatDisplay, 8, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitField<JSDurationFormatDisplay, 9, 1> {
    pub const MASK_JS_DURATION_FORMAT_DISPLAY: u32 =
        (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_9);
}

impl BitField<FieldStyle, 10, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_10);
}

impl BitField<FieldStyle, 13, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_13);
}

impl BitField<FieldStyle, 16, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_16 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_16);
}

impl BitField<FieldStyle, 19, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_19 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_19);
}

impl BitField<FieldStyle, 2, 2> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<FieldStyle, 22, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_22 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_22);
}

impl BitField<FieldStyle, 25, 3> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_25);
}

impl BitField<FieldStyle, 4, 2> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<FieldStyle, 6, 2> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);
}

impl BitField<FieldStyle, 8, 2> {
    pub const MASK_FIELD_STYLE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitField<JSDurationFormatSeparator, 28, 2> {
    pub const MASK_JS_DURATION_FORMAT_SEPARATOR: u32 =
        (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_28);

    #[inline]
    pub unsafe fn encode(value: JSDurationFormatSeparator) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_28 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormatSeparator {
        JSDurationFormatSeparator::from_raw(
            (value & Self::MASK_JS_DURATION_FORMAT_SEPARATOR).wrapping_shr(BIT_FIELD_SHIFT_28 as u32) as i32,
        )
    }
}

impl BitField<JSDurationFormatStyle, 0, 2> {
    pub const MASK_JS_DURATION_FORMAT_STYLE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSDurationFormatStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSDurationFormatStyle {
        JSDurationFormatStyle::from_raw(
            (value & Self::MASK_JS_DURATION_FORMAT_STYLE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl BitField<JSListFormatStyle, 0, 2> {
    pub const MASK_JS_LIST_FORMAT_STYLE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSListFormatStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSListFormatStyle {
        JSListFormatStyle::from_raw(
            (value & Self::MASK_JS_LIST_FORMAT_STYLE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32
        )
    }
}

impl BitField<JSListFormatType, 2, 2> {
    pub const MASK_JS_LIST_FORMAT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode(value: JSListFormatType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_2 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSListFormatType {
        JSListFormatType::from_raw(
            (value & Self::MASK_JS_LIST_FORMAT_TYPE).wrapping_shr(BIT_FIELD_SHIFT_2 as u32) as i32
        )
    }
}

impl BitField<JSPluralRulesType, 0, 1> {
    pub const MASK_JS_PLURAL_RULES_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSPluralRulesType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn update_0(previous: u32, value: JSPluralRulesType) -> u32 {
        (previous & !Self::MASK_JS_PLURAL_RULES_TYPE) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSPluralRulesType {
        JSPluralRulesType::from_raw(
            (value & Self::MASK_JS_PLURAL_RULES_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32
        )
    }
}

impl BitField<JSRelativeTimeFormatNumeric, 0, 1> {
    pub const MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSRelativeTimeFormatNumeric) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn update_0(previous: u32, value: JSRelativeTimeFormatNumeric) -> u32 {
        (previous & !Self::MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSRelativeTimeFormatNumeric {
        JSRelativeTimeFormatNumeric::from_raw(
            (value & Self::MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl BitField<JSSegmenterGranularity, 0, 2> {
    pub const MASK_JS_SEGMENTER_GRANULARITY: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: JSSegmenterGranularity) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> JSSegmenterGranularity {
        JSSegmenterGranularity::from_raw(
            (value & Self::MASK_JS_SEGMENTER_GRANULARITY).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32,
        )
    }
}

impl BitField<JsonContinuationType, 0, 2> {
    pub const MASK_JSON_CONTINUATION_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    pub const MASK_JSON_CONTINUATION_TYPE_2: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn decode(value: u32) -> JsonContinuationType {
        JsonContinuationType::from_raw_u8(
            (value & Self::MASK_JSON_CONTINUATION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8,
        )
    }

    #[inline]
    pub unsafe fn decode_json_continuation_type(value: u32) -> JsonContinuationType {
        JsonContinuationType::from_raw_u16(
            (value & Self::MASK_JSON_CONTINUATION_TYPE_2).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8,
        )
    }
}

impl BitField<KeyedAccessStoreMode, 6, 2> {
    pub const MASK_KEYED_ACCESS_STORE_MODE: u32 =
        (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode(value: KeyedAccessStoreMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_6 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> KeyedAccessStoreMode {
        KeyedAccessStoreMode::from_raw(
            (value & Self::MASK_KEYED_ACCESS_STORE_MODE).wrapping_shr(BIT_FIELD_SHIFT_6 as u32) as u8,
        )
    }
}

impl BitField<LanguageMode, 0, 1, u8> {
    pub const MASK_LANGUAGE_MODE: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode(value: LanguageMode) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> LanguageMode {
        LanguageMode::from_raw(((value & Self::MASK_LANGUAGE_MODE) != 0) as u8)
    }
}

impl BitField<LanguageMode, 0, 1> {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<LanguageMode, 12, 1> {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitField<LanguageMode, 4, 1> {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_4);
}

impl BitField<LanguageMode, 5, 1> {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);
}

impl BitField<LanguageMode, 7, 1> {
    pub const MASK_LANGUAGE_MODE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitField<LocationType, 0, 1> {
    pub const MASK_LOCATION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: LocationType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LocationType {
        LocationType::from_raw((value & Self::MASK_LOCATION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<LiteralType, 7, 4> {
    pub const MASK_LITERAL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode(value: LiteralType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_7 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LiteralType {
        LiteralType::from_raw((value & Self::MASK_LITERAL_TYPE).wrapping_shr(BIT_FIELD_SHIFT_7 as u32))
    }
}

impl BitField<DepthKind, 0, 2> {
    pub const MASK_DEPTH_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: DepthKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> DepthKind {
        DepthKind::from_raw((value & Self::MASK_DEPTH_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<LoadHandlerKind, 0, 4> {
    pub const MASK_LOAD_HANDLER_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: LoadHandlerKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LoadHandlerKind {
        LoadHandlerKind::from_raw((value & Self::MASK_LOAD_HANDLER_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<CodeTag, 0, 4> {
    pub const MASK_CODE_TAG: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: CodeTag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CodeTag {
        CodeTag::from_raw((value & Self::MASK_CODE_TAG).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<MachineRepresentation, 0, 5> {
    pub const MASK_MACHINE_REPRESENTATION: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: MachineRepresentation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> MachineRepresentation {
        MachineRepresentation::from_raw(
            (value & Self::MASK_MACHINE_REPRESENTATION).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8,
        )
    }
}

impl BitField<MachineRepresentation, 4, 8, usize> {
    pub const MASK_MACHINE_REPRESENTATION: usize =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode(value: MachineRepresentation) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_4 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> MachineRepresentation {
        MachineRepresentation::from_raw(
            (value & Self::MASK_MACHINE_REPRESENTATION).wrapping_shr(BIT_FIELD_SHIFT_4 as u32) as u8,
        )
    }
}

impl BitField<MaybeAssignedFlag, 13, 1, u16> {
    pub const MASK_MAYBE_ASSIGNED_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_13 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_13)) as u16;

    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_13 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> MaybeAssignedFlag {
        MaybeAssignedFlag::from_raw(
            ((value & Self::MASK_MAYBE_ASSIGNED_FLAG) as i32).wrapping_shr(BIT_FIELD_SHIFT_13 as u32) as u8,
        )
    }
}

impl BitField<MaybeAssignedFlag, 5, 1> {
    pub const MASK_MAYBE_ASSIGNED_FLAG: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode(value: MaybeAssignedFlag) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_5 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> MaybeAssignedFlag {
        MaybeAssignedFlag::from_raw(
            (value & Self::MASK_MAYBE_ASSIGNED_FLAG).wrapping_shr(BIT_FIELD_SHIFT_5 as u32) as u8
        )
    }
}

impl BitField<MaybeAssignedFlag, 53, 1, usize> {
    pub const MASK_MAYBE_ASSIGNED_FLAG: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);
}

impl BitField<HashFieldType, 0, 2> {
    pub const MASK_HASH_FIELD_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: HashFieldType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> HashFieldType {
        HashFieldType::from_raw((value & Self::MASK_HASH_FIELD_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<ParseRestriction, 5, 1> {
    pub const MASK_PARSE_RESTRICTION: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode(value: ParseRestriction) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_5 as u32)
    }

    #[inline]
    pub unsafe fn update_5(previous: u32, value: ParseRestriction) -> u32 {
        (previous & !Self::MASK_PARSE_RESTRICTION) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ParseRestriction {
        ParseRestriction::from_raw(((value & Self::MASK_PARSE_RESTRICTION) != 0) as u8)
    }
}

impl BitField<ExpressionType, 4, 4> {
    pub const MASK_EXPRESSION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode(value: ExpressionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ExpressionType {
        ExpressionType::from_raw((value & Self::MASK_EXPRESSION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_4 as u32))
    }
}

impl BitField<PreParserExpressionType, 0, 3> {
    pub const MASK_PRE_PARSER_EXPRESSION_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: PreParserExpressionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PreParserExpressionType {
        PreParserExpressionType::from_raw(
            (value & Self::MASK_PRE_PARSER_EXPRESSION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32),
        )
    }
}

impl BitField<PreParserIdentifierType, 4, 8> {
    pub const MASK_PRE_PARSER_IDENTIFIER_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_4);

    #[inline]
    pub unsafe fn encode(value: PreParserIdentifierType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PreParserIdentifierType {
        PreParserIdentifierType::from_raw(
            (value & Self::MASK_PRE_PARSER_IDENTIFIER_TYPE).wrapping_shr(BIT_FIELD_SHIFT_4 as u32) as u8,
        )
    }
}

impl BitField<PrivateSymbolKind, 0, 2> {
    pub const MASK_PRIVATE_SYMBOL_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: PrivateSymbolKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PrivateSymbolKind {
        PrivateSymbolKind::from_raw(
            (value & Self::MASK_PRIVATE_SYMBOL_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8
        )
    }
}

impl BitField<PropertyAttributes, 2, 3, u32> {
    pub const MASK_PROPERTY_ATTRIBUTES: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_2);
}

impl BitField<PropertyCellType, 5, 3> {
    pub const MASK_PROPERTY_CELL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode(value: PropertyCellType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_5 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyCellType {
        PropertyCellType::from_raw((value & Self::MASK_PROPERTY_CELL_TYPE).wrapping_shr(BIT_FIELD_SHIFT_5 as u32) as i32)
    }
}

impl BitField<PropertyConstness, 1, 1> {
    pub const MASK_PROPERTY_CONSTNESS: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode(value: PropertyConstness) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyConstness {
        PropertyConstness::from_raw(
            (value & Self::MASK_PROPERTY_CONSTNESS).wrapping_shr(BIT_FIELD_SHIFT_1 as u32) as i32
        )
    }
}

impl BitField<PropertyConstness, 53, 1, usize> {
    pub const MASK_PROPERTY_CONSTNESS: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: PropertyConstness) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> PropertyConstness {
        PropertyConstness::from_raw(
            (value & Self::MASK_PROPERTY_CONSTNESS).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32
        )
    }
}

impl BitField<PropertyKind, 0, 1> {
    pub const MASK_PROPERTY_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: PropertyKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyKind {
        PropertyKind::from_raw((value & Self::MASK_PROPERTY_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<PropertyLocation, 5, 1> {
    pub const MASK_PROPERTY_LOCATION: u32 = (1 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_5);

    #[inline]
    pub unsafe fn encode(value: PropertyLocation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_5 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> PropertyLocation {
        PropertyLocation::from_raw((value & Self::MASK_PROPERTY_LOCATION).wrapping_shr(BIT_FIELD_SHIFT_5 as u32) as i32)
    }
}

impl BitField<ReturnStatementType, 6, 2> {
    pub const MASK_RETURN_STATEMENT_TYPE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode(value: ReturnStatementType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_6 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ReturnStatementType {
        ReturnStatementType::from_raw((value & Self::MASK_RETURN_STATEMENT_TYPE).wrapping_shr(BIT_FIELD_SHIFT_6 as u32))
    }
}

impl BitField<ScopeType, 0, 4> {
    pub const MASK_SCOPE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: ScopeType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ScopeType {
        ScopeType::from_raw((value & Self::MASK_SCOPE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<CompilationKind, 0, 3> {
    pub const MASK_COMPILATION_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: CompilationKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CompilationKind {
        CompilationKind::from_raw((value & Self::MASK_COMPILATION_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<ScriptCompilationState, 3, 1> {
    pub const MASK_COMPILATION_STATE: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: ScriptCompilationState) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn update_3(previous: u32, value: ScriptCompilationState) -> u32 {
        (previous & !Self::MASK_COMPILATION_STATE) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ScriptCompilationState {
        ScriptCompilationState::from_raw(
            (value & Self::MASK_COMPILATION_STATE).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as i32
        )
    }
}

impl BitField<SpecialValueType, 0, 2> {
    pub const MASK_SPECIAL_VALUE_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: SpecialValueType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> SpecialValueType {
        SpecialValueType::from_raw((value & Self::MASK_SPECIAL_VALUE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<SpeculationMode, 0, 2> {
    pub const MASK_SPECULATION_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);
}

impl BitField<SpeculationMode, 28, 2> {
    pub const MASK_SPECULATION_MODE: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_28);
}

impl BitField<StoreHandlerKind, 0, 4> {
    pub const MASK_STORE_HANDLER_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: StoreHandlerKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> StoreHandlerKind {
        StoreHandlerKind::from_raw((value & Self::MASK_STORE_HANDLER_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<OnAbruptResume, 7, 1> {
    pub const MASK_ON_ABRUPT_RESUME: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_7);

    #[inline]
    pub unsafe fn encode(value: OnAbruptResume) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_7 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> OnAbruptResume {
        OnAbruptResume::from_raw((value & Self::MASK_ON_ABRUPT_RESUME).wrapping_shr(BIT_FIELD_SHIFT_7 as u32))
    }
}

impl BitField<TokenValue, 6, 8> {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_8) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn update_6(previous: u32, value: TokenValue) -> u32 {
        (previous & !Self::MASK_TOKEN_VALUE) | Self::encode::<{ BIT_FIELD_SHIFT_6 }>(value)
    }
}

impl BitField<TokenValue, 7, 7> {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitField<TokenValue, 8, 7> {
    pub const MASK_TOKEN_VALUE: u32 = (1 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_7) - (1 << BIT_FIELD_SHIFT_8);
}

impl BitField<TypedArrayAccessMode, 53, 1, usize> {
    pub const MASK_TYPED_ARRAY_ACCESS_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: TypedArrayAccessMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> TypedArrayAccessMode {
        TypedArrayAccessMode::from_raw(
            (value & Self::MASK_TYPED_ARRAY_ACCESS_MODE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32,
        )
    }
}

impl BitField<ForceHoleInitializationFlag, 8, 2, u16> {
    pub const MASK_FORCE_HOLE_INITIALIZATION_FLAG: u16 =
        ((1i32 << BIT_FIELD_SHIFT_8 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_8)) as u16;

    #[inline]
    pub unsafe fn encode(value: ForceHoleInitializationFlag) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u16 as i32).wrapping_shl(BIT_FIELD_SHIFT_8 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> ForceHoleInitializationFlag {
        ForceHoleInitializationFlag::from_raw(
            ((value & Self::MASK_FORCE_HOLE_INITIALIZATION_FLAG) as i32).wrapping_shr(BIT_FIELD_SHIFT_8 as u32) as u32,
        )
    }
}

impl BitField<HoleCheckState, 10, 2, u16> {
    pub const MASK_HOLE_CHECK_STATE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_10)) as u16;

    #[inline]
    pub unsafe fn encode(value: HoleCheckState) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_10 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> HoleCheckState {
        HoleCheckState::from_raw(
            ((value & Self::MASK_HOLE_CHECK_STATE) as i32).wrapping_shr(BIT_FIELD_SHIFT_10 as u32) as u8
        )
    }
}

impl BitField<VariableAllocationInfo, 12, 2> {
    pub const MASK_VARIABLE_ALLOCATION_INFO: u32 =
        (1 << BIT_FIELD_SHIFT_12 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_12);
}

impl BitField<VariableAllocationInfo, 7, 2> {
    pub const MASK_VARIABLE_ALLOCATION_INFO: u32 =
        (1 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_7);
}

impl BitField<VariableKind, 4, 3, u16> {
    pub const MASK_VARIABLE_KIND: u16 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_4)) as u16;

    #[inline]
    pub unsafe fn encode(value: VariableKind) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(BIT_FIELD_SHIFT_4 as u32) as u16
    }

    #[inline]
    pub unsafe fn decode(value: u16) -> VariableKind {
        VariableKind::from_raw(((value & Self::MASK_VARIABLE_KIND) as i32).wrapping_shr(BIT_FIELD_SHIFT_4 as u32) as u8)
    }
}

impl BitField<VariableLocation, 0, 4, u16> {
    pub const MASK_VARIABLE_LOCATION: u16 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitField<VariableLocation, 7, 3, u16> {
    pub const MASK_VARIABLE_LOCATION: u16 =
        ((1i32 << BIT_FIELD_SHIFT_7 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_7)) as u16;
}

impl BitField<VariableMode, 0, 4> {
    pub const MASK_VARIABLE_MODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: VariableMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> VariableMode {
        VariableMode::from_raw((value & Self::MASK_VARIABLE_MODE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<VariableMode, 0, 4, u16> {
    pub const MASK_VARIABLE_MODE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_0)) as u16;
}

impl BitField<VariableMode, 4, 4, u16> {
    pub const MASK_VARIABLE_MODE: u16 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_4)) as u16;
}

impl BitField<WeaknessType, 3, 2, u8> {
    pub const MASK_WEAKNESS_TYPE: u8 =
        ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3)) as u8;

    #[inline]
    pub unsafe fn encode(value: WeaknessType) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> WeaknessType {
        WeaknessType::from_raw(((value & Self::MASK_WEAKNESS_TYPE) as i32).wrapping_shr(BIT_FIELD_SHIFT_3 as u32))
    }
}

impl AddressingModeField {
    pub const MASK_ADDRESSING_MODE: u32 = (1 << BIT_FIELD_SHIFT_10 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_10);

    #[inline]
    pub unsafe fn encode(value: AddressingMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_10 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> AddressingMode {
        AddressingMode::from_raw((value & Self::MASK_ADDRESSING_MODE).wrapping_shr(BIT_FIELD_SHIFT_10 as u32) as u8)
    }
}

impl ArchOpcodeField {
    pub const MASK_ARCH_OPCODE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_10) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: ArchOpcode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ArchOpcode {
        ArchOpcode::from_raw((value & Self::MASK_ARCH_OPCODE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl AtomicWidthField {
    pub const MASK_ATOMIC_WIDTH: u32 = (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_26);

    #[inline]
    pub unsafe fn encode(value: AtomicWidth) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_26 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> AtomicWidth {
        AtomicWidth::from_raw((value & Self::MASK_ATOMIC_WIDTH).wrapping_shr(BIT_FIELD_SHIFT_26 as u32) as i32)
    }
}

impl BitField<CallFeedbackRelation, 26, 2> {
    pub const MASK_CALL_FEEDBACK_RELATION: u32 =
        (1 << BIT_FIELD_SHIFT_26 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_26);

    #[inline]
    pub unsafe fn encode(value: CallFeedbackRelation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_26 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> CallFeedbackRelation {
        CallFeedbackRelation::from_raw(
            (value & Self::MASK_CALL_FEEDBACK_RELATION).wrapping_shr(BIT_FIELD_SHIFT_26 as u32) as i32,
        )
    }
}

impl FlagsConditionField {
    pub const MASK_FLAGS_CONDITION: u32 = (1 << BIT_FIELD_SHIFT_18 << BIT_FIELD_SIZE_5) - (1 << BIT_FIELD_SHIFT_18);

    #[inline]
    pub unsafe fn encode(value: FlagsCondition) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_18 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> FlagsCondition {
        FlagsCondition::from_raw((value & Self::MASK_FLAGS_CONDITION).wrapping_shr(BIT_FIELD_SHIFT_18 as u32) as u8)
    }
}

impl FlagsModeField {
    pub const MASK_FLAGS_MODE: u32 = (1 << BIT_FIELD_SHIFT_15 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_15);

    #[inline]
    pub unsafe fn encode(value: FlagsMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_15 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> FlagsMode {
        FlagsMode::from_raw((value & Self::MASK_FLAGS_MODE).wrapping_shr(BIT_FIELD_SHIFT_15 as u32))
    }
}

impl BitField<ImmediateType, 3, 2, usize> {
    pub const MASK_IMMEDIATE_TYPE: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: ImmediateType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> ImmediateType {
        ImmediateType::from_raw((value & Self::MASK_IMMEDIATE_TYPE).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as u32)
    }
}

impl BitField<InstructionOperandKind, 0, 3, usize> {
    pub const MASK_INSTRUCTION_OPERAND_KIND: usize =
        (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: InstructionOperandKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> InstructionOperandKind {
        InstructionOperandKind::from_raw(
            (value & Self::MASK_INSTRUCTION_OPERAND_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u32,
        )
    }
}

impl LaneSizeField {
    pub const MASK_LANE_SIZE: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode(value: LaneSize) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_23 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LaneSize {
        LaneSize::from_raw((value & Self::MASK_LANE_SIZE).wrapping_shr(BIT_FIELD_SHIFT_23 as u32) as u8)
    }
}

impl BitField<LocationKind, 3, 1, usize> {
    pub const MASK_LOCATION_KIND: usize = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: LocationKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> LocationKind {
        LocationKind::from_raw((value & Self::MASK_LOCATION_KIND).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as u32)
    }
}

impl AccessModeField {
    pub const MASK_MEMORY_ACCESS_MODE: u32 = (1 << BIT_FIELD_SHIFT_28 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_28);

    #[inline]
    pub unsafe fn encode(value: MemoryAccessMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_28 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> MemoryAccessMode {
        MemoryAccessMode::from_raw((value & Self::MASK_MEMORY_ACCESS_MODE).wrapping_shr(BIT_FIELD_SHIFT_28 as u32))
    }
}

impl RecordWriteModeField {
    pub const MASK_RECORD_WRITE_MODE: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode(value: RecordWriteMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_23 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> RecordWriteMode {
        RecordWriteMode::from_raw((value & Self::MASK_RECORD_WRITE_MODE).wrapping_shr(BIT_FIELD_SHIFT_23 as u32) as i32)
    }
}

impl BitField<StackCheckKind, 23, 2> {
    pub const MASK_STACK_CHECK_KIND: u32 = (1 << BIT_FIELD_SHIFT_23 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_23);

    #[inline]
    pub unsafe fn encode(value: StackCheckKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_23 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> StackCheckKind {
        StackCheckKind::from_raw((value & Self::MASK_STACK_CHECK_KIND).wrapping_shr(BIT_FIELD_SHIFT_23 as u32) as u8)
    }
}

impl BitField<SlotUseKind, 20, 2> {
    pub const MASK_SLOT_USE_KIND: u32 = (1 << BIT_FIELD_SHIFT_20 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_20);

    #[inline]
    pub unsafe fn encode(value: SlotUseKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_20 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> SlotUseKind {
        SlotUseKind::from_raw((value & Self::MASK_SLOT_USE_KIND).wrapping_shr(BIT_FIELD_SHIFT_20 as u32))
    }
}

impl BitField<SpillType, 24, 2> {
    pub const MASK_SPILL_TYPE: u32 = (1 << BIT_FIELD_SHIFT_24 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_24);

    #[inline]
    pub unsafe fn encode(value: SpillType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_24 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> SpillType {
        SpillType::from_raw((value & Self::MASK_SPILL_TYPE).wrapping_shr(BIT_FIELD_SHIFT_24 as u32) as u8)
    }
}

impl BitField<ExtendedPolicy, 36, 3, usize> {
    pub const MASK_EXTENDED_POLICY: usize = (1 << BIT_FIELD_SHIFT_36 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_36);

    #[inline]
    pub unsafe fn encode(value: ExtendedPolicy) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_36 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> ExtendedPolicy {
        ExtendedPolicy::from_raw((value & Self::MASK_EXTENDED_POLICY).wrapping_shr(BIT_FIELD_SHIFT_36 as u32) as u32)
    }
}

impl BitField<UsePositionHintType, 2, 3> {
    pub const MASK_USE_POSITION_HINT_TYPE: u32 =
        (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode(value: UsePositionHintType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_2 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> UsePositionHintType {
        UsePositionHintType::from_raw(
            (value & Self::MASK_USE_POSITION_HINT_TYPE).wrapping_shr(BIT_FIELD_SHIFT_2 as u32) as u8,
        )
    }
}

impl BitField<UsePositionType, 0, 2> {
    pub const MASK_USE_POSITION_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: UsePositionType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> UsePositionType {
        UsePositionType::from_raw((value & Self::MASK_USE_POSITION_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl VectorLengthField {
    pub const MASK_VECTOR_LENGTH: u32 = (1 << BIT_FIELD_SHIFT_25 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_25);

    #[inline]
    pub unsafe fn encode(value: VectorLength) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_25 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> VectorLength {
        VectorLength::from_raw((value & Self::MASK_VECTOR_LENGTH).wrapping_shr(BIT_FIELD_SHIFT_25 as u32) as u8)
    }
}

impl BitField<AssertCondition, 60, 4, usize> {
    pub const MASK_ASSERT_CONDITION: usize = 0xf000000000000000;

    #[inline]
    pub unsafe fn encode(value: AssertCondition) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_60 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> AssertCondition {
        AssertCondition::from_raw((value & Self::MASK_ASSERT_CONDITION).wrapping_shr(BIT_FIELD_SHIFT_60 as u32) as i32)
    }
}

impl BitField<BuiltinStringPrototypeCharCodeOrCodePointAtMode, 53, 1, usize> {
    pub const MASK_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: BuiltinStringPrototypeCharCodeOrCodePointAtMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> BuiltinStringPrototypeCharCodeOrCodePointAtMode {
        BuiltinStringPrototypeCharCodeOrCodePointAtMode::from_raw(
            (value & Self::MASK_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT_MODE)
                .wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u32,
        )
    }
}

impl BitField<CallKnownApiFunctionMode, 53, 2, usize> {
    pub const MASK_CALL_KNOWN_API_FUNCTION_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: CallKnownApiFunctionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> CallKnownApiFunctionMode {
        CallKnownApiFunctionMode::from_raw(
            (value & Self::MASK_CALL_KNOWN_API_FUNCTION_MODE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u32,
        )
    }
}

impl BitField<CheckType, 53, 1, usize> {
    pub const MASK_CHECK_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: CheckType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> CheckType {
        CheckType::from_raw((value & Self::MASK_CHECK_TYPE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32)
    }
}

impl BitField<LoadType, 53, 3, usize> {
    pub const MASK_LOAD_TYPE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: LoadType) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> LoadType {
        LoadType::from_raw((value & Self::MASK_LOAD_TYPE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32)
    }
}

impl BitField<BasicBlockType, 0, 2> {
    pub const MASK_BASIC_BLOCK_TYPE: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: BasicBlockType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> BasicBlockType {
        BasicBlockType::from_raw((value & Self::MASK_BASIC_BLOCK_TYPE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl BitField<NumberConversionMode, 53, 1, usize> {
    pub const MASK_NUMBER_CONVERSION_MODE: usize =
        (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: NumberConversionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> NumberConversionMode {
        NumberConversionMode::from_raw(
            (value & Self::MASK_NUMBER_CONVERSION_MODE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32,
        )
    }
}

impl BitField<OpProperties, 32, 16, usize> {
    pub const MASK_OP_PROPERTIES: usize = (1 << BIT_FIELD_SHIFT_32 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_32);

    #[inline]
    pub unsafe fn encode(value: OpProperties) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value).to_u32() as usize).wrapping_shl(BIT_FIELD_SHIFT_32 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> OpProperties {
        OpProperties::new((value & Self::MASK_OP_PROPERTIES).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) as u32)
    }
}

impl BitField<AttachedDeoptInfo, 1, 3> {
    pub const MASK_ATTACHED_DEOPT_INFO: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn decode(value: u32) -> AttachedDeoptInfo {
        AttachedDeoptInfo::from_raw(
            (value & Self::MASK_ATTACHED_DEOPT_INFO).wrapping_shr(BIT_FIELD_SHIFT_1 as u32) as i32
        )
    }
}

impl BitField<Opcode, 0, 16, usize> {
    pub const MASK_OPCODE: usize = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_16) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: Opcode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> Opcode {
        Opcode::from_raw((value & Self::MASK_OPCODE).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u16)
    }
}

impl BitField<StoreMapKind, 53, 3, usize> {
    pub const MASK_STORE_MAP_KIND: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: StoreMapKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> StoreMapKind {
        StoreMapKind::from_raw((value & Self::MASK_STORE_MAP_KIND).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as i32)
    }
}

impl BitField<ThrowFunction, 53, 4, usize> {
    pub const MASK_THROW_FUNCTION: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: ThrowFunction) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> ThrowFunction {
        ThrowFunction::from_raw((value & Self::MASK_THROW_FUNCTION).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u8)
    }
}

impl BitField<ConversionMode, 53, 1, usize> {
    pub const MASK_CONVERSION_MODE: usize = (1 << BIT_FIELD_SHIFT_53 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_53);

    #[inline]
    pub unsafe fn encode(value: ConversionMode) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_53 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> ConversionMode {
        ConversionMode::from_raw((value & Self::MASK_CONVERSION_MODE).wrapping_shr(BIT_FIELD_SHIFT_53 as u32) as u32)
    }
}

impl BitField<ValueRepresentation, 9, 4> {
    pub const MASK_VALUE_REPRESENTATION: u32 = (1 << BIT_FIELD_SHIFT_9 << BIT_FIELD_SIZE_4) - (1 << BIT_FIELD_SHIFT_9);

    #[inline]
    pub unsafe fn encode(value: ValueRepresentation) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_9 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ValueRepresentation {
        ValueRepresentation::from_raw(
            (value & Self::MASK_VALUE_REPRESENTATION).wrapping_shr(BIT_FIELD_SHIFT_9 as u32) as u8
        )
    }
}

impl BitField<LookaroundType, 1, 1> {
    pub const MASK_LOOKAROUND_TYPE: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode(value: LookaroundType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32)
    }

    #[inline]
    pub unsafe fn update_1(previous: u32, value: LookaroundType) -> u32 {
        (previous & !Self::MASK_LOOKAROUND_TYPE) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> LookaroundType {
        LookaroundType::from_raw((value & Self::MASK_LOOKAROUND_TYPE).wrapping_shr(BIT_FIELD_SHIFT_1 as u32))
    }
}

impl BitField<ParkedGrant, 3, 2> {
    pub const MASK_PARKED_GRANT: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: ParkedGrant) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ParkedGrant {
        ParkedGrant::from_raw((value & Self::MASK_PARKED_GRANT).wrapping_shr(BIT_FIELD_SHIFT_3 as u32) as u8)
    }
}

impl BitField<TriBool, 0, 2> {
    pub const MASK_TRI_BOOL: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: TriBool) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> TriBool {
        TriBool::from_raw((value & Self::MASK_TRI_BOOL).wrapping_shr(BIT_FIELD_SHIFT_0 as u32))
    }
}

impl BitField<ConstantExpressionKind, 60, 3, usize> {
    pub const MASK_CONSTANT_EXPRESSION_KIND: usize =
        (1 << BIT_FIELD_SHIFT_60 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_60);

    #[inline]
    pub unsafe fn encode(value: ConstantExpressionKind) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(BIT_FIELD_SHIFT_60 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: usize) -> ConstantExpressionKind {
        ConstantExpressionKind::from_raw(
            (value & Self::MASK_CONSTANT_EXPRESSION_KIND).wrapping_shr(BIT_FIELD_SHIFT_60 as u32) as i32,
        )
    }
}

impl IsExactField {
    pub const MASK_EXACTNESS: u32 = (1 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_3);

    #[inline]
    pub unsafe fn encode(value: Exactness) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_3 as u32)
    }

    #[inline]
    pub unsafe fn update_3(previous: u32, value: Exactness) -> u32 {
        (previous & !Self::MASK_EXACTNESS) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> Exactness { Exactness::from_raw(((value & Self::MASK_EXACTNESS) != 0) as u8) }
}

impl BitField<ExecutionTier, 0, 2, u8> {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0)) as u8;
}

impl BitField<ExecutionTier, 2, 2, u8> {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_2)) as u8;
}

impl BitField<ExecutionTier, 3, 2, u8> {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_3 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_3)) as u8;
}

impl BitField<ExecutionTier, 4, 2, u8> {
    pub const MASK_EXECUTION_TIER: u8 =
        ((1i32 << BIT_FIELD_SHIFT_4 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_4)) as u8;
}

impl BitField<ForDebugging, 5, 2, u8> {
    pub const MASK_FOR_DEBUGGING: u8 =
        ((1i32 << BIT_FIELD_SHIFT_5 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_5)) as u8;

    #[inline]
    pub unsafe fn encode(value: ForDebugging) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_5 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> ForDebugging {
        ForDebugging::from_raw(((value & Self::MASK_FOR_DEBUGGING) as i32).wrapping_shr(BIT_FIELD_SHIFT_5 as u32) as i8)
    }
}

impl IsNullableField {
    pub const MASK_NULLABILITY: u32 = (1 << BIT_FIELD_SHIFT_2 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_2);

    #[inline]
    pub unsafe fn encode(value: Nullability) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_2 as u32)
    }

    #[inline]
    pub unsafe fn update_2(previous: u32, value: Nullability) -> u32 {
        (previous & !Self::MASK_NULLABILITY) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> Nullability {
        Nullability::from_raw(((value & Self::MASK_NULLABILITY) != 0) as u8)
    }
}

impl BitField<Promise, 1, 1> {
    pub const MASK_PROMISE: u32 = (1 << BIT_FIELD_SHIFT_1 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_1);

    #[inline]
    pub unsafe fn encode(value: Promise) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_1 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> Promise {
        Promise::from_raw((value & Self::MASK_PROMISE).wrapping_shr(BIT_FIELD_SHIFT_1 as u32) as i32)
    }
}

impl RefTypeKindField {
    pub const MASK_REF_TYPE_KIND: u32 = (1 << BIT_FIELD_SHIFT_6 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_6);

    #[inline]
    pub unsafe fn encode(value: RefTypeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_6 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> RefTypeKind {
        RefTypeKind::from_raw((value & Self::MASK_REF_TYPE_KIND).wrapping_shr(BIT_FIELD_SHIFT_6 as u32) as u8)
    }
}

impl BitField<Suspend, 0, 1> {
    pub const MASK_SUSPEND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_1) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: Suspend) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn update_0(previous: u32, value: Suspend) -> u32 {
        (previous & !Self::MASK_SUSPEND) | Self::encode(value)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> Suspend {
        Suspend::from_raw((value & Self::MASK_SUSPEND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as i32)
    }
}

impl TypeKindField {
    pub const MASK_TYPE_KIND: u32 = (1 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_2) - (1 << BIT_FIELD_SHIFT_0);

    #[inline]
    pub unsafe fn encode(value: TypeKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> TypeKind {
        TypeKind::from_raw((value & Self::MASK_TYPE_KIND).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u8)
    }
}

impl BitField<WasmCodeKind, 0, 3, u8> {
    pub const MASK_WASM_CODE_KIND: u8 =
        ((1i32 << BIT_FIELD_SHIFT_0 << BIT_FIELD_SIZE_3) - (1 << BIT_FIELD_SHIFT_0)) as u8;

    #[inline]
    pub unsafe fn encode(value: WasmCodeKind) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode(value: u8) -> WasmCodeKind {
        WasmCodeKind::from_raw(
            ((value & Self::MASK_WASM_CODE_KIND) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u32
        )
    }
}

impl BitField<u32, 17, 10, usize> {
    pub const LAST_USED_BIT: i32 = BIT_FIELD_SHIFT_17 + BIT_FIELD_SIZE_10 - 1;

    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<i32, 29, 3> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 3, 29> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_29;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<i32, 4, 28> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 3, usize> {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 0, 8, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_8;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 1, 31, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_31;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 2, 30, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 20, 11, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 3, 3, usize> {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_3;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 30, 2, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_2;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 4, 28, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_28;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 6, 10, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_10;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<u32, 6, 11, usize> {
    pub const NUM_VALUES: usize = 1 << BIT_FIELD_SIZE_11;

    pub const MAX: usize = Self::NUM_VALUES - 1;
}

impl BitField<u32, 8, 24, u32> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 2, 30> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_30;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl BitField<usize, 8, 24> {
    pub const NUM_VALUES: u32 = 1 << BIT_FIELD_SIZE_24;

    pub const MAX: u32 = Self::NUM_VALUES - 1;
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn is_valid<const N: u32>(value: i32) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: u32, const M: i32>(value: i32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn update_i32<const N: u32, const M: u32, const K: i32>(previous: u32, value: i32) -> u32 {
        (previous & !N) | Self::encode::<M, K>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> i32 { (value & N).wrapping_shr(M as u32) as i32 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<i32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid<const N: usize>(value: i32) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: usize, const M: i32>(value: i32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize, const M: i32>(value: usize) -> i32 {
        (value & N).wrapping_shr(M as u32) as i32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid<const N: usize>(value: u8) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: usize, const M: i32>(value: u8) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize, const M: i32>(value: usize) -> u8 { (value & N).wrapping_shr(M as u32) as u8 }
}

impl<const SHIFT: i32> BitField<u8, SHIFT, 6> {
    #[inline]
    pub unsafe fn is_valid<const N: u32>(value: u8) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: u32, const M: i32>(value: u8) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(M as u32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, u32> {
    #[inline]
    pub unsafe fn is_valid<const N: u32>(value: u32) -> bool { (Self::to_value(value) & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: u32, const M: i32>(value: u32) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        Self::to_value(value).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn update_u32<const N: u32, const M: u32, const K: i32>(previous: u32, value: u32) -> u32 {
        (previous & !N) | Self::encode::<M, K>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> u32 { (value & N).wrapping_shr(M as u32) }
}

impl<const SIZE: i32> BitField<u32, 0, SIZE, u8> {
    #[inline]
    pub unsafe fn is_valid<const N: u8>(value: u32) -> bool { (Self::to_value(value) as u8 as i32 & !(N as i32)) == 0 }

    #[inline]
    pub unsafe fn encode<const N: u8>(value: u32) -> u8 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u8 as i32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32) as u8
    }

    #[inline]
    pub unsafe fn decode<const N: u8>(value: u8) -> u32 {
        ((value & N) as i32).wrapping_shr(BIT_FIELD_SHIFT_0 as u32) as u32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u32, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid<const N: usize>(value: u32) -> bool { (Self::to_value(value) as usize & !N) == 0 }

    #[inline]
    pub unsafe fn encode_u32<const N: usize, const M: i32>(value: u32) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn encode<const N: i32>(value: u32) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize, const M: i32>(value: usize) -> u32 {
        (value & N).wrapping_shr(M as u32) as u32
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn is_valid<const N: u32>(value: usize) -> bool { (Self::to_value(value) as u32 & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: u32, const M: i32>(value: usize) -> u32 {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        (Self::to_value(value) as u32).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> usize {
        (value & N).wrapping_shr(M as u32) as usize
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<usize, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn is_valid<const N: usize>(value: usize) -> bool { (Self::to_value(value) & !N) == 0 }

    #[inline]
    pub unsafe fn encode<const N: usize, const M: i32>(value: usize) -> usize {
        // For non-enums (in practice, integers), we don't trust that they are
        // valid, since we pass them around without static value interval
        // information.
        check!(Self::is_valid::<N>(value), c"is_valid(value)");
        Self::to_value(value).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize, const M: i32>(value: usize) -> usize { (value & N).wrapping_shr(M as u32) }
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
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn decode<const N: u8>(value: u8) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: bool) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32>(value: u32) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, usize> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: bool) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize>(value: usize) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32> BitField<bool, SHIFT, 1, u16> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: bool) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(N as u32) as u16
    }

    #[inline]
    pub unsafe fn decode<const N: u16>(value: u16) -> bool { (value & N) != 0 }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u16, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: u16) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> u16 { (value & N).wrapping_shr(M as u32) as u16 }
}

impl<const SHIFT: i32> BitField<SideEffectType, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: SideEffectType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> SideEffectType {
        SideEffectType::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl BitField<ConvertReceiverMode, 30, 2> {
    #[inline]
    pub unsafe fn encode(value: ConvertReceiverMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_30 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> ConvertReceiverMode {
        ConvertReceiverMode::from_raw((value & BIT_FIELD_MASK_30).wrapping_shr(BIT_FIELD_SHIFT_30 as u32))
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<ElementsKind, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: ElementsKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_elements_kind<const N: u32, const M: i32>(previous: u32, value: ElementsKind) -> u32 {
        (previous & !N) | Self::encode::<M>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> ElementsKind {
        ElementsKind::from_raw((value & N).wrapping_shr(M as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<FunctionKind, SHIFT, 5> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: FunctionKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> FunctionKind {
        FunctionKind::from_raw((value & N).wrapping_shr(M as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<DateTimeStyle, SHIFT, 3> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: DateTimeStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> DateTimeStyle {
        DateTimeStyle::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl<const SHIFT: i32> BitField<JSDurationFormatDisplay, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: JSDurationFormatDisplay) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_js_duration_format_display<const N: u32, const M: i32>(
        previous: u32,
        value: JSDurationFormatDisplay,
    ) -> u32 {
        (previous & !N) | Self::encode::<M>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> JSDurationFormatDisplay {
        JSDurationFormatDisplay::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<FieldStyle, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: FieldStyle) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_field_style<const N: u32, const M: i32>(previous: u32, value: FieldStyle) -> u32 {
        (previous & !N) | Self::encode::<M>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> FieldStyle {
        FieldStyle::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl BitField<JsonContinuationType, 0, 2> {
    #[inline]
    pub unsafe fn encode(value: JsonContinuationType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_0 as u32)
    }
}

impl<const SHIFT: i32> BitField<LanguageMode, SHIFT, 1> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: LanguageMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_language_mode<const N: u32, const M: i32>(previous: u32, value: LanguageMode) -> u32 {
        (previous & !N) | Self::encode::<M>(value)
    }

    #[inline]
    pub unsafe fn decode<const N: u32>(value: u32) -> LanguageMode { LanguageMode::from_raw(((value & N) != 0) as u8) }
}

impl<const SHIFT: i32> BitField<MaybeAssignedFlag, SHIFT, 1, usize> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: MaybeAssignedFlag) -> usize {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as usize).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: usize, const M: i32>(value: usize) -> MaybeAssignedFlag {
        MaybeAssignedFlag::from_raw((value & N).wrapping_shr(M as u32) as u8)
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
        // DCHECK(is_valid(value));
        Self::to_value(value).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn update_property_attributes<const N: u32, const M: i32>(
        previous: u32,
        value: PropertyAttributes,
    ) -> u32 {
        (previous & !N) | Self::encode_property_attributes::<M>(value)
    }
}

impl BitField<RepresentationKind, 17, 3> {
    #[inline]
    pub unsafe fn encode(value: RepresentationKind) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_17 as u32)
    }
}

impl BitField<SlotType, 29, 3> {
    #[inline]
    pub unsafe fn encode(value: SlotType) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(BIT_FIELD_SHIFT_29 as u32)
    }

    #[inline]
    pub unsafe fn decode(value: u32) -> SlotType {
        SlotType::from_raw((value & BIT_FIELD_MASK_29).wrapping_shr(BIT_FIELD_SHIFT_29 as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<SpeculationMode, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: SpeculationMode) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> SpeculationMode {
        SpeculationMode::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<TokenValue, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: TokenValue) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> TokenValue {
        TokenValue::from_raw((value & N).wrapping_shr(M as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<VariableAllocationInfo, SHIFT, 2> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: VariableAllocationInfo) -> u32 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u32).wrapping_shl(N as u32)
    }

    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> VariableAllocationInfo {
        VariableAllocationInfo::from_raw((value & N).wrapping_shr(M as u32) as i32)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<VariableLocation, SHIFT, SIZE, u16> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: VariableLocation) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(N as u32) as u16
    }

    #[inline]
    pub unsafe fn decode<const N: u16, const M: i32>(value: u16) -> VariableLocation {
        VariableLocation::from_raw(((value & N) as i32).wrapping_shr(M as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<VariableMode, SHIFT, 4, u16> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: VariableMode) -> u16 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as i32).wrapping_shl(N as u32) as u16
    }

    #[inline]
    pub unsafe fn decode<const N: u16, const M: i32>(value: u16) -> VariableMode {
        VariableMode::from_raw(((value & N) as i32).wrapping_shr(M as u32) as u8)
    }
}

impl<const SHIFT: i32> BitField<ExecutionTier, SHIFT, 2, u8> {
    #[inline]
    pub unsafe fn encode<const N: i32>(value: ExecutionTier) -> u8 {
        // For enums, we trust that they are within the valid range, since they
        // are typed and we assume that the enum itself has a valid value. DCHECK
        // just in case (e.g. in case valid enum values are outside the bitfield
        // size).
        //
        // Similarly, if T fits exactly in the bitfield (either in bytes, or
        // because bools can be stored as 1 bit), we trust that they are valid.
        // DCHECK(is_valid(value));
        (Self::to_value(value) as u8 as i32).wrapping_shl(N as u32) as u8
    }

    #[inline]
    pub unsafe fn decode<const N: u8, const M: i32>(value: u8) -> ExecutionTier {
        ExecutionTier::from_raw(((value & N) as i32).wrapping_shr(M as u32) as i8)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE, usize> {
    #[inline]
    pub unsafe fn update<const N: usize, const M: usize, const K: i32>(previous: usize, value: T) -> usize
    where
        Self: EncodeI32<T, M, K>,
    {
        (previous & !N) | <Self as EncodeI32<T, M, K>>::encode(value)
    }
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32> BitField<T, SHIFT, SIZE, u8> {
    #[inline]
    pub unsafe fn update<const N: u8, const M: i32, const K: u8>(previous: u8, value: T) -> u8
    where
        Self: Encode_2<T, M, K>,
    {
        (previous & !N) | <Self as Encode_2<T, M, K>>::encode(value)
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
    pub unsafe fn update<const N: u16, const M: i32>(previous: u16, value: T) -> u16
    where
        Self: Encode_3<T, M>,
    {
        (previous & !N) | <Self as Encode_3<T, M>>::encode(value)
    }
}

impl<const SHIFT: i32> BitField<InstanceType, SHIFT, 12> {
    #[inline]
    pub unsafe fn update_instance_type<const N: u32, const M: i32>(previous: u32, value: InstanceType) -> u32 {
        (previous & !N) | Self::encode::<M>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32> BitField<u8, SHIFT, SIZE> {
    #[inline]
    pub unsafe fn decode<const N: u32, const M: i32>(value: u32) -> u8 { (value & N).wrapping_shr(M as u32) as u8 }
}

#[cfg(feature = "debug_helper")]
rt::forward!(BitField<bool, 6, 1> as Size: value() -> &'static rt::Const<i32> = &SIZE_BOOL_STATIC);
#[cfg(feature = "debug_helper")]
rt::forward!(BitField<u32, 7, 16, u32> as Size: value() -> &'static rt::Const<i32> = &SIZE_U32_STATIC);
#[cfg(feature = "debug_helper")]
rt::forward!(BitField<InitializationFlag, 4, 1> as Size: value() -> &'static rt::Const<i32> = &SIZE_INITIALIZATION_FLAG_STATIC);
#[cfg(feature = "debug_helper")]
rt::forward!(BitField<IsStaticFlag, 23, 1> as Size: value() -> &'static rt::Const<i32> = &SIZE_IS_STATIC_FLAG_STATIC);
#[cfg(feature = "debug_helper")]
rt::forward!(BitField<MaybeAssignedFlag, 5, 1> as Size: value() -> &'static rt::Const<i32> = &SIZE_MAYBE_ASSIGNED_FLAG_STATIC);
#[cfg(feature = "debug_helper")]
rt::forward!(BitField<VariableMode, 0, 4> as Size: value() -> &'static rt::Const<i32> = &SIZE_VARIABLE_MODE_STATIC);
rt::forward!(BitField<Operation, 53, 5, usize> as EncodeI32<Operation, 0, 0>: encode(value: Operation) -> usize = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode_2<bool, N, 0> for BitField<bool, SHIFT, 1, u8> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u8 { BitField::<bool, SHIFT, 1, u8>::encode::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> Encode<bool, N, 0> for BitField<bool, SHIFT, 1> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u32 { <BitField<bool, SHIFT, 1>>::encode::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> EncodeI32<bool, 0, N> for BitField<bool, SHIFT, 1, usize> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> usize { BitField::<bool, SHIFT, 1, usize>::encode::<N>(value) }
}

impl<const SHIFT: i32, const N: i32> Encode_3<bool, N> for BitField<bool, SHIFT, 1, u16> {
    #[inline(always)]
    unsafe fn encode(value: bool) -> u16 { BitField::<bool, SHIFT, 1, u16>::encode::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> EncodeI32<i32, N, M>
    for BitField<i32, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: i32) -> usize { BitField::<i32, SHIFT, SIZE, usize>::encode::<N, M>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> EncodeI32<u8, N, M>
    for BitField<u8, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: u8) -> usize { BitField::<u8, SHIFT, SIZE, usize>::encode::<N, M>(value) }
}

rt::forward!(BitField<u8, 0, 8, u16> as Encode_3<u8, 0>: encode(value: u8) -> u16 = Self::encode);

impl<const SHIFT: i32, const N: u32, const M: i32> Encode<u8, M, N> for BitField<u8, SHIFT, 6> {
    #[inline(always)]
    unsafe fn encode(value: u8) -> u32 { <BitField<u8, SHIFT, 6>>::encode::<N, M>(value) }
}

rt::forward!(BitField<u8, 3, 5, u8> as Encode_2<u8, 0, 0>: encode(value: u8) -> u8 = Self::encode);

impl<const SIZE: i32, const N: u8> Encode_2<u32, 0, N> for BitField<u32, 0, SIZE, u8> {
    #[inline(always)]
    unsafe fn encode(value: u32) -> u8 { BitField::<u32, 0, SIZE, u8>::encode::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> EncodeI32<u32, N, M>
    for BitField<u32, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: u32) -> usize { BitField::<u32, SHIFT, SIZE, usize>::encode_u32::<N, M>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: usize, const M: i32> EncodeI32<usize, N, M>
    for BitField<usize, SHIFT, SIZE, usize>
{
    #[inline(always)]
    unsafe fn encode(value: usize) -> usize { BitField::<usize, SHIFT, SIZE, usize>::encode::<N, M>(value) }
}

rt::forward!(BitField<ModuleImportPhase, 0, 2> as Encode<ModuleImportPhase, 0, 0>: encode(value: ModuleImportPhase) -> u32 = Self::encode);
rt::forward!(BitField<PromiseState, 0, 2> as Encode<PromiseState, 0, 0>: encode(value: PromiseState) -> u32 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode<SideEffectType, N, 0> for BitField<SideEffectType, SHIFT, 2> {
    #[inline(always)]
    unsafe fn encode(value: SideEffectType) -> u32 { <BitField<SideEffectType, SHIFT, 2>>::encode::<N>(value) }
}

impl<T: Copy, const SHIFT: i32, const N: i32> Encode<StrongAlias<T, bool>, N, 0>
    for BitField<StrongAlias<T, bool>, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn encode(value: StrongAlias<T, bool>) -> u32 {
        <BitField<StrongAlias<T, bool>, SHIFT, 1>>::encode::<N>(value)
    }
}

rt::forward!(BitField<AllocationType, 53, 4, usize> as EncodeI32<AllocationType, 0, 0>: encode(value: AllocationType) -> usize = Self::encode);
rt::forward!(BitField<BailoutReason, 18, 4> as Encode<BailoutReason, 0, 0>: encode(value: BailoutReason) -> u32 = Self::encode);
rt::forward!(BitField<Builtin, 8, 20> as Encode<Builtin, 0, 0>: encode(value: Builtin) -> u32 = Self::encode_builtin);
rt::forward!(BitField<CachedTieringDecision, 4, 3, u8> as Encode_2<CachedTieringDecision, 0, 0>: encode(value: CachedTieringDecision) -> u8 = Self::encode);
rt::forward!(BitField<FastIterableState, 0, 2> as Encode<FastIterableState, 0, 0>: encode(value: FastIterableState) -> u32 = Self::encode);
rt::forward!(BitField<ElementsKind, 2, 6, u8> as Encode_2<ElementsKind, 0, 0>: encode(value: ElementsKind) -> u8 = Self::encode);
rt::forward!(BitField<ExtendedMapKind, 0, 3, u8> as Encode_2<ExtendedMapKind, 0, 0>: encode(value: ExtendedMapKind) -> u8 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode<FunctionKind, N, 0> for BitField<FunctionKind, SHIFT, 5> {
    #[inline(always)]
    unsafe fn encode(value: FunctionKind) -> u32 { <BitField<FunctionKind, SHIFT, 5>>::encode::<N>(value) }
}

rt::forward!(BitField<FunctionSyntaxKind, 7, 3> as Encode<FunctionSyntaxKind, 0, 0>: encode(value: FunctionSyntaxKind) -> u32 = Self::encode);
rt::forward!(BitField<GlobalHandlesNodeState, 0, 2, u8> as Encode_2<GlobalHandlesNodeState, 0, 0>: encode(value: GlobalHandlesNodeState) -> u8 = Self::encode);
rt::forward!(BitField<InitializationFlag, 12, 1, u16> as Encode_3<InitializationFlag, 0>: encode(value: InitializationFlag) -> u16 = Self::encode);
rt::forward!(BitField<IsStaticFlag, 14, 1, u16> as Encode_3<IsStaticFlag, 0>: encode(value: IsStaticFlag) -> u16 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode<DateTimeStyle, N, 0> for BitField<DateTimeStyle, SHIFT, 3> {
    #[inline(always)]
    unsafe fn encode(value: DateTimeStyle) -> u32 { <BitField<DateTimeStyle, SHIFT, 3>>::encode::<N>(value) }
}

rt::forward!(BitField<HourCycle, 0, 3> as Encode<HourCycle, 0, 0>: encode(value: HourCycle) -> u32 = Self::encode);
rt::forward!(BitField<JSDisplayNamesStyle, 0, 2> as Encode<JSDisplayNamesStyle, 0, 0>: encode(value: JSDisplayNamesStyle) -> u32 = Self::encode);
rt::forward!(BitField<JSDurationFormatSeparator, 28, 2> as Encode<JSDurationFormatSeparator, 0, 0>: encode(value: JSDurationFormatSeparator) -> u32 = Self::encode);
rt::forward!(BitField<JSDurationFormatStyle, 0, 2> as Encode<JSDurationFormatStyle, 0, 0>: encode(value: JSDurationFormatStyle) -> u32 = Self::encode);
rt::forward!(BitField<JSListFormatStyle, 0, 2> as Encode<JSListFormatStyle, 0, 0>: encode(value: JSListFormatStyle) -> u32 = Self::encode);
rt::forward!(BitField<JSListFormatType, 2, 2> as Encode<JSListFormatType, 0, 0>: encode(value: JSListFormatType) -> u32 = Self::encode);
rt::forward!(BitField<JSSegmenterGranularity, 0, 2> as Encode<JSSegmenterGranularity, 0, 0>: encode(value: JSSegmenterGranularity) -> u32 = Self::encode);

impl Encode<JsonContinuationType, 0, 0> for BitField<JsonContinuationType, 0, 2> {
    #[inline(always)]
    unsafe fn encode(value: JsonContinuationType) -> u32 { <BitField<JsonContinuationType, 0, 2>>::encode(value) }
}

rt::forward!(BitField<LiteralType, 7, 4> as Encode<LiteralType, 0, 0>: encode(value: LiteralType) -> u32 = Self::encode);
rt::forward!(BitField<DepthKind, 0, 2> as Encode<DepthKind, 0, 0>: encode(value: DepthKind) -> u32 = Self::encode);
rt::forward!(BitField<CodeTag, 0, 4> as Encode<CodeTag, 0, 0>: encode(value: CodeTag) -> u32 = Self::encode);
rt::forward!(BitField<MachineRepresentation, 4, 8, usize> as EncodeI32<MachineRepresentation, 0, 0>: encode(value: MachineRepresentation) -> usize = Self::encode);
rt::forward!(BitField<MaybeAssignedFlag, 13, 1, u16> as Encode_3<MaybeAssignedFlag, 0>: encode(value: MaybeAssignedFlag) -> u16 = Self::encode);
rt::forward!(BitField<PrivateSymbolKind, 0, 2> as Encode<PrivateSymbolKind, 0, 0>: encode(value: PrivateSymbolKind) -> u32 = Self::encode);
rt::forward!(BitField<PropertyCellType, 5, 3> as Encode<PropertyCellType, 0, 0>: encode(value: PropertyCellType) -> u32 = Self::encode);
rt::forward!(BitField<ScopeType, 0, 4> as Encode<ScopeType, 0, 0>: encode(value: ScopeType) -> u32 = Self::encode);
rt::forward!(BitField<CompilationKind, 0, 3> as Encode<CompilationKind, 0, 0>: encode(value: CompilationKind) -> u32 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode<SpeculationMode, N, 0> for BitField<SpeculationMode, SHIFT, 2> {
    #[inline(always)]
    unsafe fn encode(value: SpeculationMode) -> u32 { <BitField<SpeculationMode, SHIFT, 2>>::encode::<N>(value) }
}

rt::forward!(BitField<HoleCheckState, 10, 2, u16> as Encode_3<HoleCheckState, 0>: encode(value: HoleCheckState) -> u16 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode<VariableAllocationInfo, N, 0>
    for BitField<VariableAllocationInfo, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn encode(value: VariableAllocationInfo) -> u32 {
        <BitField<VariableAllocationInfo, SHIFT, 2>>::encode::<N>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32, const N: i32> Encode_3<VariableLocation, N>
    for BitField<VariableLocation, SHIFT, SIZE, u16>
{
    #[inline(always)]
    unsafe fn encode(value: VariableLocation) -> u16 {
        BitField::<VariableLocation, SHIFT, SIZE, u16>::encode::<N>(value)
    }
}

impl<const SHIFT: i32, const N: i32> Encode_3<VariableMode, N> for BitField<VariableMode, SHIFT, 4, u16> {
    #[inline(always)]
    unsafe fn encode(value: VariableMode) -> u16 { BitField::<VariableMode, SHIFT, 4, u16>::encode::<N>(value) }
}

rt::forward!(BitField<WeaknessType, 3, 2, u8> as Encode_2<WeaknessType, 0, 0>: encode(value: WeaknessType) -> u8 = Self::encode);
rt::forward!(BitField<InstructionOperandKind, 0, 3, usize> as EncodeI32<InstructionOperandKind, 0, 0>: encode(value: InstructionOperandKind) -> usize = Self::encode);
rt::forward!(BitField<SlotUseKind, 20, 2> as Encode<SlotUseKind, 0, 0>: encode(value: SlotUseKind) -> u32 = Self::encode);
rt::forward!(BitField<SpillType, 24, 2> as Encode<SpillType, 0, 0>: encode(value: SpillType) -> u32 = Self::encode);
rt::forward!(BitField<UsePositionHintType, 2, 3> as Encode<UsePositionHintType, 0, 0>: encode(value: UsePositionHintType) -> u32 = Self::encode);
rt::forward!(BitField<UsePositionType, 0, 2> as Encode<UsePositionType, 0, 0>: encode(value: UsePositionType) -> u32 = Self::encode);
rt::forward!(BitField<CheckType, 53, 1, usize> as EncodeI32<CheckType, 0, 0>: encode(value: CheckType) -> usize = Self::encode);
rt::forward!(BitField<BasicBlockType, 0, 2> as Encode<BasicBlockType, 0, 0>: encode(value: BasicBlockType) -> u32 = Self::encode);
rt::forward!(BitField<NumberConversionMode, 53, 1, usize> as EncodeI32<NumberConversionMode, 0, 0>: encode(value: NumberConversionMode) -> usize = Self::encode);
rt::forward!(BitField<OpProperties, 32, 16, usize> as EncodeI32<OpProperties, 0, 0>: encode(value: OpProperties) -> usize = Self::encode);
rt::forward!(BitField<Opcode, 0, 16, usize> as EncodeI32<Opcode, 0, 0>: encode(value: Opcode) -> usize = Self::encode);
rt::forward!(BitField<ThrowFunction, 53, 4, usize> as EncodeI32<ThrowFunction, 0, 0>: encode(value: ThrowFunction) -> usize = Self::encode);
rt::forward!(BitField<ConversionMode, 53, 1, usize> as EncodeI32<ConversionMode, 0, 0>: encode(value: ConversionMode) -> usize = Self::encode);
rt::forward!(BitField<ValueRepresentation, 9, 4> as Encode<ValueRepresentation, 0, 0>: encode(value: ValueRepresentation) -> u32 = Self::encode);
rt::forward!(BitField<ParkedGrant, 3, 2> as Encode<ParkedGrant, 0, 0>: encode(value: ParkedGrant) -> u32 = Self::encode);
rt::forward!(BitField<TriBool, 0, 2> as Encode<TriBool, 0, 0>: encode(value: TriBool) -> u32 = Self::encode);

impl<const SHIFT: i32, const N: i32> Encode_2<ExecutionTier, N, 0> for BitField<ExecutionTier, SHIFT, 2, u8> {
    #[inline(always)]
    unsafe fn encode(value: ExecutionTier) -> u8 { BitField::<ExecutionTier, SHIFT, 2, u8>::encode::<N>(value) }
}

rt::forward!(RefTypeKindField as Encode<RefTypeKind, 0, 0>: encode(value: RefTypeKind) -> u32 = Self::encode);

pub trait EncodeI32<T, const N: usize, const M: i32>: Sized {
    unsafe fn encode(value: T) -> usize;
}

pub trait Encode_2<T, const N: i32, const M: u8>: Sized {
    unsafe fn encode(value: T) -> u8;
}

pub trait Encode<T, const N: i32, const M: u32>: Sized {
    unsafe fn encode(value: T) -> u32;
}

pub trait Encode_3<T, const N: i32>: Sized {
    unsafe fn encode(value: T) -> u16;
}

impl<T: Copy, const SHIFT: i32, const SIZE: i32, const N: u8, const M: i32, const K: u8> Update<u8, T, 0, M, 0, N, K, 0>
    for BitField<T, SHIFT, SIZE, u8>
where
    Self: Encode_2<T, M, K>,
{
    #[inline(always)]
    unsafe fn update(previous: u8, value: T) -> u8 {
        BitField::<T, SHIFT, SIZE, u8>::update::<N, M, K>(previous, value)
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
    Self: Encode_3<T, M>,
{
    #[inline(always)]
    unsafe fn update(previous: u16, value: T) -> u16 {
        BitField::<T, SHIFT, SIZE, u16>::update::<N, M>(previous, value)
    }
}

impl<const SHIFT: i32, const N: u8> Decode<u8, bool, 0, 0, N, 0> for BitField<bool, SHIFT, 1, u8> {
    #[inline(always)]
    unsafe fn decode(value: u8) -> bool { BitField::<bool, SHIFT, 1, u8>::decode::<N>(value) }
}

impl<const SHIFT: i32, const N: u32> Decode<u32, bool, N, 0, 0, 0> for BitField<bool, SHIFT, 1> {
    #[inline(always)]
    unsafe fn decode(value: u32) -> bool { <BitField<bool, SHIFT, 1>>::decode::<N>(value) }
}

impl<const SHIFT: i32, const N: u16> Decode<u16, bool, 0, 0, 0, N> for BitField<bool, SHIFT, 1, u16> {
    #[inline(always)]
    unsafe fn decode(value: u16) -> bool { BitField::<bool, SHIFT, 1, u16>::decode::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, i32, N, M, 0, 0>
    for BitField<i32, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> i32 { <BitField<i32, SHIFT, SIZE>>::decode::<N, M>(value) }
}

rt::forward!(BitField<u8, 3, 5, u8> as Decode<u8, u8, 0, 0, 0, 0>: decode(value: u8) -> u8 = Self::decode);

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, u32, N, M, 0, 0>
    for BitField<u32, SHIFT, SIZE, u32>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> u32 { BitField::<u32, SHIFT, SIZE, u32>::decode::<N, M>(value) }
}

impl<const SIZE: i32, const N: u8> Decode<u8, u32, 0, 0, N, 0> for BitField<u32, 0, SIZE, u8> {
    #[inline(always)]
    unsafe fn decode(value: u8) -> u32 { BitField::<u32, 0, SIZE, u8>::decode::<N>(value) }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, u16, N, M, 0, 0>
    for BitField<u16, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> u16 { <BitField<u16, SHIFT, SIZE>>::decode::<N, M>(value) }
}

rt::forward!(BitField<ModuleImportPhase, 0, 2> as Decode<u32, ModuleImportPhase, 0, 0, 0, 0>: decode(value: u32) -> ModuleImportPhase = Self::decode);
rt::forward!(BitField<PromiseState, 0, 2> as Decode<u32, PromiseState, 0, 0, 0, 0>: decode(value: u32) -> PromiseState = Self::decode);

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, SideEffectType, N, M, 0, 0>
    for BitField<SideEffectType, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> SideEffectType { <BitField<SideEffectType, SHIFT, 2>>::decode::<N, M>(value) }
}

impl<T: Copy, const SHIFT: i32, const N: u32> Decode<u32, StrongAlias<T, bool>, N, 0, 0, 0>
    for BitField<StrongAlias<T, bool>, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> StrongAlias<T, bool> {
        <BitField<StrongAlias<T, bool>, SHIFT, 1>>::decode::<N>(value)
    }
}

rt::forward!(BitField<BailoutReason, 18, 4> as Decode<u32, BailoutReason, 0, 0, 0, 0>: decode(value: u32) -> BailoutReason = Self::decode);
rt::forward!(BitField<CachedTieringDecision, 4, 3, u8> as Decode<u8, CachedTieringDecision, 0, 0, 0, 0>: decode(value: u8) -> CachedTieringDecision = Self::decode);
rt::forward!(BitField<FastIterableState, 0, 2> as Decode<u32, FastIterableState, 0, 0, 0, 0>: decode(value: u32) -> FastIterableState = Self::decode);
rt::forward!(BitField<DisposableStackState, 0, 1> as Decode<u32, DisposableStackState, 0, 0, 0, 0>: decode(value: u32) -> DisposableStackState = Self::decode);
rt::forward!(BitField<ElementsKind, 2, 6, u8> as Decode<u8, ElementsKind, 0, 0, 0, 0>: decode(value: u8) -> ElementsKind = Self::decode);
rt::forward!(BitField<ExtendedMapKind, 0, 3, u8> as Decode<u8, ExtendedMapKind, 0, 0, 0, 0>: decode(value: u8) -> ExtendedMapKind = Self::decode);

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, FunctionKind, N, M, 0, 0>
    for BitField<FunctionKind, SHIFT, 5>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> FunctionKind { <BitField<FunctionKind, SHIFT, 5>>::decode::<N, M>(value) }
}

rt::forward!(BitField<FunctionSyntaxKind, 7, 3> as Decode<u32, FunctionSyntaxKind, 0, 0, 0, 0>: decode(value: u32) -> FunctionSyntaxKind = Self::decode);

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, DateTimeStyle, N, M, 0, 0>
    for BitField<DateTimeStyle, SHIFT, 3>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> DateTimeStyle { <BitField<DateTimeStyle, SHIFT, 3>>::decode::<N, M>(value) }
}

rt::forward!(BitField<HourCycle, 0, 3> as Decode<u32, HourCycle, 0, 0, 0, 0>: decode(value: u32) -> HourCycle = Self::decode);
rt::forward!(BitField<JSDisplayNamesFallback, 2, 1> as Decode<u32, JSDisplayNamesFallback, 0, 0, 0, 0>: decode(value: u32) -> JSDisplayNamesFallback = Self::decode);
rt::forward!(BitField<LanguageDisplay, 3, 1> as Decode<u32, LanguageDisplay, 0, 0, 0, 0>: decode(value: u32) -> LanguageDisplay = Self::decode);
rt::forward!(BitField<JSDisplayNamesStyle, 0, 2> as Decode<u32, JSDisplayNamesStyle, 0, 0, 0, 0>: decode(value: u32) -> JSDisplayNamesStyle = Self::decode);

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, JSDurationFormatDisplay, N, M, 0, 0>
    for BitField<JSDurationFormatDisplay, SHIFT, 1>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> JSDurationFormatDisplay {
        <BitField<JSDurationFormatDisplay, SHIFT, 1>>::decode::<N, M>(value)
    }
}

impl<const SHIFT: i32, const SIZE: i32, const N: u32, const M: i32> Decode<u32, FieldStyle, N, M, 0, 0>
    for BitField<FieldStyle, SHIFT, SIZE>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> FieldStyle { <BitField<FieldStyle, SHIFT, SIZE>>::decode::<N, M>(value) }
}

rt::forward!(BitField<JSDurationFormatSeparator, 28, 2> as Decode<u32, JSDurationFormatSeparator, 0, 0, 0, 0>: decode(value: u32) -> JSDurationFormatSeparator = Self::decode);
rt::forward!(BitField<JSDurationFormatStyle, 0, 2> as Decode<u32, JSDurationFormatStyle, 0, 0, 0, 0>: decode(value: u32) -> JSDurationFormatStyle = Self::decode);
rt::forward!(BitField<JSListFormatStyle, 0, 2> as Decode<u32, JSListFormatStyle, 0, 0, 0, 0>: decode(value: u32) -> JSListFormatStyle = Self::decode);
rt::forward!(BitField<JSListFormatType, 2, 2> as Decode<u32, JSListFormatType, 0, 0, 0, 0>: decode(value: u32) -> JSListFormatType = Self::decode);
rt::forward!(BitField<JSPluralRulesType, 0, 1> as Decode<u32, JSPluralRulesType, 0, 0, 0, 0>: decode(value: u32) -> JSPluralRulesType = Self::decode);
rt::forward!(BitField<JSRelativeTimeFormatNumeric, 0, 1> as Decode<u32, JSRelativeTimeFormatNumeric, 0, 0, 0, 0>: decode(value: u32) -> JSRelativeTimeFormatNumeric = Self::decode);
rt::forward!(BitField<JSSegmenterGranularity, 0, 2> as Decode<u32, JSSegmenterGranularity, 0, 0, 0, 0>: decode(value: u32) -> JSSegmenterGranularity = Self::decode);

impl<const SHIFT: i32, const N: u32> Decode<u32, LanguageMode, N, 0, 0, 0> for BitField<LanguageMode, SHIFT, 1> {
    #[inline(always)]
    unsafe fn decode(value: u32) -> LanguageMode { <BitField<LanguageMode, SHIFT, 1>>::decode::<N>(value) }
}

rt::forward!(BitField<PrivateSymbolKind, 0, 2> as Decode<u32, PrivateSymbolKind, 0, 0, 0, 0>: decode(value: u32) -> PrivateSymbolKind = Self::decode);
rt::forward!(BitField<ScopeType, 0, 4> as Decode<u32, ScopeType, 0, 0, 0, 0>: decode(value: u32) -> ScopeType = Self::decode);
rt::forward!(BitField<CompilationKind, 0, 3> as Decode<u32, CompilationKind, 0, 0, 0, 0>: decode(value: u32) -> CompilationKind = Self::decode);
rt::forward!(BitField<ScriptCompilationState, 3, 1> as Decode<u32, ScriptCompilationState, 0, 0, 0, 0>: decode(value: u32) -> ScriptCompilationState = Self::decode);

impl<const SHIFT: i32, const N: u32, const M: i32> Decode<u32, VariableAllocationInfo, N, M, 0, 0>
    for BitField<VariableAllocationInfo, SHIFT, 2>
{
    #[inline(always)]
    unsafe fn decode(value: u32) -> VariableAllocationInfo {
        <BitField<VariableAllocationInfo, SHIFT, 2>>::decode::<N, M>(value)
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

    pub const MASK: i32 = BitField::<u32, 0, 3, u8>::MASK_U32 as i32 | BitField::<bool, 3, 1, u8>::MASK_BOOL as i32;
}

/// ----------------------------------------------------------------------------
/// BitSetComputer is a help template for encoding and decoding information for
/// a variable number of items in an array.
///
/// To encode boolean data in a smi array you would use:
///  using BoolComputer = BitSetComputer<bool, 1, SMI_VALUE_SIZE, uint32_t>;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSetComputer<T, const BITS_PER_ITEM: i32, const BITS_PER_WORD: i32, U> {
    pub _empty: u8,
    pub _of: PhantomData<(T, U)>,
}

impl<T: Copy, const BITS_PER_ITEM: i32, const BITS_PER_WORD: i32, U: Copy>
    BitSetComputer<T, BITS_PER_ITEM, BITS_PER_WORD, U>
{
    #[inline]
    pub unsafe fn to_value(value: T) -> T { to_value(value) }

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

    #[inline]
    pub unsafe fn shift<const N: i32>(item: i32) -> i32 { (item % N).wrapping_mul(BITS_PER_ITEM) }
}

impl BitSetComputer<FeedbackSlotKind, 5, 32, u32> {
    pub const ITEMS_PER_WORD: i32 = 32 / 5;

    pub const MASK: i32 = (1 << 5) - 1;

    /// Extract T data for a given item from data.
    #[inline]
    pub unsafe fn decode(data: u32, item: i32) -> FeedbackSlotKind {
        FeedbackSlotKind::from_raw(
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
